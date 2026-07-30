mod common;

use std::sync::Arc;

use pi_switch_lib::{AppState, AppType, Database, McpApps, McpServer, McpService};
use serde_json::json;

#[test]
fn mcp_materializes_only_for_omp() {
    let _guard = common::test_mutex().lock().unwrap();
    let home = common::reset_test_home();
    let db = Arc::new(Database::memory().unwrap());
    let state = AppState::new(db.clone());
    let server = McpServer {
        id: "demo".into(),
        name: "Demo".into(),
        server: json!({ "command": "node", "args": ["server.js"] }),
        apps: McpApps { omp: true },
        description: None,
        homepage: None,
        docs: None,
        tags: vec!["test".into()],
    };

    McpService::upsert_server(&state, server).unwrap();
    let live: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".omp/agent/mcp.json")).unwrap())
            .unwrap();
    assert_eq!(live["mcpServers"]["demo"]["command"], "node");
    assert!(McpService::toggle_app(&state, "demo", AppType::Pi, true).is_err());

    McpService::toggle_app(&state, "demo", AppType::Omp, false).unwrap();
    let live: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".omp/agent/mcp.json")).unwrap())
            .unwrap();
    assert!(live["mcpServers"].get("demo").is_none());
    assert!(!db.get_all_mcp_servers().unwrap()["demo"].apps.omp);
}
