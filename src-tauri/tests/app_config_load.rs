mod common;

use pi_switch_lib::{AppSettings, Database};

#[test]
fn fresh_storage_uses_pi_switch_namespace() {
    let _guard = common::test_mutex().lock().unwrap();
    let home = common::reset_test_home();
    let _db = Database::init().unwrap();
    assert!(home.join(".pi-switch/pi-switch.db").exists());
    assert!(!home.join(".cc-switch").exists());

    let json = serde_json::to_value(AppSettings::default()).unwrap();
    let visible = json["visibleApps"].as_object().unwrap();
    assert_eq!(visible.len(), 2);
    assert_eq!(visible["pi"], true);
    assert_eq!(visible["omp"], true);
}
