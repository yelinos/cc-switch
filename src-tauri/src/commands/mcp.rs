use indexmap::IndexMap;
use std::str::FromStr;
use tauri::State;

use crate::app_config::{AppType, McpServer};
use crate::services::McpService;
use crate::store::AppState;

#[tauri::command]
pub fn get_mcp_servers(state: State<'_, AppState>) -> Result<IndexMap<String, McpServer>, String> {
    McpService::get_all_servers(&state).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn upsert_mcp_server(state: State<'_, AppState>, server: McpServer) -> Result<(), String> {
    McpService::upsert_server(&state, server).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_mcp_server(state: State<'_, AppState>, id: String) -> Result<bool, String> {
    McpService::delete_server(&state, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_mcp_app(
    state: State<'_, AppState>,
    #[allow(non_snake_case)] serverId: String,
    app: String,
    enabled: bool,
) -> Result<(), String> {
    McpService::toggle_app(
        &state,
        &serverId,
        AppType::from_str(&app).map_err(|e| e.to_string())?,
        enabled,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn import_mcp_from_apps(state: State<'_, AppState>) -> Result<usize, String> {
    McpService::import_from_all_apps(&state).map_err(|e| e.to_string())
}
