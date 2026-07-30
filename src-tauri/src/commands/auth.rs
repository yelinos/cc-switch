use tauri::State;

use crate::codex_oauth_auth::{CodexOAuthError, OAuthAccount, OAuthDeviceCodeResponse};
use crate::commands::codex_oauth::CodexOAuthState;

const AUTH_PROVIDER_CODEX_OAUTH: &str = "codex_oauth";

#[derive(Debug, Clone, serde::Serialize)]
pub struct ManagedAuthAccount {
    pub id: String,
    pub provider: String,
    pub login: String,
    pub avatar_url: Option<String>,
    pub authenticated_at: i64,
    pub is_default: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ManagedAuthStatus {
    pub provider: String,
    pub authenticated: bool,
    pub default_account_id: Option<String>,
    pub migration_error: Option<String>,
    pub accounts: Vec<ManagedAuthAccount>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ManagedAuthDeviceCodeResponse {
    pub provider: String,
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: u64,
    pub interval: u64,
}

fn ensure_provider(value: &str) -> Result<(), String> {
    if value == AUTH_PROVIDER_CODEX_OAUTH {
        Ok(())
    } else {
        Err(format!("Unsupported auth provider: {value}"))
    }
}

fn map_account(account: OAuthAccount, default_id: Option<&str>) -> ManagedAuthAccount {
    ManagedAuthAccount {
        is_default: default_id == Some(account.id.as_str()),
        id: account.id,
        provider: AUTH_PROVIDER_CODEX_OAUTH.to_string(),
        login: account.login,
        avatar_url: account.avatar_url,
        authenticated_at: account.authenticated_at,
    }
}

fn map_device(response: OAuthDeviceCodeResponse) -> ManagedAuthDeviceCodeResponse {
    ManagedAuthDeviceCodeResponse {
        provider: AUTH_PROVIDER_CODEX_OAUTH.to_string(),
        device_code: response.device_code,
        user_code: response.user_code,
        verification_uri: response.verification_uri,
        expires_in: response.expires_in,
        interval: response.interval,
    }
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_start_login(
    auth_provider: String,
    _github_domain: Option<String>,
    state: State<'_, CodexOAuthState>,
) -> Result<ManagedAuthDeviceCodeResponse, String> {
    ensure_provider(&auth_provider)?;
    let manager = state.0.read().await;
    manager
        .start_device_flow()
        .await
        .map(map_device)
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_poll_for_account(
    auth_provider: String,
    device_code: String,
    _github_domain: Option<String>,
    state: State<'_, CodexOAuthState>,
) -> Result<Option<ManagedAuthAccount>, String> {
    ensure_provider(&auth_provider)?;
    let manager = state.0.write().await;
    match manager.poll_for_token(&device_code).await {
        Ok(account) => {
            let default_id = manager.get_status().await.default_account_id;
            Ok(account.map(|value| map_account(value, default_id.as_deref())))
        }
        Err(CodexOAuthError::AuthorizationPending) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_list_accounts(
    auth_provider: String,
    state: State<'_, CodexOAuthState>,
) -> Result<Vec<ManagedAuthAccount>, String> {
    ensure_provider(&auth_provider)?;
    let status = state.0.read().await.get_status().await;
    let default_id = status.default_account_id;
    Ok(status
        .accounts
        .into_iter()
        .map(|account| map_account(account, default_id.as_deref()))
        .collect())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_get_status(
    auth_provider: String,
    state: State<'_, CodexOAuthState>,
) -> Result<ManagedAuthStatus, String> {
    ensure_provider(&auth_provider)?;
    let status = state.0.read().await.get_status().await;
    let default_id = status.default_account_id;
    Ok(ManagedAuthStatus {
        provider: AUTH_PROVIDER_CODEX_OAUTH.to_string(),
        authenticated: status.authenticated,
        default_account_id: default_id.clone(),
        migration_error: None,
        accounts: status
            .accounts
            .into_iter()
            .map(|account| map_account(account, default_id.as_deref()))
            .collect(),
    })
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_remove_account(
    auth_provider: String,
    account_id: String,
    state: State<'_, CodexOAuthState>,
) -> Result<(), String> {
    ensure_provider(&auth_provider)?;
    state
        .0
        .write()
        .await
        .remove_account(&account_id)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_set_default_account(
    auth_provider: String,
    account_id: String,
    state: State<'_, CodexOAuthState>,
) -> Result<(), String> {
    ensure_provider(&auth_provider)?;
    state
        .0
        .write()
        .await
        .set_default_account(&account_id)
        .await
        .map_err(|error| error.to_string())
}

#[tauri::command(rename_all = "camelCase")]
pub async fn auth_logout(
    auth_provider: String,
    state: State<'_, CodexOAuthState>,
) -> Result<(), String> {
    ensure_provider(&auth_provider)?;
    state
        .0
        .write()
        .await
        .clear_auth()
        .await
        .map_err(|error| error.to_string())
}
