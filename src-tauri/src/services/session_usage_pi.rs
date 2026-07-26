//! Pi / Oh My Pi session usage synchronization.
//!
//! Both clients persist assistant messages as JSONL below their active agent
//! directory. Their normalized usage shape is the same:
//! `{ input, output, cacheRead, cacheWrite, totalTokens, cost }`.

use crate::database::{lock_conn, Database};
use crate::error::AppError;
use crate::proxy::usage::calculator::CostCalculator;
use crate::proxy::usage::parser::TokenUsage;
use crate::services::session_usage::{
    get_sync_state, metadata_modified_nanos, update_sync_state, SessionSyncResult,
};
use crate::services::usage_stats::{find_model_pricing, should_skip_session_insert, DedupKey};
use rust_decimal::Decimal;
use serde_json::Value;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy)]
enum PiClient {
    Pi,
    Omp,
}

impl PiClient {
    fn app_type(self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Omp => "omp",
        }
    }

    fn display_name(self) -> &'static str {
        match self {
            Self::Pi => "Pi",
            Self::Omp => "Oh My Pi",
        }
    }

    fn provider_id(self) -> &'static str {
        match self {
            Self::Pi => "_pi_session",
            Self::Omp => "_omp_session",
        }
    }

    fn data_source(self) -> &'static str {
        match self {
            Self::Pi => "pi_session",
            Self::Omp => "omp_session",
        }
    }
}

#[derive(Debug, Default, Clone)]
struct UsageCost {
    input: f64,
    output: f64,
    cache_read: f64,
    cache_write: f64,
    total: f64,
}

impl UsageCost {
    fn has_value(&self) -> bool {
        self.input > 0.0
            || self.output > 0.0
            || self.cache_read > 0.0
            || self.cache_write > 0.0
            || self.total > 0.0
    }

    fn normalized_total(&self) -> f64 {
        if self.total > 0.0 {
            self.total
        } else {
            self.input + self.output + self.cache_read + self.cache_write
        }
    }
}

#[derive(Debug)]
struct ParsedPiUsage {
    entry_id: String,
    model: String,
    input_tokens: u32,
    output_tokens: u32,
    cache_read_tokens: u32,
    cache_write_tokens: u32,
    timestamp: i64,
    duration_ms: Option<i64>,
    first_token_ms: Option<i64>,
    stop_reason: Option<String>,
    error_message: Option<String>,
    cost: UsageCost,
}

pub fn sync_pi_usage(db: &Database) -> Result<SessionSyncResult, AppError> {
    sync_client(db, PiClient::Pi, &crate::pi_config::get_pi_sessions_dir())
}

pub fn sync_omp_usage(db: &Database) -> Result<SessionSyncResult, AppError> {
    sync_client(db, PiClient::Omp, &crate::omp_config::get_sessions_dir())
}

fn sync_client(
    db: &Database,
    client: PiClient,
    sessions_dir: &Path,
) -> Result<SessionSyncResult, AppError> {
    let files = collect_jsonl_recursive(sessions_dir, 8);
    let mut result = SessionSyncResult {
        imported: 0,
        skipped: 0,
        files_scanned: files.len() as u32,
        errors: Vec::new(),
    };

    for file_path in files {
        match sync_single_file(db, client, &file_path) {
            Ok((imported, skipped)) => {
                result.imported += imported;
                result.skipped += skipped;
            }
            Err(error) => {
                let message = format!("{}: {error}", file_path.display());
                log::warn!(
                    "[{}-SESSION-SYNC] Failed to import session: {message}",
                    client.display_name()
                );
                result.errors.push(message);
            }
        }
    }

    if result.imported > 0 {
        log::info!(
            "[{}-SESSION-SYNC] imported {}, skipped {}, scanned {} files",
            client.display_name(),
            result.imported,
            result.skipped,
            result.files_scanned
        );
    }

    Ok(result)
}

fn collect_jsonl_recursive(root: &Path, max_depth: usize) -> Vec<PathBuf> {
    fn visit(dir: &Path, depth: usize, max_depth: usize, files: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if file_type.is_dir() && depth < max_depth {
                visit(&path, depth + 1, max_depth, files);
            } else if file_type.is_file()
                && path.extension().and_then(|extension| extension.to_str()) == Some("jsonl")
            {
                files.push(path);
            }
        }
    }

    let mut files = Vec::new();
    if root.is_dir() {
        visit(root, 0, max_depth, &mut files);
    }
    files
}

fn sync_single_file(
    db: &Database,
    client: PiClient,
    file_path: &Path,
) -> Result<(u32, u32), AppError> {
    let metadata = fs::metadata(file_path)
        .map_err(|error| AppError::Config(format!("Failed to read session metadata: {error}")))?;
    let modified = metadata_modified_nanos(&metadata);
    let sync_key = format!("{}:{}", client.app_type(), file_path.to_string_lossy());
    let (last_modified, last_offset) = get_sync_state(db, &sync_key)?;
    if modified <= last_modified {
        return Ok((0, 0));
    }

    let file = fs::File::open(file_path)
        .map_err(|error| AppError::Config(format!("Failed to open session: {error}")))?;
    let mut line_offset = 0i64;
    let mut session_id: Option<String> = None;
    let mut imported = 0u32;
    let mut skipped = 0u32;

    for line in BufReader::new(file).lines() {
        line_offset += 1;
        let Ok(line) = line else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };

        if value.get("type").and_then(Value::as_str) == Some("session") {
            session_id = value.get("id").and_then(Value::as_str).map(str::to_string);
        }
        if line_offset <= last_offset {
            continue;
        }

        let Some(message) = parse_assistant_usage(&value) else {
            continue;
        };
        let request_id = format!(
            "{}{}:{}:{}",
            crate::proxy::usage::parser::SESSION_REQUEST_ID_PREFIX,
            client.app_type(),
            message.entry_id,
            message.timestamp
        );
        match insert_usage(db, client, &request_id, session_id.as_deref(), &message) {
            Ok(true) => imported += 1,
            Ok(false) => skipped += 1,
            Err(error) => {
                log::warn!(
                    "[{}-SESSION-SYNC] Failed to insert {}: {error}",
                    client.display_name(),
                    message.entry_id
                );
                skipped += 1;
            }
        }
    }

    update_sync_state(db, &sync_key, modified, line_offset)?;
    Ok((imported, skipped))
}

fn parse_assistant_usage(entry: &Value) -> Option<ParsedPiUsage> {
    if entry.get("type").and_then(Value::as_str) != Some("message") {
        return None;
    }
    let message = entry.get("message")?;
    if message.get("role").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    let usage = message.get("usage")?;
    let input_tokens = usage_u32(usage, "input");
    let output_tokens = usage_u32(usage, "output");
    let cache_read_tokens = usage_u32(usage, "cacheRead");
    let cache_write_tokens = usage_u32(usage, "cacheWrite");
    if input_tokens == 0 && output_tokens == 0 && cache_read_tokens == 0 && cache_write_tokens == 0
    {
        return None;
    }

    let entry_id = entry.get("id").and_then(Value::as_str)?.trim();
    let model = message.get("model").and_then(Value::as_str)?.trim();
    if entry_id.is_empty() || model.is_empty() {
        return None;
    }

    let timestamp = message
        .get("timestamp")
        .and_then(Value::as_i64)
        .map(|milliseconds| milliseconds / 1000)
        .or_else(|| {
            entry
                .get("timestamp")
                .and_then(Value::as_str)
                .and_then(|timestamp| chrono::DateTime::parse_from_rfc3339(timestamp).ok())
                .map(|timestamp| timestamp.timestamp())
        })
        .unwrap_or_else(now_unix_seconds);

    let raw_cost = usage.get("cost");
    let cost = UsageCost {
        input: cost_number(raw_cost, "input"),
        output: cost_number(raw_cost, "output"),
        cache_read: cost_number(raw_cost, "cacheRead"),
        cache_write: cost_number(raw_cost, "cacheWrite"),
        total: cost_number(raw_cost, "total"),
    };

    Some(ParsedPiUsage {
        entry_id: entry_id.to_string(),
        model: model.to_string(),
        input_tokens,
        output_tokens,
        cache_read_tokens,
        cache_write_tokens,
        timestamp,
        duration_ms: message.get("duration").and_then(Value::as_i64),
        first_token_ms: message.get("ttft").and_then(Value::as_i64),
        stop_reason: message
            .get("stopReason")
            .and_then(Value::as_str)
            .map(str::to_string),
        error_message: message
            .get("errorMessage")
            .and_then(Value::as_str)
            .map(str::to_string),
        cost,
    })
}

fn usage_u32(usage: &Value, key: &str) -> u32 {
    usage
        .get(key)
        .and_then(Value::as_u64)
        .unwrap_or(0)
        .min(u32::MAX as u64) as u32
}

fn cost_number(cost: Option<&Value>, key: &str) -> f64 {
    cost.and_then(|value| value.get(key))
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value >= 0.0)
        .unwrap_or(0.0)
}

fn now_unix_seconds() -> i64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

fn insert_usage(
    db: &Database,
    client: PiClient,
    request_id: &str,
    session_id: Option<&str>,
    message: &ParsedPiUsage,
) -> Result<bool, AppError> {
    let conn = lock_conn!(db.conn);
    let dedup_key = DedupKey {
        app_type: client.app_type(),
        model: &message.model,
        input_tokens: message.input_tokens,
        output_tokens: message.output_tokens,
        cache_read_tokens: message.cache_read_tokens,
        cache_creation_tokens: message.cache_write_tokens,
        created_at: message.timestamp,
    };
    if should_skip_session_insert(&conn, request_id, &dedup_key)? {
        return Ok(false);
    }

    let costs = if message.cost.has_value() {
        (
            message.cost.input.to_string(),
            message.cost.output.to_string(),
            message.cost.cache_read.to_string(),
            message.cost.cache_write.to_string(),
            message.cost.normalized_total().to_string(),
        )
    } else {
        let usage = TokenUsage {
            input_tokens: message.input_tokens,
            output_tokens: message.output_tokens,
            cache_read_tokens: message.cache_read_tokens,
            cache_creation_tokens: message.cache_write_tokens,
            model: Some(message.model.clone()),
            message_id: None,
        };
        match find_model_pricing(&conn, &message.model) {
            Some(pricing) => {
                let cost = CostCalculator::calculate_for_app(
                    client.app_type(),
                    &usage,
                    &pricing,
                    Decimal::ONE,
                );
                (
                    cost.input_cost.to_string(),
                    cost.output_cost.to_string(),
                    cost.cache_read_cost.to_string(),
                    cost.cache_creation_cost.to_string(),
                    cost.total_cost.to_string(),
                )
            }
            None => (
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
                "0".to_string(),
            ),
        }
    };

    let failed = message.error_message.is_some() || message.stop_reason.as_deref() == Some("error");
    let status_code = if failed { 500i64 } else { 200i64 };

    let inserted = conn
        .execute(
            "INSERT OR IGNORE INTO proxy_request_logs (
                request_id, provider_id, app_type, model, request_model,
                input_tokens, output_tokens, cache_read_tokens, cache_creation_tokens,
                input_cost_usd, output_cost_usd, cache_read_cost_usd,
                cache_creation_cost_usd, total_cost_usd,
                latency_ms, first_token_ms, duration_ms, status_code, error_message,
                session_id, provider_type, is_streaming, cost_multiplier, created_at,
                data_source
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25
            )",
            rusqlite::params![
                request_id,
                client.provider_id(),
                client.app_type(),
                message.model,
                message.model,
                message.input_tokens,
                message.output_tokens,
                message.cache_read_tokens,
                message.cache_write_tokens,
                costs.0,
                costs.1,
                costs.2,
                costs.3,
                costs.4,
                message.duration_ms.unwrap_or(0),
                message.first_token_ms,
                message.duration_ms,
                status_code,
                message.error_message,
                session_id,
                Some(client.data_source()),
                1i64,
                "1.0",
                message.timestamp,
                client.data_source(),
            ],
        )
        .map_err(|error| {
            AppError::Database(format!(
                "Failed to insert {} session usage: {error}",
                client.display_name()
            ))
        })?;

    if inserted > 0 {
        crate::usage_events::notify_log_recorded();
    }
    Ok(inserted > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pi_usage_and_source_cost() {
        let entry = serde_json::json!({
            "type": "message",
            "id": "entry-1",
            "timestamp": "2026-07-25T10:00:00Z",
            "message": {
                "role": "assistant",
                "provider": "deepseek",
                "model": "deepseek-v4",
                "api": "openai-completions",
                "timestamp": 1784973600500i64,
                "duration": 1200,
                "ttft": 250,
                "stopReason": "stop",
                "usage": {
                    "input": 100,
                    "output": 20,
                    "cacheRead": 40,
                    "cacheWrite": 10,
                    "totalTokens": 170,
                    "cost": {
                        "input": 0.001,
                        "output": 0.002,
                        "cacheRead": 0.0001,
                        "cacheWrite": 0.0002,
                        "total": 0.0033
                    }
                }
            }
        });

        let parsed = parse_assistant_usage(&entry).expect("usage");
        assert_eq!(parsed.entry_id, "entry-1");
        assert_eq!(parsed.model, "deepseek-v4");
        assert_eq!(parsed.input_tokens, 100);
        assert_eq!(parsed.output_tokens, 20);
        assert_eq!(parsed.cache_read_tokens, 40);
        assert_eq!(parsed.cache_write_tokens, 10);
        assert_eq!(parsed.duration_ms, Some(1200));
        assert_eq!(parsed.first_token_ms, Some(250));
        assert!((parsed.cost.total - 0.0033).abs() < f64::EPSILON);
    }

    #[test]
    fn inserts_pi_and_omp_into_separate_dashboard_buckets() -> Result<(), AppError> {
        let db = Database::memory()?;
        let message = ParsedPiUsage {
            entry_id: "same-entry".to_string(),
            model: "test-model".to_string(),
            input_tokens: 100,
            output_tokens: 20,
            cache_read_tokens: 5,
            cache_write_tokens: 2,
            timestamp: 1_784_973_600,
            duration_ms: Some(1200),
            first_token_ms: Some(250),
            stop_reason: Some("stop".to_string()),
            error_message: None,
            cost: UsageCost {
                total: 0.01,
                ..Default::default()
            },
        };

        assert!(insert_usage(
            &db,
            PiClient::Pi,
            "session:pi:same-entry",
            Some("session-1"),
            &message
        )?);
        assert!(insert_usage(
            &db,
            PiClient::Omp,
            "session:omp:same-entry",
            Some("session-1"),
            &message
        )?);

        let summaries = db.get_usage_summary_by_app(None, None, None, None)?;
        assert!(summaries.iter().any(|item| item.app_type == "pi"));
        assert!(summaries.iter().any(|item| item.app_type == "omp"));
        Ok(())
    }

    #[test]
    fn recursively_collects_nested_agent_transcripts() {
        let root =
            std::env::temp_dir().join(format!("cc-switch-pi-usage-{}", uuid::Uuid::new_v4()));
        let nested = root.join("project").join("session").join("subagent");
        fs::create_dir_all(&nested).unwrap();
        fs::write(root.join("main.jsonl"), "{}").unwrap();
        fs::write(nested.join("child.jsonl"), "{}").unwrap();
        fs::write(nested.join("ignored.txt"), "{}").unwrap();

        let files = collect_jsonl_recursive(&root, 8);
        assert_eq!(files.len(), 2);
        fs::remove_dir_all(root).ok();
    }
}
