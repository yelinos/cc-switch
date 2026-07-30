use rusqlite::{params, OptionalExtension};

use crate::database::{lock_conn, Database};
use crate::error::AppError;

impl Database {
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, AppError> {
        let conn = lock_conn!(self.conn);
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_bool_flag(&self, key: &str) -> Result<bool, AppError> {
        Ok(self
            .get_setting(key)?
            .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "yes")))
    }

    pub fn get_log_config(&self) -> Result<crate::settings::LogConfig, AppError> {
        self.get_setting("log_config")?
            .map(|value| serde_json::from_str(&value).map_err(|e| AppError::Config(e.to_string())))
            .transpose()
            .map(|value| value.unwrap_or_default())
    }

    pub fn set_log_config(&self, config: &crate::settings::LogConfig) -> Result<(), AppError> {
        let value = serde_json::to_string(config).map_err(|e| AppError::Config(e.to_string()))?;
        self.set_setting("log_config", &value)
    }
}
