use std::str::FromStr;

use pi_switch_lib::AppType;

#[test]
fn accepts_only_pi_family_ids() {
    assert_eq!(AppType::from_str(" pi ").unwrap(), AppType::Pi);
    assert_eq!(AppType::from_str("PI-AGENT").unwrap(), AppType::Pi);
    assert_eq!(AppType::from_str("omp").unwrap(), AppType::Omp);
    assert_eq!(AppType::from_str("oh-my-pi").unwrap(), AppType::Omp);

    for removed in [
        "claude", "codex", "gemini", "opencode", "openclaw", "hermes",
    ] {
        assert!(
            AppType::from_str(removed).is_err(),
            "{removed} must be rejected"
        );
    }
}
