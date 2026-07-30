mod common;

use std::sync::Arc;

use pi_switch_lib::{import_provider_from_deeplink, parse_deeplink_url, AppState, Database};

#[test]
fn imports_pi_provider_and_rejects_removed_apps() {
    let _guard = common::test_mutex().lock().unwrap();
    common::reset_test_home();
    let db = Arc::new(Database::memory().unwrap());
    let state = AppState::new(db.clone());

    let request = parse_deeplink_url(
        "piswitch://v1/import?resource=provider&app=pi&name=DeepLink&endpoint=https%3A%2F%2Fapi.example.com%2Fv1&apiKey=secret&model=model-1",
    ).unwrap();
    let id = import_provider_from_deeplink(&state, request).unwrap();
    let saved = db.get_provider_by_id(&id, "pi").unwrap().unwrap();
    assert_eq!(saved.name, "DeepLink");
    assert_eq!(saved.settings_config["models"][0]["id"], "model-1");

    assert!(parse_deeplink_url(
        "piswitch://v1/import?resource=provider&app=codex&name=Legacy&endpoint=https%3A%2F%2Fexample.com&model=x"
    ).is_err());
}
