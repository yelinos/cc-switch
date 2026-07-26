//! Oh My Pi configuration support.
//!
//! Custom providers live in `models.yml`; the default model role lives in
//! `config.yml`. Unknown top-level fields are retained when CC Switch writes.

use crate::config::{atomic_write, get_home_dir, write_json_file};
use crate::error::AppError;
use crate::settings::get_omp_override_dir;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn get_omp_dir() -> PathBuf {
    if let Some(path) = get_omp_override_dir() {
        return path;
    }

    let home = get_home_dir();
    let profile = active_profile();
    if profile.is_none() {
        if let Some(path) = non_empty_env("PI_CODING_AGENT_DIR") {
            return resolve_agent_override(&home, path);
        }
    }

    let config_root = non_empty_env("PI_CONFIG_DIR")
        .map(|path| join_config_dir_name(&home, path))
        .unwrap_or_else(|| home.join(".omp"));

    profile
        .map(|profile| config_root.join("profiles").join(profile).join("agent"))
        .unwrap_or_else(|| config_root.join("agent"))
}

fn non_empty_env(name: &str) -> Option<std::ffi::OsString> {
    std::env::var_os(name).filter(|value| !value.is_empty())
}

fn expand_home(home: &Path, value: std::ffi::OsString) -> PathBuf {
    let path = PathBuf::from(value);
    if path == Path::new("~") {
        return home.to_path_buf();
    }
    if let Ok(suffix) = path.strip_prefix("~/") {
        return home.join(suffix);
    }
    if path.is_absolute() {
        path
    } else {
        path
    }
}

fn resolve_agent_override(home: &Path, value: std::ffi::OsString) -> PathBuf {
    let path = expand_home(home, value);
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn join_config_dir_name(home: &Path, value: std::ffi::OsString) -> PathBuf {
    let value = value.to_string_lossy();
    let value = value.trim_start_matches(['/', '\\']);
    if value.is_empty() {
        home.join(".omp")
    } else {
        home.join(value)
    }
}

fn active_profile() -> Option<std::ffi::OsString> {
    let profile = match std::env::var_os("OMP_PROFILE") {
        Some(profile) => profile,
        None => std::env::var_os("PI_PROFILE")?,
    };
    normalize_profile_name(&profile)
}

fn normalize_profile_name(profile: &std::ffi::OsStr) -> Option<std::ffi::OsString> {
    let profile = profile.to_str()?.trim();
    if profile.is_empty() || profile == "default" {
        return None;
    }
    let valid = profile.len() <= 64
        && profile
            .bytes()
            .next()
            .is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        && profile.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
        && !profile.ends_with('.')
        && !is_windows_reserved_profile(profile);
    if valid {
        Some(profile.into())
    } else {
        log::warn!("Ignoring invalid OMP profile name");
        None
    }
}

fn is_windows_reserved_profile(profile: &str) -> bool {
    let base = profile.split('.').next().unwrap_or(profile);
    matches!(
        base.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM0"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT0"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// OMP keeps configuration under the agent directory, while session data may
/// move to an XDG data root after `omp config init-xdg`.
pub fn get_sessions_dir() -> PathBuf {
    let agent_dir = get_omp_dir();
    if get_omp_override_dir().is_some() {
        return agent_dir.join("sessions");
    }

    let profile = active_profile();
    if profile.is_none() && non_empty_env("PI_CODING_AGENT_DIR").is_some() {
        return agent_dir.join("sessions");
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    if let Some(xdg_data_home) = non_empty_env("XDG_DATA_HOME") {
        let mut xdg_root = PathBuf::from(xdg_data_home).join("omp");
        if let Some(profile) = profile {
            xdg_root = xdg_root.join("profiles").join(profile);
        }
        if xdg_root.is_dir() {
            return xdg_root.join("sessions");
        }
    }

    agent_dir.join("sessions")
}

pub fn get_models_path() -> PathBuf {
    let dir = get_omp_dir();
    let yml = dir.join("models.yml");
    let yaml = dir.join("models.yaml");
    if !yml.exists() && yaml.exists() {
        yaml
    } else {
        yml
    }
}

pub fn get_config_path() -> PathBuf {
    let dir = get_omp_dir();
    let yml = dir.join("config.yml");
    let yaml = dir.join("config.yaml");
    if !yml.exists() && yaml.exists() {
        yaml
    } else {
        yml
    }
}

pub fn get_mcp_path() -> PathBuf {
    get_omp_dir().join("mcp.json")
}

fn read_yaml_or_empty(path: &Path) -> Result<Value, AppError> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let raw = fs::read_to_string(path).map_err(|e| AppError::io(path, e))?;
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_yaml::from_str(&raw)
        .map_err(|e| AppError::Config(format!("Failed to parse {}: {e}", path.display())))
}

fn write_yaml(path: &Path, value: &Value) -> Result<(), AppError> {
    let yaml = serde_yaml::to_string(value)
        .map_err(|e| AppError::Config(format!("Failed to serialize {}: {e}", path.display())))?;
    atomic_write(path, yaml.as_bytes())
}

pub fn read_models_config() -> Result<Value, AppError> {
    read_yaml_or_empty(&get_models_path())
}

pub fn get_providers() -> Result<Map<String, Value>, AppError> {
    Ok(read_models_config()?
        .get("providers")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default())
}

pub fn set_provider(id: &str, provider: Value) -> Result<(), AppError> {
    let mut config = read_models_config()?;
    let root = config
        .as_object_mut()
        .ok_or_else(|| AppError::Config("OMP models.yml root must be an object".to_string()))?;
    let providers = root.entry("providers").or_insert_with(|| json!({}));
    let providers = providers.as_object_mut().ok_or_else(|| {
        AppError::Config("OMP models.yml providers must be an object".to_string())
    })?;
    providers.insert(id.to_string(), provider);
    write_yaml(&get_models_path(), &config)
}

pub fn remove_provider(id: &str) -> Result<(), AppError> {
    let mut config = read_models_config()?;
    if let Some(providers) = config.get_mut("providers").and_then(Value::as_object_mut) {
        providers.remove(id);
    }
    write_yaml(&get_models_path(), &config)?;

    let config_path = get_config_path();
    if config_path.exists() {
        let mut settings = read_yaml_or_empty(&config_path)?;
        let selected = settings
            .pointer("/modelRoles/default")
            .and_then(Value::as_str)
            .and_then(|model| model.trim().split_once('/'))
            .is_some_and(|(provider, _)| provider.trim() == id);
        if selected {
            if let Some(roles) = settings
                .get_mut("modelRoles")
                .and_then(Value::as_object_mut)
            {
                roles.remove("default");
            }
            write_yaml(&config_path, &settings)?;
        }
    }
    Ok(())
}

pub fn first_model_id(provider: &Value) -> Option<String> {
    provider
        .get("models")
        .and_then(Value::as_array)
        .and_then(|models| models.first())
        .and_then(|model| model.get("id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string)
}

pub fn apply_switch_defaults(provider_id: &str, provider: &Value) -> Result<(), AppError> {
    let model_id = first_model_id(provider).ok_or_else(|| {
        AppError::Config(format!(
            "Oh My Pi provider '{provider_id}' has no model to select as default"
        ))
    })?;
    let path = get_config_path();
    let mut config = read_yaml_or_empty(&path)?;
    let root = config
        .as_object_mut()
        .ok_or_else(|| AppError::Config("OMP config.yml root must be an object".to_string()))?;
    let roles = root.entry("modelRoles").or_insert_with(|| json!({}));
    let roles = roles
        .as_object_mut()
        .ok_or_else(|| AppError::Config("OMP modelRoles must be an object".to_string()))?;
    roles.insert(
        "default".to_string(),
        Value::String(format!("{provider_id}/{model_id}")),
    );
    write_yaml(&path, &config)
}

pub fn get_default_provider_id() -> Result<Option<String>, AppError> {
    let config = read_yaml_or_empty(&get_config_path())?;
    Ok(config
        .pointer("/modelRoles/default")
        .and_then(Value::as_str)
        .and_then(|model| model.trim().split_once('/'))
        .map(|(provider, _)| provider.trim())
        .filter(|provider| !provider.is_empty())
        .map(str::to_string))
}

pub fn read_mcp_config() -> Result<Value, AppError> {
    let path = get_mcp_path();
    if !path.exists() {
        return Ok(json!({"mcpServers": {}}));
    }
    let raw = fs::read_to_string(&path).map_err(|e| AppError::io(&path, e))?;
    json5::from_str(&raw)
        .map_err(|e| AppError::Config(format!("Failed to parse {}: {e}", path.display())))
}

pub fn write_mcp_config(config: &Value) -> Result<(), AppError> {
    write_json_file(&get_mcp_path(), config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_model_uses_first_entry() {
        assert_eq!(
            first_model_id(&json!({"models": [{"id": "gpt-test"}]})).as_deref(),
            Some("gpt-test")
        );
    }

    #[test]
    fn validates_profile_names_like_omp() {
        assert_eq!(
            normalize_profile_name(std::ffi::OsStr::new("work-1")),
            Some("work-1".into())
        );
        assert_eq!(
            normalize_profile_name(std::ffi::OsStr::new("default")),
            None
        );
        assert_eq!(normalize_profile_name(std::ffi::OsStr::new("Bad")), None);
        assert_eq!(
            normalize_profile_name(std::ffi::OsStr::new("con.txt")),
            None
        );
        assert_eq!(normalize_profile_name(std::ffi::OsStr::new("a/b")), None);
    }
}
