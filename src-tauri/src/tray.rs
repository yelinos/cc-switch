use tauri::menu::{Menu, MenuBuilder, MenuItem};
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

use crate::error::AppError;
use crate::store::AppState;

pub const TRAY_ID: &str = "pi-switch-tray";

pub fn create_tray_menu(
    app: &tauri::AppHandle,
    _state: &AppState,
) -> Result<Menu<tauri::Wry>, AppError> {
    let english = crate::settings::get_settings().language.as_deref() == Some("en");
    let show = MenuItem::with_id(
        app,
        "show_main",
        if english {
            "Open Pi Switch"
        } else {
            "打开 Pi Switch"
        },
        true,
        None::<&str>,
    )
    .map_err(|e| AppError::Message(e.to_string()))?;
    let website = MenuItem::with_id(
        app,
        "open_website",
        if english {
            "Project website"
        } else {
            "项目主页"
        },
        true,
        None::<&str>,
    )
    .map_err(|e| AppError::Message(e.to_string()))?;
    let quit = MenuItem::with_id(
        app,
        "quit",
        if english { "Quit" } else { "退出" },
        true,
        None::<&str>,
    )
    .map_err(|e| AppError::Message(e.to_string()))?;
    MenuBuilder::new(app)
        .item(&show)
        .item(&website)
        .separator()
        .item(&quit)
        .build()
        .map_err(|e| AppError::Message(e.to_string()))
}

pub fn handle_tray_menu_event(app: &tauri::AppHandle, event_id: &str) {
    match event_id {
        "show_main" => {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
            apply_tray_policy(app, true);
        }
        "open_website" => {
            let _ = app
                .opener()
                .open_url("https://github.com/yelinos/cc-switch", None::<String>);
        }
        "quit" => app.exit(0),
        _ => log::debug!("Unhandled tray menu event: {event_id}"),
    }
}

pub fn refresh_tray_menu(app: &tauri::AppHandle) {
    if let Some(state) = app.try_state::<AppState>() {
        if let Ok(menu) = create_tray_menu(app, state.inner()) {
            if let Some(tray) = app.tray_by_id(TRAY_ID) {
                let _ = tray.set_menu(Some(menu));
            }
        }
    }
}

pub async fn refresh_all_usage_in_tray(_app: &tauri::AppHandle) {}

#[cfg(target_os = "macos")]
pub fn apply_tray_policy(app: &tauri::AppHandle, dock_visible: bool) {
    use tauri::ActivationPolicy;
    let _ = app.set_dock_visibility(dock_visible);
    let _ = app.set_activation_policy(if dock_visible {
        ActivationPolicy::Regular
    } else {
        ActivationPolicy::Accessory
    });
}

#[cfg(not(target_os = "macos"))]
pub fn apply_tray_policy(_app: &tauri::AppHandle, _dock_visible: bool) {}
