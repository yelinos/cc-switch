use indexmap::IndexMap;
use std::str::FromStr;
use tauri::State;

use crate::app_config::AppType;
use crate::error::AppError;
use crate::provider::{Provider, UsageResult};
use crate::services::{ProviderService, ProviderSortUpdate, SwitchResult};
use crate::store::AppState;

#[tauri::command]
pub fn get_providers(
    state: State<'_, AppState>,
    app: String,
) -> Result<IndexMap<String, Provider>, String> {
    ProviderService::list(&state, AppType::from_str(&app).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_current_provider(state: State<'_, AppState>, app: String) -> Result<String, String> {
    ProviderService::current(&state, AppType::from_str(&app).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_provider(
    state: State<'_, AppState>,
    app: String,
    provider: Provider,
    #[allow(non_snake_case)] addToLive: Option<bool>,
) -> Result<bool, String> {
    ProviderService::add(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        provider,
        addToLive.unwrap_or(true),
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_provider(
    state: State<'_, AppState>,
    app: String,
    provider: Provider,
    #[allow(non_snake_case)] originalId: Option<String>,
) -> Result<bool, String> {
    ProviderService::update(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        originalId.as_deref(),
        provider,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_provider(
    state: State<'_, AppState>,
    app: String,
    id: String,
) -> Result<bool, String> {
    ProviderService::delete(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        &id,
    )
    .map(|_| true)
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_provider_from_live_config(
    state: State<'_, AppState>,
    app: String,
    id: String,
) -> Result<bool, String> {
    ProviderService::remove_from_live_config(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        &id,
    )
    .map(|_| true)
    .map_err(|e| e.to_string())
}

fn switch_provider_internal(
    state: &AppState,
    app: AppType,
    id: &str,
) -> Result<SwitchResult, AppError> {
    ProviderService::switch(state, app, id)
}

#[cfg_attr(not(feature = "test-hooks"), doc(hidden))]
pub fn switch_provider_test_hook(
    state: &AppState,
    app: AppType,
    id: &str,
) -> Result<SwitchResult, AppError> {
    switch_provider_internal(state, app, id)
}

#[tauri::command]
pub fn switch_provider(
    state: State<'_, AppState>,
    app: String,
    id: String,
) -> Result<SwitchResult, String> {
    switch_provider_internal(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        &id,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_providers_sort_order(
    state: State<'_, AppState>,
    app: String,
    updates: Vec<ProviderSortUpdate>,
) -> Result<bool, String> {
    ProviderService::update_sort_order(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        updates,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn queryProviderUsage(
    state: State<'_, AppState>,
    #[allow(non_snake_case)] providerId: String,
    app: String,
) -> Result<UsageResult, String> {
    ProviderService::query_usage(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        &providerId,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn testUsageScript(
    state: State<'_, AppState>,
    #[allow(non_snake_case)] providerId: String,
    app: String,
    #[allow(non_snake_case)] scriptCode: String,
    timeout: Option<u64>,
    #[allow(non_snake_case)] apiKey: Option<String>,
    #[allow(non_snake_case)] baseUrl: Option<String>,
    #[allow(non_snake_case)] accessToken: Option<String>,
    #[allow(non_snake_case)] userId: Option<String>,
    #[allow(non_snake_case)] templateType: Option<String>,
) -> Result<UsageResult, String> {
    ProviderService::test_usage_script(
        &state,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        &providerId,
        &scriptCode,
        timeout.unwrap_or(10),
        apiKey.as_deref(),
        baseUrl.as_deref(),
        accessToken.as_deref(),
        userId.as_deref(),
        templateType.as_deref(),
    )
    .await
    .map_err(|e| e.to_string())
}
