use std::str::FromStr;
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::app_config::AppType;

fn config_dir(app: &AppType) -> std::path::PathBuf {
    match app {
        AppType::Pi => crate::pi_config::get_pi_dir(),
        AppType::Omp => crate::omp_config::get_omp_dir(),
    }
}

#[tauri::command]
pub async fn get_config_dir(app: String) -> Result<String, String> {
    let app = AppType::from_str(&app).map_err(|e| e.to_string())?;
    Ok(config_dir(&app).to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_config_folder(handle: AppHandle, app: String) -> Result<bool, String> {
    let app = AppType::from_str(&app).map_err(|e| e.to_string())?;
    let dir = config_dir(&app);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create directory: {e}"))?;
    handle
        .opener()
        .open_path(dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("Failed to open directory: {e}"))?;
    Ok(true)
}

#[tauri::command]
pub async fn pick_directory(
    app: AppHandle,
    #[allow(non_snake_case)] defaultPath: Option<String>,
) -> Result<Option<String>, String> {
    let initial = defaultPath
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    let result = tauri::async_runtime::spawn_blocking(move || {
        let mut picker = app.dialog().file();
        if let Some(path) = initial {
            picker = picker.set_directory(path);
        }
        picker.blocking_pick_folder()
    })
    .await
    .map_err(|e| format!("Failed to open directory picker: {e}"))?;
    match result {
        Some(path) => path
            .simplified()
            .into_path()
            .map(|path| Some(path.to_string_lossy().to_string()))
            .map_err(|e| format!("Failed to resolve selected directory: {e}")),
        None => Ok(None),
    }
}

#[tauri::command]
pub async fn get_app_config_path() -> Result<String, String> {
    Ok(crate::config::get_app_config_path()
        .to_string_lossy()
        .to_string())
}

#[tauri::command]
pub async fn open_app_config_folder(handle: AppHandle) -> Result<bool, String> {
    let dir = crate::config::get_app_config_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("Failed to create directory: {e}"))?;
    handle
        .opener()
        .open_path(dir.to_string_lossy().to_string(), None::<String>)
        .map_err(|e| format!("Failed to open directory: {e}"))?;
    Ok(true)
}
