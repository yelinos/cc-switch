pub mod providers;
pub mod terminal;
pub mod usage;

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use providers::pi;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMeta {
    pub provider_id: String,
    pub session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_dir: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_active_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resume_command: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMessage {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ts: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSessionRequest {
    pub provider_id: String,
    pub session_id: String,
    pub source_path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSessionOutcome {
    pub provider_id: String,
    pub session_id: String,
    pub source_path: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn scan_sessions() -> Vec<SessionMeta> {
    let (pi_sessions, omp_sessions) = std::thread::scope(|scope| {
        let pi = scope.spawn(pi::scan_pi_sessions);
        let omp = scope.spawn(pi::scan_omp_sessions);
        (
            pi.join().unwrap_or_default(),
            omp.join().unwrap_or_default(),
        )
    });
    let mut sessions = pi_sessions;
    sessions.extend(omp_sessions);
    sessions.sort_by(|a, b| {
        b.last_active_at
            .or(b.created_at)
            .unwrap_or(0)
            .cmp(&a.last_active_at.or(a.created_at).unwrap_or(0))
    });
    sessions
}

pub fn load_messages(provider_id: &str, source_path: &str) -> Result<Vec<SessionMessage>, String> {
    if !matches!(provider_id, "pi" | "omp") {
        return Err(format!("Unsupported provider: {provider_id}"));
    }
    pi::load_messages(Path::new(source_path))
}

pub fn delete_session(
    provider_id: &str,
    session_id: &str,
    source_path: &str,
) -> Result<bool, String> {
    let root = match provider_id {
        "pi" => pi::pi_session_root(),
        "omp" => pi::omp_session_root(),
        _ => return Err(format!("Unsupported provider: {provider_id}")),
    };
    delete_session_under_root(session_id, Path::new(source_path), &root)
}

fn delete_session_under_root(
    session_id: &str,
    source_path: &Path,
    root: &Path,
) -> Result<bool, String> {
    let source = canonicalize_existing(source_path, "session source")?;
    let root = canonicalize_existing(root, "session root")?;
    if !source.starts_with(&root) {
        return Err(format!(
            "Session source path is outside the Pi session root: {}",
            source_path.display()
        ));
    }
    pi::delete_session(&root, &source, session_id)
}

fn canonicalize_existing(path: &Path, label: &str) -> Result<PathBuf, String> {
    if !path.exists() {
        return Err(format!("{label} not found: {}", path.display()));
    }
    path.canonicalize()
        .map_err(|error| format!("Failed to resolve {label} {}: {error}", path.display()))
}

pub fn delete_sessions(requests: &[DeleteSessionRequest]) -> Vec<DeleteSessionOutcome> {
    requests
        .iter()
        .map(|request| {
            let result = delete_session(
                &request.provider_id,
                &request.session_id,
                &request.source_path,
            );
            match result {
                Ok(success) => DeleteSessionOutcome {
                    provider_id: request.provider_id.clone(),
                    session_id: request.session_id.clone(),
                    source_path: request.source_path.clone(),
                    success,
                    error: (!success).then(|| "Session was not deleted".to_string()),
                },
                Err(error) => DeleteSessionOutcome {
                    provider_id: request.provider_id.clone(),
                    session_id: request.session_id.clone(),
                    source_path: request.source_path.clone(),
                    success: false,
                    error: Some(error),
                },
            }
        })
        .collect()
}
