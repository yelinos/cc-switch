mod usage;

use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

use crate::app_config::AppType;
use crate::error::AppError;
use crate::provider::{Provider, ProviderMeta, UsageResult};
use crate::store::AppState;

pub struct ProviderService;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SwitchResult {
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderSortUpdate {
    pub id: String,
    pub sort_index: usize,
}

fn is_live_managed(provider: &Provider) -> bool {
    provider
        .meta
        .as_ref()
        .and_then(|meta| meta.live_config_managed)
        .unwrap_or(false)
}

fn set_live_managed(provider: &mut Provider, value: bool) {
    let meta = provider.meta.get_or_insert_with(ProviderMeta::default);
    meta.live_config_managed = Some(value);
}

fn live_providers(app: &AppType) -> Result<serde_json::Map<String, serde_json::Value>, AppError> {
    match app {
        AppType::Pi => crate::pi_config::get_providers(),
        AppType::Omp => crate::omp_config::get_providers(),
    }
}

fn write_live(app: &AppType, provider: &Provider) -> Result<(), AppError> {
    match app {
        AppType::Pi => {
            crate::pi_config::set_provider(&provider.id, provider.settings_config.clone())
        }
        AppType::Omp => {
            crate::omp_config::set_provider(&provider.id, provider.settings_config.clone())
        }
    }
}

fn remove_live(app: &AppType, id: &str) -> Result<(), AppError> {
    match app {
        AppType::Pi => crate::pi_config::remove_provider(id),
        AppType::Omp => crate::omp_config::remove_provider(id),
    }
}

fn apply_defaults(app: &AppType, provider: &Provider) -> Result<(), AppError> {
    match app {
        AppType::Pi => {
            crate::pi_config::apply_switch_defaults(&provider.id, &provider.settings_config)
        }
        AppType::Omp => {
            crate::omp_config::apply_switch_defaults(&provider.id, &provider.settings_config)
        }
    }
}

fn native_default(app: &AppType) -> Result<Option<String>, AppError> {
    match app {
        AppType::Pi => crate::pi_config::get_default_provider_id(),
        AppType::Omp => crate::omp_config::get_default_provider_id(),
    }
}

fn validate_provider(provider: &Provider) -> Result<(), AppError> {
    if provider.id.trim().is_empty() {
        return Err(AppError::InvalidInput(
            "Provider key cannot be empty".to_string(),
        ));
    }
    if !provider.settings_config.is_object() {
        return Err(AppError::InvalidInput(
            "Pi provider configuration must be a JSON object".to_string(),
        ));
    }
    if crate::pi_config::first_model_id(&provider.settings_config).is_none() {
        return Err(AppError::InvalidInput(
            "Pi / Oh My Pi providers require at least one model with an ID".to_string(),
        ));
    }
    if let Some(script) = provider
        .meta
        .as_ref()
        .and_then(|meta| meta.usage_script.as_ref())
    {
        usage::validate_usage_script(script)?;
    }
    Ok(())
}

impl ProviderService {
    pub fn list(state: &AppState, app: AppType) -> Result<IndexMap<String, Provider>, AppError> {
        state.db.get_all_providers(app.as_str())
    }

    pub fn current(state: &AppState, app: AppType) -> Result<String, AppError> {
        if let Some(id) = native_default(&app)? {
            if state.db.get_provider_by_id(&id, app.as_str())?.is_some() {
                return Ok(id);
            }
        }
        Ok(state
            .db
            .get_current_provider(app.as_str())?
            .unwrap_or_default())
    }

    pub fn add(
        state: &AppState,
        app: AppType,
        mut provider: Provider,
        add_to_live: bool,
    ) -> Result<bool, AppError> {
        validate_provider(&provider)?;
        if state
            .db
            .get_provider_by_id(&provider.id, app.as_str())?
            .is_some()
        {
            return Err(AppError::InvalidInput(format!(
                "Provider '{}' already exists",
                provider.id
            )));
        }
        if add_to_live {
            write_live(&app, &provider)?;
        }
        set_live_managed(&mut provider, add_to_live);
        state.db.save_provider(app.as_str(), &provider)?;
        Ok(true)
    }

    pub fn update(
        state: &AppState,
        app: AppType,
        original_id: Option<&str>,
        mut provider: Provider,
    ) -> Result<bool, AppError> {
        validate_provider(&provider)?;
        let original_id = original_id
            .map(str::to_string)
            .unwrap_or_else(|| provider.id.clone());
        let existing = state
            .db
            .get_provider_by_id(&original_id, app.as_str())?
            .ok_or_else(|| AppError::InvalidInput(format!("Provider '{original_id}' not found")))?;
        let managed =
            is_live_managed(&existing) || live_providers(&app)?.contains_key(&original_id);

        if original_id != provider.id {
            if managed {
                return Err(AppError::InvalidInput(
                    "Remove the provider from the live config before changing its key".to_string(),
                ));
            }
            if state
                .db
                .get_provider_by_id(&provider.id, app.as_str())?
                .is_some()
                || live_providers(&app)?.contains_key(&provider.id)
            {
                return Err(AppError::InvalidInput(format!(
                    "Provider '{}' already exists",
                    provider.id
                )));
            }
            set_live_managed(&mut provider, false);
            state.db.save_provider(app.as_str(), &provider)?;
            state.db.delete_provider(app.as_str(), &original_id)?;
            if Self::current(state, app.clone())? == original_id {
                crate::settings::set_current_provider(&app, Some(&provider.id))?;
                state.db.set_current_provider(app.as_str(), &provider.id)?;
            }
            return Ok(true);
        }

        set_live_managed(&mut provider, managed);
        if managed {
            write_live(&app, &provider)?;
        }
        state.db.save_provider(app.as_str(), &provider)?;
        Ok(true)
    }

    pub fn delete(state: &AppState, app: AppType, id: &str) -> Result<(), AppError> {
        let selected = Self::current(state, app.clone())? == id;
        let exists_live = live_providers(&app)?.contains_key(id);
        if exists_live {
            remove_live(&app, id)?;
        }
        state.db.delete_provider(app.as_str(), id)?;
        if selected {
            crate::settings::set_current_provider(&app, None)?;
        }
        Ok(())
    }

    pub fn remove_from_live_config(
        state: &AppState,
        app: AppType,
        id: &str,
    ) -> Result<(), AppError> {
        if live_providers(&app)?.contains_key(id) {
            remove_live(&app, id)?;
        }
        if let Some(mut provider) = state.db.get_provider_by_id(id, app.as_str())? {
            set_live_managed(&mut provider, false);
            state.db.save_provider(app.as_str(), &provider)?;
        }
        Ok(())
    }

    pub fn switch(state: &AppState, app: AppType, id: &str) -> Result<SwitchResult, AppError> {
        let mut provider = state
            .db
            .get_provider_by_id(id, app.as_str())?
            .ok_or_else(|| AppError::InvalidInput(format!("Provider '{id}' not found")))?;
        validate_provider(&provider)?;
        write_live(&app, &provider)?;
        apply_defaults(&app, &provider)?;
        set_live_managed(&mut provider, true);
        state.db.save_provider(app.as_str(), &provider)?;
        state.db.set_current_provider(app.as_str(), id)?;
        crate::settings::set_current_provider(&app, Some(id))?;
        Ok(SwitchResult::default())
    }

    pub fn sync_current_to_live(state: &AppState) -> Result<(), AppError> {
        for app in AppType::all() {
            let providers = state.db.get_all_providers(app.as_str())?;
            for provider in providers
                .values()
                .filter(|provider| is_live_managed(provider))
            {
                write_live(&app, provider)?;
            }
            let current = Self::current(state, app.clone())?;
            if let Some(provider) = providers.get(&current) {
                write_live(&app, provider)?;
                apply_defaults(&app, provider)?;
            }
        }
        Ok(())
    }

    pub fn update_sort_order(
        state: &AppState,
        app: AppType,
        updates: Vec<ProviderSortUpdate>,
    ) -> Result<bool, AppError> {
        let mut providers = state.db.get_all_providers(app.as_str())?;
        for update in updates {
            if let Some(provider) = providers.get_mut(&update.id) {
                provider.sort_index = Some(update.sort_index);
                state.db.save_provider(app.as_str(), provider)?;
            }
        }
        Ok(true)
    }

    pub async fn query_usage(
        state: &AppState,
        app: AppType,
        provider_id: &str,
    ) -> Result<UsageResult, AppError> {
        usage::query_usage(state, app, provider_id).await
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn test_usage_script(
        state: &AppState,
        app: AppType,
        provider_id: &str,
        script_code: &str,
        timeout: u64,
        api_key: Option<&str>,
        base_url: Option<&str>,
        access_token: Option<&str>,
        user_id: Option<&str>,
        template_type: Option<&str>,
    ) -> Result<UsageResult, AppError> {
        usage::test_usage_script(
            state,
            app,
            provider_id,
            script_code,
            timeout,
            api_key,
            base_url,
            access_token,
            user_id,
            template_type,
        )
        .await
    }
}

fn import_from_live(
    state: &AppState,
    app: AppType,
    live: serde_json::Map<String, serde_json::Value>,
) -> Result<usize, AppError> {
    let mut changed = 0;
    for (id, settings_config) in live {
        if id.trim().is_empty() {
            continue;
        }
        if let Some(mut provider) = state.db.get_provider_by_id(&id, app.as_str())? {
            if provider.settings_config != settings_config || !is_live_managed(&provider) {
                provider.settings_config = settings_config;
                set_live_managed(&mut provider, true);
                state.db.save_provider(app.as_str(), &provider)?;
                changed += 1;
            }
        } else {
            let mut provider = Provider::with_id(id.clone(), id, settings_config, None);
            set_live_managed(&mut provider, true);
            state.db.save_provider(app.as_str(), &provider)?;
            changed += 1;
        }
    }
    if let Some(default_id) = native_default(&app)? {
        if state
            .db
            .get_provider_by_id(&default_id, app.as_str())?
            .is_some()
        {
            state.db.set_current_provider(app.as_str(), &default_id)?;
            crate::settings::set_current_provider(&app, Some(&default_id))?;
        }
    }
    Ok(changed)
}

pub fn import_pi_providers_from_live(state: &AppState) -> Result<usize, AppError> {
    import_from_live(state, AppType::Pi, crate::pi_config::get_providers()?)
}

pub fn import_omp_providers_from_live(state: &AppState) -> Result<usize, AppError> {
    import_from_live(state, AppType::Omp, crate::omp_config::get_providers()?)
}
