use serde::{Deserialize, Serialize};
use std::time::Instant;

use crate::app_config::AppType;
use crate::error::AppError;
use crate::provider::Provider;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Operational,
    Degraded,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamCheckConfig {
    pub timeout_secs: u64,
    pub max_retries: u32,
    pub degraded_threshold_ms: u64,
}
impl Default for StreamCheckConfig {
    fn default() -> Self {
        Self {
            timeout_secs: 8,
            max_retries: 1,
            degraded_threshold_ms: 6000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamCheckResult {
    pub status: HealthStatus,
    pub success: bool,
    pub message: String,
    pub response_time_ms: Option<u64>,
    pub http_status: Option<u16>,
    pub model_used: String,
    pub tested_at: i64,
    pub retry_count: u32,
    pub error_category: Option<String>,
}

pub struct StreamCheckService;
impl StreamCheckService {
    pub async fn check_with_retry(
        app: &AppType,
        provider: &Provider,
        config: &StreamCheckConfig,
        base_url_override: Option<String>,
    ) -> Result<StreamCheckResult, AppError> {
        let base_url =
            base_url_override.unwrap_or_else(|| provider.resolve_usage_credentials(app).0);
        if base_url.is_empty() {
            return Err(AppError::InvalidInput("Provider baseUrl is empty".into()));
        }
        let mut retry_count = 0;
        loop {
            let start = Instant::now();
            let result = crate::http_client::get()
                .get(&base_url)
                .timeout(std::time::Duration::from_secs(config.timeout_secs))
                .send()
                .await;
            let elapsed = start.elapsed().as_millis() as u64;
            match result {
                Ok(response) => {
                    return Ok(StreamCheckResult {
                        status: if elapsed > config.degraded_threshold_ms {
                            HealthStatus::Degraded
                        } else {
                            HealthStatus::Operational
                        },
                        success: true,
                        message: format!("Reachable (HTTP {})", response.status().as_u16()),
                        response_time_ms: Some(elapsed),
                        http_status: Some(response.status().as_u16()),
                        model_used: String::new(),
                        tested_at: chrono::Utc::now().timestamp(),
                        retry_count,
                        error_category: None,
                    })
                }
                Err(error) if retry_count < config.max_retries && error.is_timeout() => {
                    retry_count += 1;
                }
                Err(error) => {
                    return Ok(StreamCheckResult {
                        status: HealthStatus::Failed,
                        success: false,
                        message: error.to_string(),
                        response_time_ms: Some(elapsed),
                        http_status: error.status().map(|s| s.as_u16()),
                        model_used: String::new(),
                        tested_at: chrono::Utc::now().timestamp(),
                        retry_count,
                        error_category: Some(
                            if error.is_timeout() {
                                "timeout"
                            } else {
                                "network"
                            }
                            .into(),
                        ),
                    })
                }
            }
        }
    }
}
