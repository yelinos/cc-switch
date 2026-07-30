use serde::Serialize;
use tauri::{Emitter, State};

use crate::database::Profile;
use crate::services::profile::{ProfilePayload, ProfileScope, ProfileService};
use crate::store::AppState;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub id: String,
    pub name: String,
    pub payload: ProfilePayload,
    pub created_at: Option<i64>,
    pub updated_at: Option<i64>,
}

impl From<Profile> for ProfileDto {
    fn from(profile: Profile) -> Self {
        Self {
            id: profile.id,
            name: profile.name,
            payload: serde_json::from_str(&profile.payload).unwrap_or_default(),
            created_at: profile.created_at,
            updated_at: profile.updated_at,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CurrentProfileIds {
    pub pi: Option<String>,
    pub omp: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfilesResponse {
    pub profiles: Vec<ProfileDto>,
    pub current_ids: CurrentProfileIds,
}

fn emit_apply_events(app: &tauri::AppHandle, state: &AppState, id: &str, scope: ProfileScope) {
    let app_type = scope.app();
    let provider_id = crate::settings::get_effective_current_provider(&state.db, &app_type)
        .ok()
        .flatten()
        .unwrap_or_default();
    let _ = app.emit(
        "provider-switched",
        serde_json::json!({
            "appType": app_type.as_str(),
            "providerId": provider_id,
        }),
    );
    let _ = app.emit(
        "profile-applied",
        serde_json::json!({ "profileId": id, "scope": scope.as_str() }),
    );
    crate::tray::refresh_tray_menu(app);
}

#[tauri::command]
pub fn list_profiles(state: State<'_, AppState>) -> Result<ProfilesResponse, String> {
    Ok(ProfilesResponse {
        profiles: ProfileService::list(&state)
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(Into::into)
            .collect(),
        current_ids: CurrentProfileIds {
            pi: state
                .db
                .get_current_profile_id("pi")
                .map_err(|e| e.to_string())?,
            omp: state
                .db
                .get_current_profile_id("omp")
                .map_err(|e| e.to_string())?,
        },
    })
}

#[tauri::command]
pub fn create_profile(
    state: State<'_, AppState>,
    name: String,
    scope: String,
) -> Result<ProfileDto, String> {
    let scope = ProfileScope::parse(&scope).map_err(|e| e.to_string())?;
    ProfileService::create(&state, &name, scope)
        .map(Into::into)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_profile(
    state: State<'_, AppState>,
    id: String,
    name: Option<String>,
    resnapshot: Option<bool>,
    scope: Option<String>,
) -> Result<ProfileDto, String> {
    let scope = scope
        .map(|value| ProfileScope::parse(&value))
        .transpose()
        .map_err(|e| e.to_string())?;
    ProfileService::update(&state, &id, name, resnapshot.unwrap_or(false), scope)
        .map(Into::into)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_profile(state: State<'_, AppState>, id: String) -> Result<(), String> {
    ProfileService::delete(&state, &id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn clear_current_profile(state: State<'_, AppState>, scope: String) -> Result<(), String> {
    let scope = ProfileScope::parse(&scope).map_err(|e| e.to_string())?;
    state
        .db
        .set_current_profile_id(scope.as_str(), None)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn apply_profile(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    id: String,
    scope: String,
) -> Result<Vec<String>, String> {
    let scope = ProfileScope::parse(&scope).map_err(|e| e.to_string())?;
    let warnings = ProfileService::apply(&state, &id, scope).map_err(|e| e.to_string())?;
    emit_apply_events(&app, &state, &id, scope);
    Ok(warnings)
}
