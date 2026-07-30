use std::collections::HashMap;
use std::process::Command;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub async fn open_external(app: AppHandle, url: String) -> Result<bool, String> {
    let parsed = url::Url::parse(&url).map_err(|e| e.to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Unsupported URL scheme".into());
    }
    app.opener()
        .open_url(url, None::<String>)
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn copy_text_to_clipboard(text: String) -> Result<bool, String> {
    tokio::task::spawn_blocking(move || {
        arboard::Clipboard::new()
            .map_err(|e| e.to_string())?
            .set_text(text)
            .map_err(|e| e.to_string())?;
        Ok(true)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn is_portable_mode() -> Result<bool, String> {
    Ok(std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .is_some_and(|dir| dir.join("portable.ini").is_file()))
}

#[tauri::command]
pub async fn get_init_error() -> Result<Option<crate::init_status::InitErrorPayload>, String> {
    Ok(crate::init_status::get_init_error())
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WslShellPreferenceInput {
    pub wsl_shell: Option<String>,
    pub wsl_shell_flag: Option<String>,
}

#[derive(Serialize)]
pub struct ToolVersion {
    name: String,
    version: Option<String>,
    latest_version: Option<String>,
    error: Option<String>,
    installed_but_broken: bool,
    env_type: String,
    wsl_distro: Option<String>,
}

fn tool_version(tool: &str) -> ToolVersion {
    let output = Command::new(tool).arg("--version").output();
    let env_type = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    };
    match output {
        Ok(output) if output.status.success() => ToolVersion {
            name: tool.into(),
            version: Some(String::from_utf8_lossy(&output.stdout).trim().to_string()),
            latest_version: None,
            error: None,
            installed_but_broken: false,
            env_type: env_type.into(),
            wsl_distro: None,
        },
        Ok(output) => ToolVersion {
            name: tool.into(),
            version: None,
            latest_version: None,
            error: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            installed_but_broken: true,
            env_type: env_type.into(),
            wsl_distro: None,
        },
        Err(_) => ToolVersion {
            name: tool.into(),
            version: None,
            latest_version: None,
            error: None,
            installed_but_broken: false,
            env_type: env_type.into(),
            wsl_distro: None,
        },
    }
}

#[tauri::command]
pub async fn get_tool_versions(
    tools: Option<Vec<String>>,
    _wsl_shell_by_tool: Option<HashMap<String, WslShellPreferenceInput>>,
) -> Result<Vec<ToolVersion>, String> {
    let tools = tools.unwrap_or_else(|| vec!["pi".into(), "omp".into()]);
    Ok(tools
        .into_iter()
        .filter(|tool| matches!(tool.as_str(), "pi" | "omp"))
        .map(|tool| tool_version(&tool))
        .collect())
}

fn lifecycle_script(tool: &str, action: &str, windows: bool) -> Result<&'static str, String> {
    match (tool, action, windows) {
        ("pi", "install", true) => {
            Ok("npm install -g --ignore-scripts @earendil-works/pi-coding-agent")
        }
        ("omp", "install", true) => Ok("irm https://omp.sh/install.ps1 | iex"),
        ("pi", "install", false) => Ok("tmp=$(mktemp) && curl -fsSL https://pi.dev/install.sh -o \"$tmp\" && bash \"$tmp\"; status=$?; rm -f \"$tmp\"; exit $status"),
        ("omp", "install", false) => Ok("tmp=$(mktemp) && curl -fsSL https://omp.sh/install -o \"$tmp\" && bash \"$tmp\"; status=$?; rm -f \"$tmp\"; exit $status"),
        ("pi", "update", _) => Ok("pi update --self"),
        ("omp", "update", _) => Ok("omp update"),
        _ => Err(format!("Unsupported tool/action: {tool}/{action}")),
    }
}

#[tauri::command]
pub async fn run_tool_lifecycle_action(
    tools: Vec<String>,
    action: String,
    _wsl_shell_by_tool: Option<HashMap<String, WslShellPreferenceInput>>,
) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        for tool in tools {
            let script = lifecycle_script(&tool, &action, cfg!(target_os = "windows"))?;
            let status = if cfg!(target_os = "windows") {
                Command::new("powershell")
                    .args(["-NoProfile", "-Command", script])
                    .status()
            } else {
                Command::new("bash").args(["-c", script]).status()
            }
            .map_err(|e| e.to_string())?;
            if !status.success() {
                return Err(format!("{tool} {action} failed"));
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct ToolInstallation {
    path: String,
    version: Option<String>,
    runnable: bool,
    error: Option<String>,
    source: String,
    is_path_default: bool,
}

#[derive(Serialize)]
pub struct ToolInstallationReport {
    tool: String,
    installs: Vec<ToolInstallation>,
    is_conflict: bool,
    needs_confirmation: bool,
    command: String,
    anchored: bool,
}

#[tauri::command]
pub async fn probe_tool_installations(
    tools: Vec<String>,
) -> Result<Vec<ToolInstallationReport>, String> {
    Ok(tools
        .into_iter()
        .filter(|tool| matches!(tool.as_str(), "pi" | "omp"))
        .map(|tool| ToolInstallationReport {
            tool: tool.clone(),
            installs: Vec::new(),
            is_conflict: false,
            needs_confirmation: false,
            command: lifecycle_script(&tool, "update", cfg!(target_os = "windows"))
                .unwrap_or_default()
                .into(),
            anchored: false,
        })
        .collect())
}

#[tauri::command]
pub async fn set_window_theme(app: AppHandle, theme: Option<String>) -> Result<(), String> {
    let theme = match theme.as_deref() {
        Some("dark") => Some(tauri::Theme::Dark),
        Some("light") => Some(tauri::Theme::Light),
        _ => None,
    };
    if let Some(window) = app.get_webview_window("main") {
        window.set_theme(theme).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::lifecycle_script;

    #[test]
    fn lifecycle_scripts_match_supported_platforms() {
        assert!(lifecycle_script("pi", "install", false)
            .unwrap()
            .contains("https://pi.dev/install.sh"));
        assert_eq!(
            lifecycle_script("pi", "install", true).unwrap(),
            "npm install -g --ignore-scripts @earendil-works/pi-coding-agent"
        );
        assert_eq!(
            lifecycle_script("omp", "install", true).unwrap(),
            "irm https://omp.sh/install.ps1 | iex"
        );
        assert_eq!(
            lifecycle_script("pi", "update", true).unwrap(),
            "pi update --self"
        );
        assert!(lifecycle_script("unknown", "install", false).is_err());
    }
}
