use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::{OnceLock, RwLock};

use crate::app_config::AppType;
use crate::error::AppError;
use crate::services::skill::{SkillStorageLocation, SyncMethod};

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogConfig {
    pub enabled: bool,
    pub level: String,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            level: "info".into(),
        }
    }
}

impl LogConfig {
    pub fn to_level_filter(&self) -> log::LevelFilter {
        if !self.enabled {
            return log::LevelFilter::Off;
        }
        match self.level.as_str() {
            "error" => log::LevelFilter::Error,
            "warn" => log::LevelFilter::Warn,
            "debug" => log::LevelFilter::Debug,
            "trace" => log::LevelFilter::Trace,
            _ => log::LevelFilter::Info,
        }
    }
}
fn default_remote_root() -> String {
    "pi-switch-sync".to_string()
}
fn default_profile() -> String {
    "default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VisibleApps {
    #[serde(default = "default_true")]
    pub pi: bool,
    #[serde(default = "default_true")]
    pub omp: bool,
}

impl Default for VisibleApps {
    fn default() -> Self {
        Self {
            pi: true,
            omp: true,
        }
    }
}

impl VisibleApps {
    pub fn is_visible(&self, app: &AppType) -> bool {
        match app {
            AppType::Pi => self.pi,
            AppType::Omp => self.omp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WebDavSyncStatus {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sync_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_remote_etag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_local_manifest_hash: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_remote_manifest_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebDavSyncSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub auto_sync: bool,
    #[serde(default)]
    pub base_url: String,
    #[serde(default)]
    pub username: String,
    #[serde(default)]
    pub password: String,
    #[serde(default = "default_remote_root")]
    pub remote_root: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub status: WebDavSyncStatus,
}

impl Default for WebDavSyncSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_sync: false,
            base_url: String::new(),
            username: String::new(),
            password: String::new(),
            remote_root: default_remote_root(),
            profile: default_profile(),
            status: WebDavSyncStatus::default(),
        }
    }
}

impl WebDavSyncSettings {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.base_url.trim().is_empty() {
            return Err(AppError::InvalidInput("WebDAV URL is required".into()));
        }
        if self.username.trim().is_empty() {
            return Err(AppError::InvalidInput("WebDAV username is required".into()));
        }
        Ok(())
    }
    pub fn normalize(&mut self) {
        self.base_url = self.base_url.trim().to_string();
        self.username = self.username.trim().to_string();
        self.remote_root = self.remote_root.trim().to_string();
        self.profile = self.profile.trim().to_string();
        if self.remote_root.is_empty() {
            self.remote_root = default_remote_root();
        }
        if self.profile.is_empty() {
            self.profile = default_profile();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct S3SyncSettings {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub auto_sync: bool,
    #[serde(default)]
    pub region: String,
    #[serde(default)]
    pub bucket: String,
    #[serde(default)]
    pub access_key_id: String,
    #[serde(default)]
    pub secret_access_key: String,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default = "default_remote_root")]
    pub remote_root: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub status: WebDavSyncStatus,
}

impl Default for S3SyncSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_sync: false,
            region: String::new(),
            bucket: String::new(),
            access_key_id: String::new(),
            secret_access_key: String::new(),
            endpoint: String::new(),
            remote_root: default_remote_root(),
            profile: default_profile(),
            status: WebDavSyncStatus::default(),
        }
    }
}

impl S3SyncSettings {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.bucket.trim().is_empty() {
            return Err(AppError::InvalidInput("S3 bucket is required".into()));
        }
        if self.region.trim().is_empty() {
            return Err(AppError::InvalidInput("S3 region is required".into()));
        }
        if self.access_key_id.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "S3 Access Key ID is required".into(),
            ));
        }
        if self.secret_access_key.trim().is_empty() {
            return Err(AppError::InvalidInput(
                "S3 Secret Access Key is required".into(),
            ));
        }
        Ok(())
    }
    pub fn normalize(&mut self) {
        self.region = self.region.trim().to_string();
        self.bucket = self.bucket.trim().to_string();
        self.access_key_id = self.access_key_id.trim().to_string();
        self.endpoint = self.endpoint.trim().to_string();
        self.remote_root = self.remote_root.trim().to_string();
        self.profile = self.profile.trim().to_string();
        if self.remote_root.is_empty() {
            self.remote_root = default_remote_root();
        }
        if self.profile.is_empty() {
            self.profile = default_profile();
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_true")]
    pub show_in_tray: bool,
    #[serde(default = "default_true")]
    pub minimize_to_tray_on_close: bool,
    #[serde(default)]
    pub use_app_window_controls: bool,
    #[serde(default)]
    pub launch_on_startup: Option<bool>,
    #[serde(default)]
    pub silent_startup: bool,
    #[serde(default)]
    pub first_run_notice_confirmed: Option<bool>,
    #[serde(default)]
    pub auto_sync_confirmed: Option<bool>,
    #[serde(default)]
    pub language: Option<String>,
    #[serde(default)]
    pub visible_apps: Option<VisibleApps>,
    #[serde(default)]
    pub pi_config_dir: Option<PathBuf>,
    #[serde(default)]
    pub omp_config_dir: Option<PathBuf>,
    #[serde(default)]
    pub current_provider_pi: Option<String>,
    #[serde(default)]
    pub current_provider_omp: Option<String>,
    #[serde(default)]
    pub skill_sync_method: Option<SyncMethod>,
    #[serde(default)]
    pub skill_storage_location: Option<SkillStorageLocation>,
    #[serde(default)]
    pub webdav_sync: Option<WebDavSyncSettings>,
    #[serde(default)]
    pub s3_sync: Option<S3SyncSettings>,
    #[serde(default)]
    pub backup_interval_hours: Option<u64>,
    #[serde(default)]
    pub backup_retain_count: Option<usize>,
    #[serde(default)]
    pub preferred_terminal: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_in_tray: true,
            minimize_to_tray_on_close: true,
            use_app_window_controls: false,
            launch_on_startup: None,
            silent_startup: false,
            first_run_notice_confirmed: None,
            auto_sync_confirmed: None,
            language: Some("zh".into()),
            visible_apps: Some(VisibleApps::default()),
            pi_config_dir: None,
            omp_config_dir: None,
            current_provider_pi: None,
            current_provider_omp: None,
            skill_sync_method: Some(SyncMethod::Auto),
            skill_storage_location: Some(SkillStorageLocation::PiSwitch),
            webdav_sync: None,
            s3_sync: None,
            backup_interval_hours: Some(24),
            backup_retain_count: Some(10),
            preferred_terminal: None,
        }
    }
}

static SETTINGS: OnceLock<RwLock<AppSettings>> = OnceLock::new();

fn settings_path() -> PathBuf {
    crate::config::get_app_config_dir().join("settings.json")
}

fn load() -> AppSettings {
    let path = settings_path();
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn store() -> &'static RwLock<AppSettings> {
    SETTINGS.get_or_init(|| RwLock::new(load()))
}

pub fn get_settings() -> AppSettings {
    store()
        .read()
        .map(|value| value.clone())
        .unwrap_or_default()
}
pub fn get_settings_for_frontend() -> AppSettings {
    get_settings()
}
pub fn reload_settings() -> Result<(), AppError> {
    let mut value = store().write().map_err(|e| AppError::Lock(e.to_string()))?;
    *value = load();
    Ok(())
}

pub fn update_settings(settings: AppSettings) -> Result<(), AppError> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| AppError::io(parent, e))?;
    }
    crate::config::write_json_file(&path, &settings)?;
    if let Ok(mut value) = store().write() {
        *value = settings;
    }
    Ok(())
}

pub fn get_pi_override_dir() -> Option<PathBuf> {
    get_settings().pi_config_dir
}
pub fn get_omp_override_dir() -> Option<PathBuf> {
    get_settings().omp_config_dir
}
pub fn get_preferred_terminal() -> Option<String> {
    get_settings().preferred_terminal
}
pub fn get_skill_sync_method() -> SyncMethod {
    get_settings().skill_sync_method.unwrap_or_default()
}
pub fn get_skill_storage_location() -> SkillStorageLocation {
    get_settings().skill_storage_location.unwrap_or_default()
}
pub fn set_skill_storage_location(location: SkillStorageLocation) -> Result<(), AppError> {
    let mut value = get_settings();
    value.skill_storage_location = Some(location);
    update_settings(value)
}
pub fn effective_backup_interval_hours() -> u64 {
    get_settings().backup_interval_hours.unwrap_or(24)
}
pub fn effective_backup_retain_count() -> usize {
    get_settings().backup_retain_count.unwrap_or(10)
}

pub fn get_current_provider(app: &AppType) -> Option<String> {
    let settings = get_settings();
    match app {
        AppType::Pi => settings.current_provider_pi,
        AppType::Omp => settings.current_provider_omp,
    }
}

pub fn set_current_provider(app: &AppType, id: Option<&str>) -> Result<(), AppError> {
    let mut settings = get_settings();
    match app {
        AppType::Pi => settings.current_provider_pi = id.map(str::to_string),
        AppType::Omp => settings.current_provider_omp = id.map(str::to_string),
    }
    update_settings(settings)
}

pub fn get_effective_current_provider(
    db: &crate::database::Database,
    app: &AppType,
) -> Result<Option<String>, AppError> {
    if let Some(id) = get_current_provider(app) {
        if db.get_provider_by_id(&id, app.as_str())?.is_some() {
            return Ok(Some(id));
        }
    }
    db.get_current_provider(app.as_str())
}

pub fn get_webdav_sync_settings() -> Option<WebDavSyncSettings> {
    get_settings().webdav_sync
}
pub fn set_webdav_sync_settings(settings: Option<WebDavSyncSettings>) -> Result<(), AppError> {
    let mut value = get_settings();
    value.webdav_sync = settings;
    update_settings(value)
}
pub fn update_webdav_sync_status(status: WebDavSyncStatus) -> Result<(), AppError> {
    let mut value = get_settings();
    if let Some(settings) = value.webdav_sync.as_mut() {
        settings.status = status;
    }
    update_settings(value)
}
pub fn get_s3_sync_settings() -> Option<S3SyncSettings> {
    get_settings().s3_sync
}
pub fn set_s3_sync_settings(settings: Option<S3SyncSettings>) -> Result<(), AppError> {
    let mut value = get_settings();
    value.s3_sync = settings;
    update_settings(value)
}
pub fn update_s3_sync_status(status: WebDavSyncStatus) -> Result<(), AppError> {
    let mut value = get_settings();
    if let Some(settings) = value.s3_sync.as_mut() {
        settings.status = status;
    }
    update_settings(value)
}
