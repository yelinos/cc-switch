use serde_json::{Map, Value};

use super::utils::decode_base64_param;
use super::DeepLinkImportRequest;
use crate::app_config::AppType;
use crate::error::AppError;
use crate::provider::{Provider, ProviderMeta, UsageScript};
use crate::services::ProviderService;
use crate::store::AppState;

fn decoded_config(request: &DeepLinkImportRequest) -> Result<Option<Value>, AppError> {
    let Some(encoded) = request.config.as_deref() else {
        return Ok(None);
    };
    let bytes = decode_base64_param("config", encoded)?;
    let text = String::from_utf8(bytes)
        .map_err(|e| AppError::InvalidInput(format!("Invalid UTF-8 config: {e}")))?;
    if request
        .config_format
        .as_deref()
        .is_some_and(|format| format.eq_ignore_ascii_case("toml"))
    {
        let value: toml::Value = toml::from_str(&text)
            .map_err(|e| AppError::InvalidInput(format!("Invalid TOML config: {e}")))?;
        return serde_json::to_value(value)
            .map(Some)
            .map_err(|e| AppError::Config(e.to_string()));
    }
    serde_json::from_str(&text)
        .map(Some)
        .map_err(|e| AppError::InvalidInput(format!("Invalid JSON config: {e}")))
}

fn first_string(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| value.get(*key).and_then(Value::as_str).map(str::to_string))
}

pub fn parse_and_merge_config(
    request: &DeepLinkImportRequest,
) -> Result<DeepLinkImportRequest, AppError> {
    if request.config_url.is_some() {
        return Err(AppError::InvalidInput(
            "Remote deep-link configs are not supported; use the config parameter".into(),
        ));
    }
    let mut merged = request.clone();
    if let Some(config) = decoded_config(request)? {
        if merged.endpoint.is_none() {
            merged.endpoint = first_string(&config, &["baseUrl", "baseURL", "endpoint"]);
        }
        if merged.api_key.is_none() {
            merged.api_key = first_string(&config, &["apiKey", "api_key"]);
        }
        if merged.model.is_none() {
            merged.model = first_string(&config, &["model"]).or_else(|| {
                config
                    .get("models")?
                    .as_array()?
                    .first()?
                    .get("id")?
                    .as_str()
                    .map(str::to_string)
            });
        }
    }
    Ok(merged)
}

fn parse_app(request: &DeepLinkImportRequest) -> Result<AppType, AppError> {
    AppType::parse(request.app.as_deref().unwrap_or("pi"))
}

pub fn import_provider_from_deeplink(
    state: &AppState,
    request: DeepLinkImportRequest,
) -> Result<String, AppError> {
    if request.resource != "provider" {
        return Err(AppError::InvalidInput(format!(
            "Expected provider resource, got '{}'",
            request.resource
        )));
    }
    let app = parse_app(&request)?;
    let request = parse_and_merge_config(&request)?;
    let name = request
        .name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| AppError::InvalidInput("Provider name is required".into()))?;

    let mut config = decoded_config(&request)?.unwrap_or_else(|| Value::Object(Map::new()));
    let object = config
        .as_object_mut()
        .ok_or_else(|| AppError::InvalidInput("Provider config must be an object".into()))?;
    if let Some(endpoint) = request
        .endpoint
        .as_deref()
        .and_then(|value| value.split(',').next())
    {
        object.insert(
            "baseUrl".into(),
            Value::String(endpoint.trim().trim_end_matches('/').into()),
        );
    }
    if let Some(api_key) = request.api_key.clone() {
        object.insert("apiKey".into(), Value::String(api_key));
    }
    if let Some(model) = request.model.clone() {
        object
            .entry("models")
            .or_insert_with(|| serde_json::json!([{ "id": model, "name": model }]));
    }

    let id = format!("imported-{}", uuid::Uuid::new_v4());
    let mut provider = Provider::with_id(id.clone(), name.into(), config, request.homepage.clone());
    provider.notes = request.notes.clone();
    provider.icon = request.icon.clone();
    provider.category = Some("custom".into());
    if let Some(code) = request.usage_script.as_deref() {
        let bytes = decode_base64_param("usageScript", code)?;
        let code = String::from_utf8(bytes).map_err(|e| AppError::InvalidInput(e.to_string()))?;
        provider.meta = Some(ProviderMeta {
            usage_script: Some(UsageScript {
                enabled: request.usage_enabled.unwrap_or(true),
                language: "javascript".into(),
                code,
                timeout: Some(10),
                api_key: request.usage_api_key,
                base_url: request.usage_base_url,
                access_token: request.usage_access_token,
                user_id: request.usage_user_id,
                template_type: Some("custom".into()),
                auto_query_interval: request.usage_auto_interval,
                extra: std::collections::HashMap::new(),
            }),
            ..ProviderMeta::default()
        });
    }
    ProviderService::add(
        state,
        app.clone(),
        provider,
        request.enabled.unwrap_or(false),
    )?;
    if request.enabled.unwrap_or(false) {
        ProviderService::switch(state, app, &id)?;
    }
    Ok(id)
}
