use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use pi_switch_lib::{update_settings, AppSettings};

pub fn test_mutex() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

pub fn test_home() -> &'static Path {
    static HOME: OnceLock<PathBuf> = OnceLock::new();
    HOME.get_or_init(|| {
        std::env::temp_dir().join(format!("pi-switch-rust-tests-{}", std::process::id()))
    })
    .as_path()
}

pub fn reset_test_home() -> PathBuf {
    let home = test_home().to_path_buf();
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).expect("create isolated test home");
    std::env::set_var("PI_SWITCH_TEST_HOME", &home);
    std::env::set_var("PI_SWITCH_CONFIG_DIR", home.join(".pi-switch"));
    std::env::set_var("HOME", &home);
    #[cfg(windows)]
    std::env::set_var("USERPROFILE", &home);
    update_settings(AppSettings::default()).expect("reset settings");
    home
}
