mod common;

use std::sync::Arc;

use pi_switch_lib::{AppState, AppType, Database, Provider, ProviderService};
use serde_json::json;

fn provider(id: &str, model: &str) -> Provider {
    Provider::with_id(
        id.into(),
        id.into(),
        json!({
            "baseUrl": "https://api.example.com/v1",
            "apiKey": "secret",
            "api": "openai-completions",
            "models": [{ "id": model, "name": model }]
        }),
        None,
    )
}

#[test]
fn switches_pi_and_omp_native_configs_independently() {
    let _guard = common::test_mutex().lock().unwrap();
    let home = common::reset_test_home();
    let db = Arc::new(Database::memory().unwrap());
    let state = AppState::new(db.clone());

    ProviderService::add(&state, AppType::Pi, provider("pi-demo", "pi-model"), false).unwrap();
    ProviderService::add(
        &state,
        AppType::Omp,
        provider("omp-demo", "omp-model"),
        false,
    )
    .unwrap();
    ProviderService::switch(&state, AppType::Pi, "pi-demo").unwrap();
    ProviderService::switch(&state, AppType::Omp, "omp-demo").unwrap();

    let pi_models: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(home.join(".pi/agent/models.json")).unwrap())
            .unwrap();
    assert_eq!(
        pi_models["providers"]["pi-demo"]["models"][0]["id"],
        "pi-model"
    );
    let pi_settings: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(home.join(".pi/agent/settings.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(pi_settings["defaultProvider"], "pi-demo");

    let omp_models: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(home.join(".omp/agent/models.yml")).unwrap())
            .unwrap();
    assert_eq!(
        omp_models["providers"]["omp-demo"]["models"][0]["id"],
        "omp-model"
    );
    let omp_config: serde_yaml::Value =
        serde_yaml::from_str(&std::fs::read_to_string(home.join(".omp/agent/config.yml")).unwrap())
            .unwrap();
    assert_eq!(omp_config["modelRoles"]["default"], "omp-demo/omp-model");

    assert_eq!(
        db.get_current_provider("pi").unwrap().as_deref(),
        Some("pi-demo")
    );
    assert_eq!(
        db.get_current_provider("omp").unwrap().as_deref(),
        Some("omp-demo")
    );
    assert!(db.get_all_providers("claude").unwrap().is_empty());
}

#[test]
fn rejects_provider_without_models() {
    let db = Arc::new(Database::memory().unwrap());
    let state = AppState::new(db);
    let invalid = Provider::with_id(
        "invalid".into(),
        "Invalid".into(),
        json!({ "baseUrl": "https://example.com", "api": "openai-completions", "models": [] }),
        None,
    );
    assert!(ProviderService::add(&state, AppType::Pi, invalid, false).is_err());
}
