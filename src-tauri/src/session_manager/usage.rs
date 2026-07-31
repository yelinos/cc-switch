use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use chrono::{Local, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageQuery {
    pub app_type: String,
    pub start_date: Option<i64>,
    pub end_date: Option<i64>,
    pub provider_id: Option<String>,
    pub model: Option<String>,
    pub successful: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageSummary {
    pub total_requests: u64,
    pub successful_requests: u64,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub total_cost_usd: Option<f64>,
    pub priced_requests: u64,
    pub cache_hit_rate: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageTrendPoint {
    pub bucket_start: i64,
    pub request_count: u64,
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub total_cost_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageProviderStats {
    pub provider_id: String,
    pub request_count: u64,
    pub total_tokens: u64,
    pub total_cost_usd: Option<f64>,
    pub priced_requests: u64,
    pub success_rate: f64,
    pub average_duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageModelStats {
    pub model: String,
    pub request_count: u64,
    pub total_tokens: u64,
    pub total_cost_usd: Option<f64>,
    pub priced_requests: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageRequestLog {
    pub request_id: String,
    pub provider_id: String,
    pub model: String,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub total_tokens: u64,
    pub total_cost_usd: Option<f64>,
    pub duration_ms: Option<u64>,
    pub first_token_ms: Option<u64>,
    pub successful: bool,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalUsageDashboard {
    pub app_type: String,
    pub summary: LocalUsageSummary,
    pub trends: Vec<LocalUsageTrendPoint>,
    pub provider_stats: Vec<LocalUsageProviderStats>,
    pub model_stats: Vec<LocalUsageModelStats>,
    pub request_logs: Vec<LocalUsageRequestLog>,
    pub total_logs: u64,
    pub provider_options: Vec<String>,
    pub model_options: Vec<String>,
    pub files_scanned: u64,
    pub skipped_lines: u64,
}

#[derive(Debug, Clone)]
struct UsageRecord {
    request_id: String,
    provider_id: String,
    model: String,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    total_tokens: u64,
    total_cost_usd: Option<f64>,
    duration_ms: Option<u64>,
    first_token_ms: Option<u64>,
    successful: bool,
    created_at: i64,
}

#[derive(Debug, Default, Clone)]
struct Aggregate {
    request_count: u64,
    successful_requests: u64,
    total_tokens: u64,
    input_tokens: u64,
    output_tokens: u64,
    cache_read_tokens: u64,
    cache_write_tokens: u64,
    total_cost_usd: f64,
    priced_requests: u64,
    duration_ms: u64,
    duration_count: u64,
}

impl Aggregate {
    fn add(&mut self, record: &UsageRecord) {
        self.request_count = self.request_count.saturating_add(1);
        self.successful_requests = self
            .successful_requests
            .saturating_add(u64::from(record.successful));
        self.total_tokens = self.total_tokens.saturating_add(record.total_tokens);
        self.input_tokens = self.input_tokens.saturating_add(record.input_tokens);
        self.output_tokens = self.output_tokens.saturating_add(record.output_tokens);
        self.cache_read_tokens = self
            .cache_read_tokens
            .saturating_add(record.cache_read_tokens);
        self.cache_write_tokens = self
            .cache_write_tokens
            .saturating_add(record.cache_write_tokens);
        if let Some(cost) = record.total_cost_usd {
            self.total_cost_usd += cost;
            self.priced_requests = self.priced_requests.saturating_add(1);
        }
        if let Some(duration) = record.duration_ms {
            self.duration_ms = self.duration_ms.saturating_add(duration);
            self.duration_count = self.duration_count.saturating_add(1);
        }
    }

    fn total_cost(&self) -> Option<f64> {
        (self.priced_requests > 0).then_some(self.total_cost_usd)
    }

    fn success_rate(&self) -> f64 {
        if self.request_count == 0 {
            0.0
        } else {
            self.successful_requests as f64 / self.request_count as f64 * 100.0
        }
    }

    fn average_duration_ms(&self) -> Option<u64> {
        (self.duration_count > 0).then(|| self.duration_ms / self.duration_count)
    }

    fn summary(&self) -> LocalUsageSummary {
        let prompt_tokens = self
            .input_tokens
            .saturating_add(self.cache_read_tokens)
            .saturating_add(self.cache_write_tokens);
        LocalUsageSummary {
            total_requests: self.request_count,
            successful_requests: self.successful_requests,
            total_tokens: self.total_tokens,
            input_tokens: self.input_tokens,
            output_tokens: self.output_tokens,
            cache_read_tokens: self.cache_read_tokens,
            cache_write_tokens: self.cache_write_tokens,
            total_cost_usd: self.total_cost(),
            priced_requests: self.priced_requests,
            cache_hit_rate: if prompt_tokens == 0 {
                0.0
            } else {
                self.cache_read_tokens as f64 / prompt_tokens as f64
            },
        }
    }
}

pub fn get_dashboard(query: &LocalUsageQuery) -> Result<LocalUsageDashboard, String> {
    let root = match query.app_type.as_str() {
        "pi" => crate::pi_config::get_pi_sessions_dir(),
        "omp" => crate::omp_config::get_sessions_dir(),
        app => return Err(format!("Unsupported local usage app: {app}")),
    };
    build_dashboard(query, &root)
}

fn build_dashboard(query: &LocalUsageQuery, root: &Path) -> Result<LocalUsageDashboard, String> {
    if matches!((query.start_date, query.end_date), (Some(start), Some(end)) if start > end) {
        return Err("Usage start date cannot be later than end date".to_string());
    }

    let files = collect_jsonl_files(root, 8);
    let mut skipped_lines = 0u64;
    let mut records = Vec::new();
    for path in &files {
        read_usage_file(path, &query.app_type, &mut records, &mut skipped_lines);
    }

    let mut provider_options = BTreeSet::new();
    let mut model_options = BTreeSet::new();
    let mut filtered = Vec::new();

    for record in records {
        if query
            .start_date
            .is_some_and(|start| record.created_at < start)
            || query.end_date.is_some_and(|end| record.created_at > end)
        {
            continue;
        }

        provider_options.insert(record.provider_id.clone());
        if query
            .provider_id
            .as_deref()
            .is_none_or(|provider| provider == record.provider_id)
        {
            model_options.insert(record.model.clone());
        }

        if query
            .provider_id
            .as_deref()
            .is_some_and(|provider| provider != record.provider_id)
            || query
                .model
                .as_deref()
                .is_some_and(|model| model != record.model)
            || query
                .successful
                .is_some_and(|successful| successful != record.successful)
        {
            continue;
        }
        filtered.push(record);
    }

    let hourly = query
        .start_date
        .zip(query.end_date)
        .is_some_and(|(start, end)| end.saturating_sub(start) <= 48 * 60 * 60);
    let mut total = Aggregate::default();
    let mut by_bucket: BTreeMap<i64, Aggregate> = BTreeMap::new();
    let mut by_provider: BTreeMap<String, Aggregate> = BTreeMap::new();
    let mut by_model: BTreeMap<String, Aggregate> = BTreeMap::new();

    for record in &filtered {
        total.add(record);
        by_bucket
            .entry(bucket_start(record.created_at, hourly))
            .or_default()
            .add(record);
        by_provider
            .entry(record.provider_id.clone())
            .or_default()
            .add(record);
        by_model
            .entry(record.model.clone())
            .or_default()
            .add(record);
    }

    let trends = by_bucket
        .into_iter()
        .map(|(bucket_start, aggregate)| LocalUsageTrendPoint {
            bucket_start,
            request_count: aggregate.request_count,
            total_tokens: aggregate.total_tokens,
            input_tokens: aggregate.input_tokens,
            output_tokens: aggregate.output_tokens,
            cache_read_tokens: aggregate.cache_read_tokens,
            cache_write_tokens: aggregate.cache_write_tokens,
            total_cost_usd: aggregate.total_cost(),
        })
        .collect();

    let mut provider_stats: Vec<_> = by_provider
        .into_iter()
        .map(|(provider_id, aggregate)| LocalUsageProviderStats {
            provider_id,
            request_count: aggregate.request_count,
            total_tokens: aggregate.total_tokens,
            total_cost_usd: aggregate.total_cost(),
            priced_requests: aggregate.priced_requests,
            success_rate: aggregate.success_rate(),
            average_duration_ms: aggregate.average_duration_ms(),
        })
        .collect();
    provider_stats.sort_by(|a, b| {
        b.total_tokens
            .cmp(&a.total_tokens)
            .then_with(|| a.provider_id.cmp(&b.provider_id))
    });

    let mut model_stats: Vec<_> = by_model
        .into_iter()
        .map(|(model, aggregate)| LocalUsageModelStats {
            model,
            request_count: aggregate.request_count,
            total_tokens: aggregate.total_tokens,
            total_cost_usd: aggregate.total_cost(),
            priced_requests: aggregate.priced_requests,
        })
        .collect();
    model_stats.sort_by(|a, b| {
        b.total_tokens
            .cmp(&a.total_tokens)
            .then_with(|| a.model.cmp(&b.model))
    });

    filtered.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| b.request_id.cmp(&a.request_id))
    });
    let total_logs = filtered.len() as u64;
    let page = query.page.unwrap_or(0) as usize;
    let page_size = query.page_size.unwrap_or(20).clamp(1, 100) as usize;
    let start = page.saturating_mul(page_size).min(filtered.len());
    let end = start.saturating_add(page_size).min(filtered.len());
    let request_logs = filtered[start..end]
        .iter()
        .map(|record| LocalUsageRequestLog {
            request_id: record.request_id.clone(),
            provider_id: record.provider_id.clone(),
            model: record.model.clone(),
            input_tokens: record.input_tokens,
            output_tokens: record.output_tokens,
            cache_read_tokens: record.cache_read_tokens,
            cache_write_tokens: record.cache_write_tokens,
            total_tokens: record.total_tokens,
            total_cost_usd: record.total_cost_usd,
            duration_ms: record.duration_ms,
            first_token_ms: record.first_token_ms,
            successful: record.successful,
            created_at: record.created_at,
        })
        .collect();

    Ok(LocalUsageDashboard {
        app_type: query.app_type.clone(),
        summary: total.summary(),
        trends,
        provider_stats,
        model_stats,
        request_logs,
        total_logs,
        provider_options: provider_options.into_iter().collect(),
        model_options: model_options.into_iter().collect(),
        files_scanned: files.len() as u64,
        skipped_lines,
    })
}

fn collect_jsonl_files(root: &Path, max_depth: usize) -> Vec<PathBuf> {
    fn visit(dir: &Path, depth: usize, max_depth: usize, files: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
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
    visit(root, 0, max_depth, &mut files);
    files.sort();
    files
}

fn read_usage_file(
    path: &Path,
    app_type: &str,
    records: &mut Vec<UsageRecord>,
    skipped_lines: &mut u64,
) {
    let Ok(file) = File::open(path) else {
        *skipped_lines = skipped_lines.saturating_add(1);
        return;
    };
    let fallback_session_id = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("session")
        .to_string();
    let mut session_id = fallback_session_id;

    for (line_index, line) in BufReader::new(file).lines().enumerate() {
        let Ok(line) = line else {
            *skipped_lines = skipped_lines.saturating_add(1);
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            *skipped_lines = skipped_lines.saturating_add(1);
            continue;
        };
        if value.get("type").and_then(Value::as_str) == Some("session") {
            if let Some(id) = value
                .get("id")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|id| !id.is_empty())
            {
                session_id = id.to_string();
            }
            continue;
        }
        let Some(record) =
            parse_usage_record(&value, app_type, &session_id, line_index.saturating_add(1))
        else {
            continue;
        };
        records.push(record);
    }
}

fn parse_usage_record(
    entry: &Value,
    app_type: &str,
    session_id: &str,
    line_number: usize,
) -> Option<UsageRecord> {
    if entry.get("type").and_then(Value::as_str) != Some("message") {
        return None;
    }
    let message = entry.get("message")?;
    if message.get("role").and_then(Value::as_str) != Some("assistant") {
        return None;
    }
    let usage = message.get("usage")?.as_object()?;

    let input_tokens = usage_number(usage.get("input"));
    let output_tokens = usage_number(usage.get("output"));
    let cache_read_tokens = usage_number(usage.get("cacheRead"));
    let cache_write_tokens = usage_number(usage.get("cacheWrite"));
    let component_total = input_tokens
        .saturating_add(output_tokens)
        .saturating_add(cache_read_tokens)
        .saturating_add(cache_write_tokens);
    let reported_total = usage_number(usage.get("totalTokens"));
    let total_tokens = component_total.max(reported_total);

    let provider_id = non_empty_string(message.get("provider")).unwrap_or("unknown");
    let model = non_empty_string(message.get("model")).unwrap_or("unknown");
    let entry_id = non_empty_string(entry.get("id"))
        .map(str::to_string)
        .unwrap_or_else(|| format!("line-{line_number}"));
    let created_at = message
        .get("timestamp")
        .and_then(parse_timestamp_seconds)
        .or_else(|| entry.get("timestamp").and_then(parse_timestamp_seconds))?;
    let stop_reason = non_empty_string(message.get("stopReason"));
    let has_error = non_empty_string(message.get("errorMessage")).is_some()
        || matches!(stop_reason, Some("error" | "aborted"));

    Some(UsageRecord {
        request_id: format!("{app_type}:{session_id}:{entry_id}"),
        provider_id: provider_id.to_string(),
        model: model.to_string(),
        input_tokens,
        output_tokens,
        cache_read_tokens,
        cache_write_tokens,
        total_tokens,
        total_cost_usd: usage_cost_total(usage.get("cost")),
        duration_ms: non_negative_u64(message.get("duration")),
        first_token_ms: non_negative_u64(message.get("ttft")),
        successful: !has_error,
        created_at,
    })
}

fn usage_number(value: Option<&Value>) -> u64 {
    non_negative_u64(value).unwrap_or(0)
}

fn non_negative_u64(value: Option<&Value>) -> Option<u64> {
    let value = value?;
    value
        .as_u64()
        .or_else(|| {
            value
                .as_i64()
                .filter(|number| *number >= 0)
                .map(|n| n as u64)
        })
        .or_else(|| {
            value
                .as_f64()
                .filter(|number| number.is_finite() && *number >= 0.0)
                .map(|number| number as u64)
        })
}

fn non_empty_string(value: Option<&Value>) -> Option<&str> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn usage_cost_total(value: Option<&Value>) -> Option<f64> {
    let cost = value?.as_object()?;
    if let Some(total) = non_negative_f64(cost.get("total")) {
        return Some(total);
    }

    let mut found = false;
    let mut total = 0.0;
    for key in ["input", "output", "cacheRead", "cacheWrite"] {
        if let Some(component) = non_negative_f64(cost.get(key)) {
            found = true;
            total += component;
        }
    }
    found.then_some(total)
}

fn non_negative_f64(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .filter(|value| value.is_finite() && *value >= 0.0)
}

fn parse_timestamp_seconds(value: &Value) -> Option<i64> {
    if let Some(number) = value.as_i64() {
        return Some(normalize_unix_timestamp(number));
    }
    if let Some(number) = value.as_u64() {
        return i64::try_from(number).ok().map(normalize_unix_timestamp);
    }
    let text = value.as_str()?.trim();
    text.parse::<i64>()
        .ok()
        .map(normalize_unix_timestamp)
        .or_else(|| {
            chrono::DateTime::parse_from_rfc3339(text)
                .ok()
                .map(|timestamp| timestamp.timestamp())
        })
}

fn normalize_unix_timestamp(value: i64) -> i64 {
    if value.unsigned_abs() >= 100_000_000_000 {
        value / 1000
    } else {
        value
    }
}

fn bucket_start(timestamp: i64, hourly: bool) -> i64 {
    if hourly {
        return timestamp - timestamp.rem_euclid(60 * 60);
    }
    let Some(local) = Local.timestamp_opt(timestamp, 0).single() else {
        return timestamp - timestamp.rem_euclid(24 * 60 * 60);
    };
    local
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|start| start.and_local_timezone(Local).earliest())
        .map(|start| start.timestamp())
        .unwrap_or_else(|| timestamp - timestamp.rem_euclid(24 * 60 * 60))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[derive(Clone, Copy)]
    struct EntryTokens {
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write: u64,
    }

    fn entry(
        id: &str,
        timestamp: &str,
        provider: &str,
        model: &str,
        tokens: EntryTokens,
        cost: Option<f64>,
    ) -> String {
        let cost = cost
            .map(|total| format!(r#","cost":{{"total":{total}}}"#))
            .unwrap_or_default();
        format!(
            concat!(
                r#"{{"type":"message","id":"{id}","timestamp":"{timestamp}","message":{{"#,
                r#""role":"assistant","provider":"{provider}","model":"{model}","#,
                r#""timestamp":1784973600000,"usage":{{"input":{input},"output":{output},"#,
                r#""cacheRead":{cache_read},"cacheWrite":{cache_write},"#,
                r#""totalTokens":{total}{cost}}},"stopReason":"stop"}}}}"#
            ),
            id = id,
            timestamp = timestamp,
            provider = provider,
            model = model,
            input = tokens.input,
            output = tokens.output,
            cache_read = tokens.cache_read,
            cache_write = tokens.cache_write,
            total = tokens.input + tokens.output + tokens.cache_read + tokens.cache_write,
            cost = cost,
        )
    }

    #[test]
    fn aggregates_native_pi_usage_and_preserves_provider_breakdown() {
        let root = tempdir().expect("tempdir");
        let session = root.path().join("session.jsonl");
        let content = [
            r#"{"type":"session","version":3,"id":"session-1","timestamp":"2026-07-25T10:00:00Z","cwd":"/work"}"#.to_string(),
            entry(
                "a1",
                "2026-07-25T10:00:01Z",
                "provider-a",
                "model-a",
                EntryTokens {
                    input: 100,
                    output: 20,
                    cache_read: 40,
                    cache_write: 10,
                },
                Some(0.25),
            ),
            entry(
                "a2",
                "2026-07-25T11:00:01Z",
                "provider-b",
                "model-b",
                EntryTokens {
                    input: 50,
                    output: 10,
                    cache_read: 0,
                    cache_write: 0,
                },
                None,
            ),
        ]
        .join("\n");
        std::fs::write(session, content).expect("write session");

        let dashboard = build_dashboard(
            &LocalUsageQuery {
                app_type: "pi".to_string(),
                start_date: None,
                end_date: None,
                provider_id: None,
                model: None,
                successful: None,
                page: Some(0),
                page_size: Some(20),
            },
            root.path(),
        )
        .expect("dashboard");

        assert_eq!(dashboard.app_type, "pi");
        assert_eq!(dashboard.summary.total_requests, 2);
        assert_eq!(dashboard.summary.total_tokens, 230);
        assert_eq!(dashboard.summary.input_tokens, 150);
        assert_eq!(dashboard.summary.output_tokens, 30);
        assert_eq!(dashboard.summary.cache_read_tokens, 40);
        assert_eq!(dashboard.summary.cache_write_tokens, 10);
        assert_eq!(dashboard.summary.priced_requests, 1);
        assert_eq!(dashboard.provider_stats.len(), 2);
        assert_eq!(
            dashboard.provider_options,
            vec!["provider-a".to_string(), "provider-b".to_string()]
        );
        assert_eq!(dashboard.request_logs.len(), 2);
        assert!(dashboard.request_logs[0].request_id.contains("session-1"));
    }

    #[test]
    fn filters_provider_model_status_and_time_before_aggregation() {
        let root = tempdir().expect("tempdir");
        let session = root.path().join("session.jsonl");
        let failed = entry(
            "failed",
            "2026-07-25T10:00:01Z",
            "provider-a",
            "model-a",
            EntryTokens {
                input: 10,
                output: 5,
                cache_read: 0,
                cache_write: 0,
            },
            Some(0.1),
        )
        .replace(r#""stopReason":"stop""#, r#""stopReason":"error""#);
        std::fs::write(
            session,
            [
                r#"{"type":"session","version":3,"id":"session-2","timestamp":"2026-07-25T10:00:00Z","cwd":"/work"}"#,
                &failed,
            ]
            .join("\n"),
        )
        .expect("write session");

        let dashboard = build_dashboard(
            &LocalUsageQuery {
                app_type: "omp".to_string(),
                start_date: Some(1_784_973_500),
                end_date: Some(1_784_973_700),
                provider_id: Some("provider-a".to_string()),
                model: Some("model-a".to_string()),
                successful: Some(false),
                page: None,
                page_size: None,
            },
            root.path(),
        )
        .expect("dashboard");

        assert_eq!(dashboard.summary.total_requests, 1);
        assert_eq!(dashboard.summary.successful_requests, 0);
        assert_eq!(dashboard.total_logs, 1);
        assert_eq!(dashboard.model_options, vec!["model-a".to_string()]);
    }
}
