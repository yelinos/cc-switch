use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::session_manager::{SessionMessage, SessionMeta};

use super::utils::{extract_text, parse_timestamp_to_ms, truncate_summary, TITLE_MAX_CHARS};

#[derive(Debug, Clone, Copy)]
enum PiClient {
    Pi,
    Omp,
}

impl PiClient {
    fn provider_id(self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Omp => "omp",
        }
    }

    fn sessions_root(self) -> PathBuf {
        match self {
            Self::Pi => crate::pi_config::get_pi_sessions_dir(),
            Self::Omp => crate::omp_config::get_sessions_dir(),
        }
    }

    fn resume_command(self, session_id: &str) -> String {
        match self {
            Self::Pi => format!("pi --session {session_id}"),
            Self::Omp => format!("omp --resume {session_id}"),
        }
    }
}

pub fn pi_session_root() -> PathBuf {
    PiClient::Pi.sessions_root()
}

pub fn omp_session_root() -> PathBuf {
    PiClient::Omp.sessions_root()
}

pub fn scan_pi_sessions() -> Vec<SessionMeta> {
    scan_sessions(PiClient::Pi)
}

pub fn scan_omp_sessions() -> Vec<SessionMeta> {
    scan_sessions(PiClient::Omp)
}

fn scan_sessions(client: PiClient) -> Vec<SessionMeta> {
    let mut files = Vec::new();
    collect_jsonl_files(&client.sessions_root(), 0, 8, &mut files);
    files
        .into_iter()
        .filter_map(|path| parse_session_meta(client, &path))
        .collect()
}

fn collect_jsonl_files(dir: &Path, depth: usize, max_depth: usize, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() && depth < max_depth {
            collect_jsonl_files(&path, depth + 1, max_depth, files);
        } else if file_type.is_file()
            && path.extension().and_then(|extension| extension.to_str()) == Some("jsonl")
        {
            files.push(path);
        }
    }
}

fn parse_session_meta(client: PiClient, path: &Path) -> Option<SessionMeta> {
    let file = File::open(path).ok()?;
    let mut session_id = None;
    let mut project_dir = None;
    let mut created_at = None;
    let mut last_active_at = None;
    let mut title = None;
    let mut summary = None;

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let entry_timestamp = value.get("timestamp").and_then(parse_timestamp_to_ms);
        if created_at.is_none() {
            created_at = entry_timestamp;
        }
        if entry_timestamp.is_some() {
            last_active_at = entry_timestamp;
        }

        if value.get("type").and_then(Value::as_str) == Some("session") {
            session_id = value.get("id").and_then(Value::as_str).map(str::to_string);
            project_dir = value.get("cwd").and_then(Value::as_str).map(str::to_string);
            continue;
        }

        let Some(message) = value.get("message") else {
            continue;
        };
        let role = message.get("role").and_then(Value::as_str);
        if role == Some("user") && title.is_none() {
            let content = message.get("content").map(extract_text).unwrap_or_default();
            if !content.trim().is_empty() {
                title = Some(truncate_summary(&content, TITLE_MAX_CHARS));
                summary = Some(truncate_summary(&content, 160));
            }
        }
        let message_timestamp = message.get("timestamp").and_then(parse_timestamp_to_ms);
        if message_timestamp.is_some() {
            last_active_at = message_timestamp;
        }
    }

    let session_id = session_id.or_else(|| {
        path.file_stem()
            .and_then(|stem| stem.to_str())
            .and_then(|stem| stem.rsplit_once('_').map(|(_, id)| id).or(Some(stem)))
            .map(str::to_string)
    })?;

    Some(SessionMeta {
        provider_id: client.provider_id().to_string(),
        session_id: session_id.clone(),
        title,
        summary,
        project_dir,
        created_at,
        last_active_at,
        source_path: Some(path.to_string_lossy().to_string()),
        resume_command: Some(client.resume_command(&session_id)),
    })
}

pub fn load_messages(path: &Path) -> Result<Vec<SessionMessage>, String> {
    let file = File::open(path).map_err(|error| {
        format!(
            "Failed to open Pi-family session {}: {error}",
            path.display()
        )
    })?;
    let mut messages = Vec::new();

    for line in BufReader::new(file).lines().map_while(Result::ok) {
        let Ok(value) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if value.get("type").and_then(Value::as_str) != Some("message") {
            continue;
        }
        let Some(message) = value.get("message") else {
            continue;
        };
        let role = match message.get("role").and_then(Value::as_str) {
            Some("user") => "user",
            Some("assistant") => "assistant",
            Some("toolResult") => "tool",
            Some("system") => "system",
            _ => continue,
        };
        let content = message.get("content").map(extract_text).unwrap_or_default();
        if content.trim().is_empty() {
            continue;
        }
        let ts = message
            .get("timestamp")
            .and_then(parse_timestamp_to_ms)
            .or_else(|| value.get("timestamp").and_then(parse_timestamp_to_ms));
        messages.push(SessionMessage {
            role: role.to_string(),
            content,
            ts,
        });
    }

    Ok(messages)
}

pub fn delete_session(root: &Path, path: &Path, session_id: &str) -> Result<bool, String> {
    if !path.starts_with(root) {
        return Err(format!(
            "Pi-family session source is outside its root: {}",
            path.display()
        ));
    }
    if path.extension().and_then(|extension| extension.to_str()) != Some("jsonl") {
        return Err(format!(
            "Unexpected Pi-family session source: {}",
            path.display()
        ));
    }
    let parsed = parse_session_meta(PiClient::Pi, path)
        .ok_or_else(|| format!("Failed to read Pi-family session: {}", path.display()))?;
    if parsed.session_id != session_id {
        return Err(format!(
            "Pi-family session ID mismatch: expected {session_id}, found {}",
            parsed.session_id
        ));
    }
    std::fs::remove_file(path)
        .map_err(|error| format!("Failed to delete session {}: {error}", path.display()))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample_session(session_id: &str) -> String {
        format!(
            concat!(
                "{{\"type\":\"session\",\"version\":3,\"id\":\"{}\",",
                "\"timestamp\":\"2026-07-25T10:00:00Z\",\"cwd\":\"/work/demo\"}}\n",
                "{{\"type\":\"message\",\"id\":\"u1\",\"timestamp\":\"2026-07-25T10:00:01Z\",",
                "\"message\":{{\"role\":\"user\",\"content\":[{{\"type\":\"text\",\"text\":\"Build the feature\"}}]}}}}\n",
                "{{\"type\":\"message\",\"id\":\"a1\",\"timestamp\":\"2026-07-25T10:00:02Z\",",
                "\"message\":{{\"role\":\"assistant\",\"content\":[{{\"type\":\"text\",\"text\":\"Done\"}}],",
                "\"timestamp\":1784973602000}}}}\n"
            ),
            session_id
        )
    }

    #[test]
    fn scans_and_loads_pi_family_jsonl() {
        let temp = tempdir().expect("tempdir");
        let path = temp.path().join("session.jsonl");
        std::fs::write(&path, sample_session("session-1")).expect("write session");

        let meta = parse_session_meta(PiClient::Omp, &path).expect("metadata");
        assert_eq!(meta.provider_id, "omp");
        assert_eq!(meta.session_id, "session-1");
        assert_eq!(meta.title.as_deref(), Some("Build the feature"));
        assert_eq!(meta.project_dir.as_deref(), Some("/work/demo"));
        assert_eq!(
            meta.resume_command.as_deref(),
            Some("omp --resume session-1")
        );

        let messages = load_messages(&path).expect("messages");
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, "user");
        assert_eq!(messages[1].content, "Done");
    }
}
