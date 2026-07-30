use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// A Pi / Oh My Pi provider entry persisted by Pi Switch.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    #[serde(rename = "settingsConfig")]
    pub settings_config: Value,
    #[serde(rename = "websiteUrl", skip_serializing_if = "Option::is_none")]
    pub website_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(rename = "createdAt", skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    #[serde(rename = "sortIndex", skip_serializing_if = "Option::is_none")]
    pub sort_index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ProviderMeta>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(rename = "iconColor", skip_serializing_if = "Option::is_none")]
    pub icon_color: Option<String>,
}

impl Provider {
    pub fn with_id(
        id: String,
        name: String,
        settings_config: Value,
        website_url: Option<String>,
    ) -> Self {
        Self {
            id,
            name,
            settings_config,
            website_url,
            category: None,
            created_at: None,
            sort_index: None,
            notes: None,
            meta: None,
            icon: None,
            icon_color: None,
        }
    }

    pub fn resolve_usage_credentials(&self, _app: &crate::app_config::AppType) -> (String, String) {
        let base_url = self
            .settings_config
            .get("baseUrl")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim_end_matches('/')
            .to_string();
        let api_key = self
            .settings_config
            .get("apiKey")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        (base_url, api_key)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageScript {
    pub enabled: bool,
    #[serde(default = "default_script_language")]
    pub language: String,
    #[serde(default)]
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
    #[serde(rename = "apiKey", skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,
    #[serde(rename = "baseUrl", skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(rename = "accessToken", skip_serializing_if = "Option::is_none")]
    pub access_token: Option<String>,
    #[serde(rename = "userId", skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    #[serde(rename = "templateType", skip_serializing_if = "Option::is_none")]
    pub template_type: Option<String>,
    #[serde(rename = "autoQueryInterval", skip_serializing_if = "Option::is_none")]
    pub auto_query_interval: Option<u64>,
    /// Preserve future script options added by the renderer.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

fn default_script_language() -> String {
    "javascript".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProviderMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub usage_script: Option<UsageScript>,
    /// Whether this provider is currently materialized into the native Pi/OMP config.
    #[serde(rename = "liveConfigManaged", skip_serializing_if = "Option::is_none")]
    pub live_config_managed: Option<bool>,
    /// Preserve unknown metadata so editing a provider never destroys newer fields.
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageData {
    #[serde(rename = "planName", skip_serializing_if = "Option::is_none")]
    pub plan_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<String>,
    #[serde(rename = "isValid", skip_serializing_if = "Option::is_none")]
    pub is_valid: Option<bool>,
    #[serde(rename = "invalidMessage", skip_serializing_if = "Option::is_none")]
    pub invalid_message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub used: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Vec<UsageData>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Validate a custom HTTP User-Agent supplied by the model-fetch command.
pub fn parse_custom_user_agent(
    raw: Option<&str>,
) -> Result<Option<http::HeaderValue>, http::header::InvalidHeaderValue> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => http::HeaderValue::from_str(value).map(Some),
        None => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provider_meta_preserves_unknown_fields() {
        let value = serde_json::json!({
            "usage_script": { "enabled": true, "language": "javascript", "code": "({})" },
            "futureOption": { "enabled": true }
        });
        let meta: ProviderMeta = serde_json::from_value(value.clone()).expect("parse meta");
        assert!(meta
            .usage_script
            .as_ref()
            .is_some_and(|script| script.enabled));
        assert_eq!(serde_json::to_value(meta).expect("serialize meta"), value);
    }

    #[test]
    fn credentials_use_pi_provider_shape() {
        let provider = Provider::with_id(
            "demo".into(),
            "Demo".into(),
            serde_json::json!({ "baseUrl": "https://example.com/v1/", "apiKey": "secret" }),
            None,
        );
        assert_eq!(
            provider.resolve_usage_credentials(&crate::app_config::AppType::Pi),
            ("https://example.com/v1".into(), "secret".into())
        );
    }
}
