use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::AppError;

pub fn get_home_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("PI_SWITCH_TEST_HOME") {
        return PathBuf::from(path);
    }
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn get_app_config_dir() -> PathBuf {
    if let Some(path) = crate::app_store::get_app_config_dir_override() {
        return path;
    }
    if let Some(path) = std::env::var_os("PI_SWITCH_CONFIG_DIR") {
        return PathBuf::from(path);
    }
    get_home_dir().join(".pi-switch")
}

pub fn get_app_config_path() -> PathBuf {
    get_app_config_dir().join("config.json")
}

pub fn read_json_file<T: for<'a> Deserialize<'a>>(path: &Path) -> Result<T, AppError> {
    let text = fs::read_to_string(path).map_err(|e| AppError::io(path, e))?;
    serde_json::from_str(&text).map_err(|e| AppError::Config(format!("{}: {e}", path.display())))
}

pub fn write_json_file<T: Serialize>(path: &Path, data: &T) -> Result<(), AppError> {
    let bytes = serde_json::to_vec_pretty(data).map_err(|e| AppError::Config(e.to_string()))?;
    atomic_write(path, &bytes)
}

pub fn write_text_file(path: &Path, data: &str) -> Result<(), AppError> {
    atomic_write(path, data.as_bytes())
}

pub fn atomic_write(path: &Path, data: &[u8]) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }
    let tmp = path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    fs::write(&tmp, data).map_err(|e| AppError::io(&tmp, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))
            .map_err(|e| AppError::io(&tmp, e))?;
    }
    if path.exists() {
        fs::remove_file(path).map_err(|e| AppError::io(path, e))?;
    }
    fs::rename(&tmp, path).map_err(|e| AppError::io(path, e))
}
