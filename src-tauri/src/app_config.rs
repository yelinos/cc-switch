use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::error::AppError;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppType {
    #[serde(alias = "pi-agent", alias = "pi_agent")]
    Pi,
    #[serde(alias = "oh-my-pi", alias = "oh_my_pi", alias = "ohmypi")]
    Omp,
}

impl AppType {
    pub fn parse(value: &str) -> Result<Self, AppError> {
        value.parse()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Pi => "pi",
            Self::Omp => "omp",
        }
    }

    pub fn is_additive_mode(&self) -> bool {
        true
    }

    pub fn supports_local_proxy(&self) -> bool {
        false
    }

    pub fn all() -> impl Iterator<Item = Self> {
        [Self::Pi, Self::Omp].into_iter()
    }
}

impl FromStr for AppType {
    type Err = AppError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_lowercase().as_str() {
            "pi" | "pi-agent" | "pi_agent" => Ok(Self::Pi),
            "omp" | "oh-my-pi" | "oh_my_pi" | "ohmypi" => Ok(Self::Omp),
            other => Err(AppError::localized(
                "unsupported_app",
                format!("不支持的应用标识: '{other}'。可选值: pi, omp。"),
                format!("Unsupported app id: '{other}'. Allowed: pi, omp."),
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct McpApps {
    #[serde(default)]
    pub omp: bool,
}

impl McpApps {
    pub fn is_enabled_for(&self, app: &AppType) -> bool {
        matches!(app, AppType::Omp) && self.omp
    }

    pub fn set_enabled_for(&mut self, app: &AppType, enabled: bool) {
        if matches!(app, AppType::Omp) {
            self.omp = enabled;
        }
    }

    pub fn enabled_apps(&self) -> Vec<AppType> {
        if self.omp {
            vec![AppType::Omp]
        } else {
            Vec::new()
        }
    }

    pub fn is_empty(&self) -> bool {
        !self.omp
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SkillApps {
    #[serde(default)]
    pub pi: bool,
    #[serde(default)]
    pub omp: bool,
}

impl SkillApps {
    pub fn is_enabled_for(&self, app: &AppType) -> bool {
        match app {
            AppType::Pi => self.pi,
            AppType::Omp => self.omp,
        }
    }

    pub fn set_enabled_for(&mut self, app: &AppType, enabled: bool) {
        match app {
            AppType::Pi => self.pi = enabled,
            AppType::Omp => self.omp = enabled,
        }
    }

    pub fn enabled_apps(&self) -> Vec<AppType> {
        let mut apps = Vec::new();
        if self.pi {
            apps.push(AppType::Pi);
        }
        if self.omp {
            apps.push(AppType::Omp);
        }
        apps
    }

    pub fn is_empty(&self) -> bool {
        !self.pi && !self.omp
    }

    pub fn only(app: &AppType) -> Self {
        let mut result = Self::default();
        result.set_enabled_for(app, true);
        result
    }

    pub fn from_labels(labels: &[String]) -> Self {
        let mut result = Self::default();
        for label in labels {
            if let Ok(app) = label.parse::<AppType>() {
                result.set_enabled_for(&app, true);
            }
        }
        result
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledSkill {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub directory: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub readme_url: Option<String>,
    pub apps: SkillApps,
    pub installed_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnmanagedSkill {
    pub directory: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub found_in: Vec<String>,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub id: String,
    pub name: String,
    pub server: serde_json::Value,
    pub apps: McpApps,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}
