mod common;

use std::sync::Arc;

use pi_switch_lib::{
    AppState, AppType, Database, ProfilePayload, ProfileScope, ProfileService, Provider,
    ProviderService,
};
use serde_json::json;

fn provider(id: &str) -> Provider {
    Provider::with_id(
        id.into(),
        id.into(),
        json!({
            "baseUrl": "https://example.com/v1",
            "apiKey": "secret",
            "api": "openai-completions",
            "models": [{ "id": format!("{id}-model"), "name": id }]
        }),
        None,
    )
}

#[test]
fn profile_payload_has_only_pi_and_omp_slots() {
    let payload = ProfilePayload::default();
    let value = serde_json::to_value(payload).unwrap();
    for group in ["providers", "mcp", "skills", "prompts"] {
        let object = value[group].as_object().unwrap();
        assert_eq!(object.len(), 2);
        assert!(object.contains_key("pi"));
        assert!(object.contains_key("omp"));
    }
}

#[test]
fn pi_profile_restores_selected_provider_without_touching_omp() {
    let _guard = common::test_mutex().lock().unwrap();
    common::reset_test_home();
    let db = Arc::new(Database::memory().unwrap());
    let state = AppState::new(db.clone());

    for app in [AppType::Pi, AppType::Omp] {
        ProviderService::add(&state, app.clone(), provider("one"), false).unwrap();
        ProviderService::add(&state, app.clone(), provider("two"), false).unwrap();
        ProviderService::switch(&state, app, "one").unwrap();
    }
    let profile = ProfileService::create(&state, "Pi Project", ProfileScope::Pi).unwrap();
    ProviderService::switch(&state, AppType::Pi, "two").unwrap();
    ProviderService::switch(&state, AppType::Omp, "two").unwrap();

    let warnings = ProfileService::apply(&state, &profile.id, ProfileScope::Pi).unwrap();
    assert!(warnings.is_empty(), "unexpected warnings: {warnings:?}");
    assert_eq!(
        db.get_current_provider("pi").unwrap().as_deref(),
        Some("one")
    );
    assert_eq!(
        db.get_current_provider("omp").unwrap().as_deref(),
        Some("two")
    );
    assert_eq!(
        db.get_current_profile_id("pi").unwrap().as_deref(),
        Some(profile.id.as_str())
    );
}
