mod common;

use pi_switch_lib::{AppType, Provider};
use serde_json::json;

#[test]
fn native_provider_files_keep_unknown_fields() {
    let _guard = common::test_mutex().lock().unwrap();
    let home = common::reset_test_home();
    let provider = Provider::with_id(
        "custom".into(),
        "Custom".into(),
        json!({
            "baseUrl": "https://example.com/v1",
            "apiKey": "secret",
            "api": "openai-completions",
            "models": [{ "id": "m", "name": "M" }],
            "futureField": { "enabled": true }
        }),
        None,
    );
    let state = pi_switch_lib::AppState::new(std::sync::Arc::new(
        pi_switch_lib::Database::memory().unwrap(),
    ));
    pi_switch_lib::ProviderService::add(&state, AppType::Pi, provider, true).unwrap();

    let value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".pi/agent/models.json")).unwrap())
            .unwrap();
    assert_eq!(value["providers"]["custom"]["futureField"]["enabled"], true);
}
