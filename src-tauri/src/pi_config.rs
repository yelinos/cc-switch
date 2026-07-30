//! Pi coding agent configuration support.
//!
//! Pi keeps custom providers in `models.json` and the selected provider/model
//! in `settings.json`, both below its agent directory.

use crate::config::{get_home_dir, write_json_file};
use crate::error::AppError;
use crate::settings::get_pi_override_dir;
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};

pub fn get_pi_dir() -> PathBuf {
    if let Some(path) = get_pi_override_dir() {
        return path;
    }
    if let Some(path) = std::env::var_os("PI_CODING_AGENT_DIR") {
        if !path.is_empty() {
            return expand_pi_path(path);
        }
    }
    get_home_dir().join(".pi").join("agent")
}

fn expand_pi_path(path: std::ffi::OsString) -> PathBuf {
    let path = PathBuf::from(path);
    if path == Path::new("~") {
        return get_home_dir();
    }
    if let Ok(suffix) = path.strip_prefix("~/") {
        return get_home_dir().join(suffix);
    }
    #[cfg(target_os = "windows")]
    if let Ok(suffix) = path.strip_prefix("~\\") {
        return get_home_dir().join(suffix);
    }
    path
}

pub fn get_pi_models_path() -> PathBuf {
    get_pi_dir().join("models.json")
}

pub fn get_pi_settings_path() -> PathBuf {
    get_pi_dir().join("settings.json")
}

/// Pi stores provider credentials in `auth.json` under the agent directory.
pub fn get_pi_auth_path() -> PathBuf {
    get_pi_dir().join("auth.json")
}

/// Persist an OpenAI Codex OAuth credential in Pi's native auth store while
/// preserving credentials owned by every other provider.
pub fn write_openai_codex_oauth(
    access: &str,
    refresh: &str,
    expires: i64,
    account_id: &str,
) -> Result<(), AppError> {
    let path = get_pi_auth_path();
    let mut auth = read_json5_or_empty(&path)?;
    let root = auth
        .as_object_mut()
        .ok_or_else(|| AppError::Config("Pi auth.json root must be an object".to_string()))?;
    root.insert(
        "openai-codex".to_string(),
        json!({
            "type": "oauth",
            "access": access,
            "refresh": refresh,
            "expires": expires,
            "accountId": account_id,
        }),
    );
    write_json_file(&path, &auth)?;
    restrict_auth_file_permissions(&path);
    Ok(())
}

/// Remove only the OpenAI Codex credential managed by Pi Switch.
pub fn remove_openai_codex_oauth() -> Result<(), AppError> {
    let path = get_pi_auth_path();
    if !path.exists() {
        return Ok(());
    }
    let mut auth = read_json5_or_empty(&path)?;
    let root = auth
        .as_object_mut()
        .ok_or_else(|| AppError::Config("Pi auth.json root must be an object".to_string()))?;
    root.remove("openai-codex");
    write_json_file(&path, &auth)?;
    restrict_auth_file_permissions(&path);
    Ok(())
}

#[cfg(unix)]
fn restrict_auth_file_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o600)) {
        log::warn!("Failed to restrict Pi auth.json permissions: {error}");
    }
}

#[cfg(not(unix))]
fn restrict_auth_file_permissions(_path: &Path) {}

/// Resolve Pi's passive session discovery directory using the same precedence
/// available without CLI arguments:
/// `PI_CODING_AGENT_SESSION_DIR` > global `settings.json.sessionDir` >
/// `<agentDir>/sessions`.
pub fn get_pi_sessions_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("PI_CODING_AGENT_SESSION_DIR") {
        if !path.is_empty() {
            return resolve_session_path(expand_pi_path(path));
        }
    }

    if let Ok(settings) = read_json5_or_empty(&get_pi_settings_path()) {
        if let Some(path) = settings
            .get("sessionDir")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|path| !path.is_empty())
        {
            return resolve_settings_relative_path(path);
        }
    }

    get_pi_dir().join("sessions")
}

fn resolve_session_path(path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    }
}

fn resolve_settings_relative_path(path: &str) -> PathBuf {
    let expanded = expand_pi_path(std::ffi::OsString::from(path));
    if expanded.is_absolute() || path == "~" || path.starts_with("~/") {
        expanded
    } else {
        get_pi_dir().join(expanded)
    }
}

fn read_json5_or_empty(path: &std::path::Path) -> Result<Value, AppError> {
    if !path.exists() {
        return Ok(json!({}));
    }
    let raw = fs::read_to_string(path).map_err(|e| AppError::io(path, e))?;
    if raw.trim().is_empty() {
        return Ok(json!({}));
    }
    json5::from_str(&raw)
        .map_err(|e| AppError::Config(format!("Failed to parse {}: {e}", path.display())))
}

pub fn read_models_config() -> Result<Value, AppError> {
    read_json5_or_empty(&get_pi_models_path())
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
        .ok_or_else(|| AppError::Config("Pi models.json root must be an object".to_string()))?;
    let providers = root.entry("providers").or_insert_with(|| json!({}));
    let providers = providers.as_object_mut().ok_or_else(|| {
        AppError::Config("Pi models.json providers must be an object".to_string())
    })?;
    providers.insert(id.to_string(), provider);
    write_json_file(&get_pi_models_path(), &config)
}

pub fn remove_provider(id: &str) -> Result<(), AppError> {
    let mut config = read_models_config()?;
    if let Some(providers) = config.get_mut("providers").and_then(Value::as_object_mut) {
        providers.remove(id);
    }
    write_json_file(&get_pi_models_path(), &config)?;

    let settings_path = get_pi_settings_path();
    if settings_path.exists() {
        let mut settings = read_json5_or_empty(&settings_path)?;
        let selected = settings
            .get("defaultProvider")
            .and_then(Value::as_str)
            .is_some_and(|provider| provider.trim() == id);
        if selected {
            if let Some(root) = settings.as_object_mut() {
                root.remove("defaultProvider");
                root.remove("defaultModel");
            }
            write_json_file(&settings_path, &settings)?;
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
            "Pi provider '{provider_id}' has no model to select as default"
        ))
    })?;
    let path = get_pi_settings_path();
    let mut settings = read_json5_or_empty(&path)?;
    let root = settings
        .as_object_mut()
        .ok_or_else(|| AppError::Config("Pi settings.json root must be an object".to_string()))?;
    root.insert(
        "defaultProvider".to_string(),
        Value::String(provider_id.to_string()),
    );
    root.insert("defaultModel".to_string(), Value::String(model_id));
    write_json_file(&path, &settings)
}

pub fn get_default_provider_id() -> Result<Option<String>, AppError> {
    let settings = read_json5_or_empty(&get_pi_settings_path())?;
    Ok(settings
        .get("defaultProvider")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_string))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_model_uses_first_nonempty_entry() {
        let config = json!({"models": [{"id": "model-a"}, {"id": "model-b"}]});
        assert_eq!(first_model_id(&config).as_deref(), Some("model-a"));
    }

    #[test]
    fn relative_session_setting_resolves_from_agent_dir() {
        assert_eq!(
            resolve_settings_relative_path("custom-sessions"),
            get_pi_dir().join("custom-sessions")
        );
    }
}
