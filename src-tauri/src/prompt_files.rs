use std::path::PathBuf;

use crate::app_config::AppType;
use crate::error::AppError;

pub fn prompt_file_path(app: &AppType) -> Result<PathBuf, AppError> {
    Ok(match app {
        AppType::Pi => crate::pi_config::get_pi_dir().join("AGENTS.md"),
        AppType::Omp => crate::omp_config::get_omp_dir().join("RULES.md"),
    })
}
