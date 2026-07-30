//! Pi Switch SQLite schema.
//!
//! Pi Switch intentionally owns a fresh database under `~/.pi-switch` and does
//! not migrate CC Switch databases. Schema changes from this point forward are
//! versioned independently.

use super::{lock_conn, Database, SCHEMA_VERSION};
use crate::error::AppError;
use rusqlite::{params, Connection, OptionalExtension};

impl Database {
    pub(crate) fn create_tables(&self) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        Self::create_tables_on_conn(&conn)
    }

    pub(crate) fn create_tables_on_conn(conn: &Connection) -> Result<(), AppError> {
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS providers (
                id TEXT NOT NULL,
                app_type TEXT NOT NULL CHECK (app_type IN ('pi', 'omp')),
                name TEXT NOT NULL,
                settings_config TEXT NOT NULL,
                website_url TEXT,
                category TEXT,
                created_at INTEGER,
                sort_index INTEGER,
                notes TEXT,
                icon TEXT,
                icon_color TEXT,
                meta TEXT NOT NULL DEFAULT '{}',
                is_current INTEGER NOT NULL DEFAULT 0 CHECK (is_current IN (0, 1)),
                PRIMARY KEY (id, app_type)
            );
            CREATE INDEX IF NOT EXISTS idx_providers_app_sort
                ON providers(app_type, sort_index, created_at, id);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_providers_one_current
                ON providers(app_type) WHERE is_current = 1;

            CREATE TABLE IF NOT EXISTS mcp_servers (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                server_config TEXT NOT NULL,
                description TEXT,
                homepage TEXT,
                docs TEXT,
                tags TEXT NOT NULL DEFAULT '[]',
                enabled_omp INTEGER NOT NULL DEFAULT 0 CHECK (enabled_omp IN (0, 1))
            );

            CREATE TABLE IF NOT EXISTS prompts (
                id TEXT NOT NULL,
                app_type TEXT NOT NULL CHECK (app_type IN ('pi', 'omp')),
                name TEXT NOT NULL,
                content TEXT NOT NULL,
                description TEXT,
                enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
                created_at INTEGER,
                updated_at INTEGER,
                PRIMARY KEY (id, app_type)
            );
            CREATE INDEX IF NOT EXISTS idx_prompts_app_created
                ON prompts(app_type, created_at, id);

            CREATE TABLE IF NOT EXISTS skills (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT,
                directory TEXT NOT NULL,
                repo_owner TEXT,
                repo_name TEXT,
                repo_branch TEXT DEFAULT 'main',
                readme_url TEXT,
                enabled_pi INTEGER NOT NULL DEFAULT 0 CHECK (enabled_pi IN (0, 1)),
                enabled_omp INTEGER NOT NULL DEFAULT 0 CHECK (enabled_omp IN (0, 1)),
                installed_at INTEGER NOT NULL DEFAULT 0,
                content_hash TEXT,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_skills_directory ON skills(directory);

            CREATE TABLE IF NOT EXISTS skill_repos (
                owner TEXT NOT NULL,
                name TEXT NOT NULL,
                branch TEXT NOT NULL DEFAULT 'main',
                enabled INTEGER NOT NULL DEFAULT 1 CHECK (enabled IN (0, 1)),
                PRIMARY KEY (owner, name)
            );

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT
            );

            CREATE TABLE IF NOT EXISTS stream_check_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                provider_id TEXT NOT NULL,
                provider_name TEXT NOT NULL,
                app_type TEXT NOT NULL CHECK (app_type IN ('pi', 'omp')),
                status TEXT NOT NULL,
                success INTEGER NOT NULL CHECK (success IN (0, 1)),
                message TEXT NOT NULL,
                response_time_ms INTEGER,
                http_status INTEGER,
                model_used TEXT,
                retry_count INTEGER NOT NULL DEFAULT 0,
                tested_at INTEGER NOT NULL
            );
            CREATE INDEX IF NOT EXISTS idx_stream_check_logs_provider
                ON stream_check_logs(app_type, provider_id, tested_at DESC);

            CREATE TABLE IF NOT EXISTS profiles (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                payload TEXT NOT NULL,
                sort_order INTEGER,
                created_at INTEGER,
                updated_at INTEGER
            );
            "#,
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub(crate) fn apply_schema_migrations(&self) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        Self::apply_schema_migrations_on_conn(&conn)
    }

    pub(crate) fn apply_schema_migrations_on_conn(conn: &Connection) -> Result<(), AppError> {
        let version = Self::get_user_version(conn)?;
        if version > SCHEMA_VERSION {
            return Err(AppError::localized(
                "database.version_too_new",
                format!("数据库版本过新（{version}），当前 Pi Switch 仅支持 {SCHEMA_VERSION}。"),
                format!("Database version {version} is newer than the supported Pi Switch version {SCHEMA_VERSION}."),
            ));
        }
        if version == 0 {
            Self::create_tables_on_conn(conn)?;
            Self::set_user_version(conn, SCHEMA_VERSION)?;
        }
        Ok(())
    }

    pub(crate) fn get_user_version(conn: &Connection) -> Result<i32, AppError> {
        conn.query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub(crate) fn set_user_version(conn: &Connection, version: i32) -> Result<(), AppError> {
        conn.pragma_update(None, "user_version", version)
            .map_err(|e| AppError::Database(e.to_string()))
    }

    pub(crate) fn table_exists(conn: &Connection, table: &str) -> Result<bool, AppError> {
        let exists = conn
            .query_row(
                "SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1 LIMIT 1",
                params![table],
                |_| Ok(()),
            )
            .optional()
            .map_err(|e| AppError::Database(e.to_string()))?
            .is_some();
        Ok(exists)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_only_pi_switch_domain_tables() -> Result<(), AppError> {
        let conn = Connection::open_in_memory().map_err(|e| AppError::Database(e.to_string()))?;
        Database::create_tables_on_conn(&conn)?;
        Database::apply_schema_migrations_on_conn(&conn)?;

        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let names: Vec<String> = stmt
            .query_map([], |row| row.get(0))
            .map_err(|e| AppError::Database(e.to_string()))?
            .collect::<Result<_, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;
        assert_eq!(
            names,
            vec![
                "mcp_servers",
                "profiles",
                "prompts",
                "providers",
                "settings",
                "skill_repos",
                "skills",
                "stream_check_logs",
            ]
        );
        assert_eq!(Database::get_user_version(&conn)?, SCHEMA_VERSION);
        Ok(())
    }

    #[test]
    fn rejects_future_schema() -> Result<(), AppError> {
        let conn = Connection::open_in_memory().map_err(|e| AppError::Database(e.to_string()))?;
        Database::set_user_version(&conn, SCHEMA_VERSION + 1)?;
        assert!(Database::apply_schema_migrations_on_conn(&conn).is_err());
        Ok(())
    }
}
