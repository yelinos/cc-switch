use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::app_config::AppType;
use crate::database::Profile;
use crate::error::AppError;
use crate::services::{McpService, PromptService, ProviderService, SkillService};
use crate::store::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProfileScope {
    Pi,
    Omp,
}

impl ProfileScope {
    pub const ALL: [Self; 2] = [Self::Pi, Self::Omp];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Omp => "omp",
        }
    }
    pub fn parse(value: &str) -> Result<Self, AppError> {
        match value {
            "pi" => Ok(Self::Pi),
            "omp" => Ok(Self::Omp),
            _ => Err(AppError::InvalidInput(format!(
                "Unknown profile scope: {value}"
            ))),
        }
    }
    pub fn app(self) -> AppType {
        match self {
            Self::Pi => AppType::Pi,
            Self::Omp => AppType::Omp,
        }
    }
    pub fn apps(self) -> &'static [AppType] {
        match self {
            Self::Pi => &[AppType::Pi],
            Self::Omp => &[AppType::Omp],
        }
    }
    pub fn for_app(app: &AppType) -> Self {
        match app {
            AppType::Pi => Self::Pi,
            AppType::Omp => Self::Omp,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PerApp<T> {
    pub pi: T,
    pub omp: T,
}

impl<T> PerApp<T> {
    pub fn get(&self, app: &AppType) -> &T {
        match app {
            AppType::Pi => &self.pi,
            AppType::Omp => &self.omp,
        }
    }
    pub fn get_mut(&mut self, app: &AppType) -> &mut T {
        match app {
            AppType::Pi => &mut self.pi,
            AppType::Omp => &mut self.omp,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfilePayload {
    pub providers: PerApp<Option<String>>,
    pub mcp: PerApp<Option<Vec<String>>>,
    pub skills: PerApp<Option<Vec<String>>>,
    pub prompts: PerApp<Option<String>>,
}

impl ProfilePayload {
    pub fn merge_scope_from(&mut self, other: &Self, scope: ProfileScope) {
        let app = scope.app();
        *self.providers.get_mut(&app) = other.providers.get(&app).clone();
        *self.mcp.get_mut(&app) = other.mcp.get(&app).clone();
        *self.skills.get_mut(&app) = other.skills.get(&app).clone();
        *self.prompts.get_mut(&app) = other.prompts.get(&app).clone();
    }
    pub fn scope_captured(&self, scope: ProfileScope) -> bool {
        let app = scope.app();
        self.providers.get(&app).is_some()
            || self.mcp.get(&app).is_some()
            || self.skills.get(&app).is_some()
            || self.prompts.get(&app).is_some()
    }
}

fn plan_toggles(
    current: &[(String, bool)],
    target_ids: &[String],
) -> (Vec<(String, bool)>, Vec<String>) {
    let existing: HashSet<&str> = current.iter().map(|(id, _)| id.as_str()).collect();
    let target: HashSet<&str> = target_ids.iter().map(String::as_str).collect();
    let toggles = current
        .iter()
        .filter(|(id, enabled)| target.contains(id.as_str()) != *enabled)
        .map(|(id, enabled)| (id.clone(), !enabled))
        .collect();
    let missing = target_ids
        .iter()
        .filter(|id| !existing.contains(id.as_str()))
        .cloned()
        .collect();
    (toggles, missing)
}

pub struct ProfileService;

impl ProfileService {
    pub fn snapshot_current(
        state: &AppState,
        scope: ProfileScope,
    ) -> Result<ProfilePayload, AppError> {
        let app = scope.app();
        let mut payload = ProfilePayload::default();
        *payload.providers.get_mut(&app) =
            crate::settings::get_effective_current_provider(&state.db, &app)?;
        if app == AppType::Omp {
            let servers = state.db.get_all_mcp_servers()?;
            *payload.mcp.get_mut(&app) = Some(
                servers
                    .values()
                    .filter(|s| s.apps.omp)
                    .map(|s| s.id.clone())
                    .collect(),
            );
        }
        let skills = state.db.get_all_installed_skills()?;
        *payload.skills.get_mut(&app) = Some(
            skills
                .values()
                .filter(|s| s.apps.is_enabled_for(&app))
                .map(|s| s.id.clone())
                .collect(),
        );
        *payload.prompts.get_mut(&app) = state
            .db
            .get_prompts(app.as_str())?
            .values()
            .find(|p| p.enabled)
            .map(|p| p.id.clone());
        Ok(payload)
    }

    pub fn list(state: &AppState) -> Result<Vec<Profile>, AppError> {
        state.db.get_all_profiles()
    }

    pub fn create(state: &AppState, name: &str, scope: ProfileScope) -> Result<Profile, AppError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::InvalidInput("Profile name is empty".into()));
        }
        let now = chrono::Utc::now().timestamp();
        let profile = Profile {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
            payload: serde_json::to_string(&Self::snapshot_current(state, scope)?)
                .map_err(|e| AppError::Config(e.to_string()))?,
            sort_order: None,
            created_at: Some(now),
            updated_at: Some(now),
        };
        state.db.save_profile(&profile)?;
        Ok(profile)
    }

    pub fn update(
        state: &AppState,
        id: &str,
        name: Option<String>,
        resnapshot: bool,
        scope: Option<ProfileScope>,
    ) -> Result<Profile, AppError> {
        let mut profile = state
            .db
            .get_profile(id)?
            .ok_or_else(|| AppError::InvalidInput(format!("Profile not found: {id}")))?;
        if let Some(name) = name {
            let name = name.trim();
            if name.is_empty() {
                return Err(AppError::InvalidInput("Profile name is empty".into()));
            }
            profile.name = name.into();
        }
        if resnapshot {
            let scope = scope
                .ok_or_else(|| AppError::InvalidInput("Resnapshot requires a scope".into()))?;
            let mut payload: ProfilePayload =
                serde_json::from_str(&profile.payload).unwrap_or_default();
            payload.merge_scope_from(&Self::snapshot_current(state, scope)?, scope);
            profile.payload =
                serde_json::to_string(&payload).map_err(|e| AppError::Config(e.to_string()))?;
        }
        profile.updated_at = Some(chrono::Utc::now().timestamp());
        state.db.save_profile(&profile)?;
        Ok(profile)
    }

    pub fn delete(state: &AppState, id: &str) -> Result<(), AppError> {
        state.db.delete_profile(id)?;
        for scope in ProfileScope::ALL {
            if state.db.get_current_profile_id(scope.as_str())?.as_deref() == Some(id) {
                state.db.set_current_profile_id(scope.as_str(), None)?;
            }
        }
        Ok(())
    }

    pub fn apply(
        state: &AppState,
        profile_id: &str,
        scope: ProfileScope,
    ) -> Result<Vec<String>, AppError> {
        let mut warnings = Vec::new();
        if let Some(current) = state.db.get_current_profile_id(scope.as_str())? {
            if current != profile_id {
                if let Err(error) = Self::update(state, &current, None, true, Some(scope)) {
                    warnings.push(format!("Could not save current profile: {error}"));
                }
            }
        }
        let profile = state
            .db
            .get_profile(profile_id)?
            .ok_or_else(|| AppError::InvalidInput(format!("Profile not found: {profile_id}")))?;
        let payload: ProfilePayload =
            serde_json::from_str(&profile.payload).map_err(|e| AppError::Config(e.to_string()))?;
        let app = scope.app();
        if !payload.scope_captured(scope) {
            warnings.push(format!("No {} snapshot has been captured", scope.as_str()));
        }

        if let Some(provider_id) = payload.providers.get(&app) {
            if let Err(error) = ProviderService::switch(state, app.clone(), provider_id) {
                warnings.push(format!("Provider: {error}"));
            }
        }
        if app == AppType::Omp {
            if let Some(target) = payload.mcp.get(&app) {
                let current: Vec<_> = state
                    .db
                    .get_all_mcp_servers()?
                    .values()
                    .map(|s| (s.id.clone(), s.apps.omp))
                    .collect();
                let (toggles, missing) = plan_toggles(&current, target);
                for id in missing {
                    warnings.push(format!("MCP '{id}' no longer exists"));
                }
                for (id, enabled) in toggles {
                    if let Err(error) = McpService::toggle_app(state, &id, AppType::Omp, enabled) {
                        warnings.push(format!("MCP '{id}': {error}"));
                    }
                }
            }
        }
        if let Some(target) = payload.skills.get(&app) {
            let current: Vec<_> = state
                .db
                .get_all_installed_skills()?
                .values()
                .map(|s| (s.id.clone(), s.apps.is_enabled_for(&app)))
                .collect();
            let (toggles, missing) = plan_toggles(&current, target);
            for id in missing {
                warnings.push(format!("Skill '{id}' no longer exists"));
            }
            for (id, enabled) in toggles {
                if let Err(error) = SkillService::toggle_app(&state.db, &id, &app, enabled) {
                    warnings.push(format!("Skill '{id}': {error}"));
                }
            }
        }
        if let Some(prompt_id) = payload.prompts.get(&app) {
            if let Err(error) = PromptService::enable_prompt(state, app.clone(), prompt_id) {
                warnings.push(format!("Prompt: {error}"));
            }
        }
        state
            .db
            .set_current_profile_id(scope.as_str(), Some(profile_id))?;
        Ok(warnings)
    }
}
