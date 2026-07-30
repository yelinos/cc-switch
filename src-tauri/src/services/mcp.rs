use indexmap::IndexMap;
use serde_json::{json, Value};

use crate::app_config::{AppType, McpApps, McpServer};
use crate::error::AppError;
use crate::store::AppState;

pub struct McpService;

fn write_server(id: &str, server: &Value) -> Result<(), AppError> {
    let mut config = crate::omp_config::read_mcp_config()?;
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
    let mut value = server.clone();
    if let Some(object) = value.as_object_mut() {
        object.remove("enabled");
    }
    servers.insert(id.to_string(), value);
    if let Some(disabled) = root
        .get_mut("disabledServers")
        .and_then(Value::as_array_mut)
    {
        disabled.retain(|value| value.as_str() != Some(id));
        if disabled.is_empty() {
            root.remove("disabledServers");
        }
    }
    crate::omp_config::write_mcp_config(&config)
}

fn remove_server(id: &str) -> Result<(), AppError> {
    if !crate::omp_config::get_mcp_path().exists() {
        return Ok(());
    }
    let mut config = crate::omp_config::read_mcp_config()?;
    if let Some(servers) = config.get_mut("mcpServers").and_then(Value::as_object_mut) {
        servers.remove(id);
    }
    crate::omp_config::write_mcp_config(&config)
}

impl McpService {
    pub fn get_all_servers(state: &AppState) -> Result<IndexMap<String, McpServer>, AppError> {
        state.db.get_all_mcp_servers()
    }

    pub fn upsert_server(state: &AppState, server: McpServer) -> Result<(), AppError> {
        let was_enabled = state
            .db
            .get_all_mcp_servers()?
            .get(&server.id)
            .is_some_and(|existing| existing.apps.omp);
        if server.apps.omp {
            write_server(&server.id, &server.server)?;
        } else if was_enabled {
            remove_server(&server.id)?;
        }
        state.db.save_mcp_server(&server)
    }

    pub fn delete_server(state: &AppState, id: &str) -> Result<bool, AppError> {
        let exists = state.db.get_all_mcp_servers()?.contains_key(id);
        if !exists {
            return Ok(false);
        }
        remove_server(id)?;
        state.db.delete_mcp_server(id)?;
        Ok(true)
    }

    pub fn toggle_app(
        state: &AppState,
        server_id: &str,
        app: AppType,
        enabled: bool,
    ) -> Result<(), AppError> {
        if app != AppType::Omp {
            return Err(AppError::InvalidInput(
                "Only Oh My Pi supports native MCP configuration".into(),
            ));
        }
        let mut server = state
            .db
            .get_all_mcp_servers()?
            .shift_remove(server_id)
            .ok_or_else(|| AppError::InvalidInput(format!("MCP server '{server_id}' not found")))?;
        server.apps.omp = enabled;
        if enabled {
            write_server(server_id, &server.server)?;
        } else {
            remove_server(server_id)?;
        }
        state.db.save_mcp_server(&server)
    }

    pub fn import_from_omp(state: &AppState) -> Result<usize, AppError> {
        let source = crate::omp_config::read_mcp_config()?;
        let Some(source_servers) = source.get("mcpServers").and_then(Value::as_object) else {
            return Ok(0);
        };
        let disabled: std::collections::HashSet<&str> = source
            .get("disabledServers")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect();
        let existing = state.db.get_all_mcp_servers()?;
        let mut changed = 0;
        for (id, spec) in source_servers {
            let enabled = !disabled.contains(id.as_str())
                && spec.get("enabled").and_then(Value::as_bool) != Some(false);
            let mut normalized = spec.clone();
            if let Some(object) = normalized.as_object_mut() {
                object.remove("enabled");
            }
            let mut server = existing.get(id).cloned().unwrap_or_else(|| McpServer {
                id: id.clone(),
                name: id.clone(),
                server: normalized.clone(),
                apps: McpApps::default(),
                description: None,
                homepage: None,
                docs: None,
                tags: Vec::new(),
            });
            if server.server != normalized || server.apps.omp != enabled {
                server.server = normalized;
                server.apps.omp = enabled;
                state.db.save_mcp_server(&server)?;
                changed += 1;
            }
        }
        Ok(changed)
    }

    pub fn import_from_all_apps(state: &AppState) -> Result<usize, AppError> {
        Self::import_from_omp(state)
    }

    pub fn sync_all_enabled(state: &AppState) -> Result<(), AppError> {
        for server in state.db.get_all_mcp_servers()?.values() {
            if server.apps.omp {
                write_server(&server.id, &server.server)?;
            }
        }
        Ok(())
    }
}
