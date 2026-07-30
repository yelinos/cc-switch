use pi_switch_lib::{Database, Provider};
use serde_json::json;

#[test]
fn sql_backup_roundtrip_uses_pi_switch_schema_only() {
    let source = Database::memory().unwrap();
    source
        .save_provider(
            "pi",
            &Provider::with_id(
                "demo".into(),
                "Demo".into(),
                json!({
                    "baseUrl": "https://example.com/v1",
                    "apiKey": "secret",
                    "api": "openai-completions",
                    "models": [{ "id": "model-1", "name": "Model 1" }]
                }),
                None,
            ),
        )
        .unwrap();

    let sql = source.export_sql_string().unwrap();
    assert!(sql.starts_with("-- Pi Switch SQLite export"));
    assert!(!sql.contains("proxy_config"));
    assert!(!sql.contains("enabled_claude"));
    assert!(!sql.contains("model_pricing"));

    let target = Database::memory().unwrap();
    target.import_sql_string(&sql).unwrap();
    assert_eq!(target.get_all_providers("pi").unwrap()["demo"].name, "Demo");
    assert!(target.get_all_providers("omp").unwrap().is_empty());
}
