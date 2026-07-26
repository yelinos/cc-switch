//! Oh My Pi MCP synchronization.
//!
//! OMP's native `mcp.json` uses the same `mcpServers` entry shape as CC
//! Switch's unified representation, so synchronization only needs to retain
//! the file's unrelated top-level fields.

use crate::app_config::{McpApps, McpServer, MultiAppConfig};
use crate::error::AppError;
use crate::omp_config;
use serde_json::{json, Value};

pub fn sync_single_server_to_omp(
    _config: &MultiAppConfig,
    id: &str,
    server: &Value,
) -> Result<(), AppError> {
    if !omp_config::get_omp_dir().exists() {
        return Ok(());
    }
    let mut config = omp_config::read_mcp_config()?;
    let root = config
        .as_object_mut()
        .ok_or_else(|| AppError::McpValidation("OMP mcp.json root must be an object".into()))?;
    root.entry("$schema").or_insert_with(|| {
        json!("https://raw.githubusercontent.com/can1357/oh-my-pi/main/packages/coding-agent/src/config/mcp-schema.json")
    });
    let servers = root.entry("mcpServers").or_insert_with(|| json!({}));
    let servers = servers
        .as_object_mut()
        .ok_or_else(|| AppError::McpValidation("OMP mcpServers must be an object".into()))?;
    let mut live_server = server.clone();
    if let Some(spec) = live_server.as_object_mut() {
        spec.remove("enabled");
    }
    servers.insert(id.to_string(), live_server);
    if let Some(disabled) = root
        .get_mut("disabledServers")
        .and_then(Value::as_array_mut)
    {
        disabled.retain(|name| name.as_str() != Some(id));
        if disabled.is_empty() {
            root.remove("disabledServers");
        }
    }
    omp_config::write_mcp_config(&config)
}

pub fn remove_server_from_omp(id: &str) -> Result<(), AppError> {
    if !omp_config::get_mcp_path().exists() {
        return Ok(());
    }
    let mut config = omp_config::read_mcp_config()?;
    if let Some(servers) = config.get_mut("mcpServers").and_then(Value::as_object_mut) {
        servers.remove(id);
    }
    omp_config::write_mcp_config(&config)
}

pub fn import_from_omp(config: &mut MultiAppConfig) -> Result<usize, AppError> {
    let source = omp_config::read_mcp_config()?;
    let Some(source_servers) = source.get("mcpServers").and_then(Value::as_object) else {
        return Ok(0);
    };
    let disabled = source
        .get("disabledServers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect::<std::collections::HashSet<_>>();
    let servers = config.mcp.servers.get_or_insert_with(Default::default);
    let mut changed = 0;

    for (id, spec) in source_servers {
        let enabled = !disabled.contains(id.as_str())
            && spec.get("enabled").and_then(Value::as_bool) != Some(false);
        let mut unified_spec = spec.clone();
        if let Some(spec) = unified_spec.as_object_mut() {
            spec.remove("enabled");
        }
        if let Some(existing) = servers.get_mut(id) {
            if existing.apps.omp != enabled {
                existing.apps.omp = enabled;
                changed += 1;
            }
        } else {
            servers.insert(
                id.clone(),
                McpServer {
                    id: id.clone(),
                    name: id.clone(),
                    server: unified_spec,
                    apps: McpApps {
                        omp: enabled,
                        ..Default::default()
                    },
                    description: None,
                    homepage: None,
                    docs: None,
                    tags: Vec::new(),
                },
            );
            changed += 1;
        }
    }
    Ok(changed)
}
