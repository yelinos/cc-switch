use tauri::State;

use crate::app_config::AppType;
use crate::error::AppError;
use crate::services::stream_check::{StreamCheckConfig, StreamCheckResult, StreamCheckService};
use crate::store::AppState;

#[tauri::command]
pub async fn stream_check_provider(
    state: State<'_, AppState>,
    provider_id: String,
    app: String,
) -> Result<StreamCheckResult, AppError> {
    let app = AppType::parse(&app)?;
    let provider = state
        .db
        .get_provider_by_id(&provider_id, app.as_str())?
        .ok_or_else(|| AppError::InvalidInput(format!("Provider not found: {provider_id}")))?;
    let config = state.db.get_stream_check_config()?;
    let result = StreamCheckService::check_with_retry(&app, &provider, &config, None).await?;
    let _ = state
        .db
        .save_stream_check_log(&provider.id, &provider.name, app.as_str(), &result);
    Ok(result)
}

#[tauri::command]
pub async fn stream_check_all_providers(
    state: State<'_, AppState>,
    app: String,
) -> Result<Vec<(String, StreamCheckResult)>, AppError> {
    let app = AppType::parse(&app)?;
    let providers = state.db.get_all_providers(app.as_str())?;
    let config = state.db.get_stream_check_config()?;
    let mut results = Vec::new();
    for provider in providers.values() {
        if provider
            .settings_config
            .get("baseUrl")
            .and_then(serde_json::Value::as_str)
            .is_none()
        {
            continue;
        }
        let result = StreamCheckService::check_with_retry(&app, provider, &config, None).await?;
        let _ = state
            .db
            .save_stream_check_log(&provider.id, &provider.name, app.as_str(), &result);
        results.push((provider.id.clone(), result));
    }
    Ok(results)
}

#[tauri::command]
pub fn get_stream_check_config(state: State<'_, AppState>) -> Result<StreamCheckConfig, AppError> {
    state.db.get_stream_check_config()
}

#[tauri::command]
pub fn save_stream_check_config(
    state: State<'_, AppState>,
    config: StreamCheckConfig,
) -> Result<(), AppError> {
    state.db.save_stream_check_config(&config)
}
