use crate::database::{lock_conn, Database};
use crate::error::AppError;
use crate::provider::{Provider, ProviderMeta};
use indexmap::IndexMap;
use rusqlite::{params, OptionalExtension};
use std::collections::HashSet;

fn decode_provider(row: &rusqlite::Row<'_>) -> rusqlite::Result<Provider> {
    let settings_config: String = row.get(2)?;
    let meta: String = row.get(10)?;
    Ok(Provider {
        id: row.get(0)?,
        name: row.get(1)?,
        settings_config: serde_json::from_str(&settings_config).unwrap_or_default(),
        website_url: row.get(3)?,
        category: row.get(4)?,
        created_at: row.get(5)?,
        sort_index: row.get(6)?,
        notes: row.get(7)?,
        meta: serde_json::from_str::<ProviderMeta>(&meta).ok(),
        icon: row.get(8)?,
        icon_color: row.get(9)?,
    })
}

impl Database {
    pub fn get_all_providers(
        &self,
        app_type: &str,
    ) -> Result<IndexMap<String, Provider>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, name, settings_config, website_url, category, created_at,
                    sort_index, notes, icon, icon_color, meta
             FROM providers WHERE app_type=?1
             ORDER BY COALESCE(sort_index, 999999), created_at, id",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![app_type], decode_provider)
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut providers = IndexMap::new();
        for row in rows {
            let provider = row.map_err(|e| AppError::Database(e.to_string()))?;
            providers.insert(provider.id.clone(), provider);
        }
        Ok(providers)
    }

    pub fn get_provider_by_id(
        &self,
        id: &str,
        app_type: &str,
    ) -> Result<Option<Provider>, AppError> {
        let conn = lock_conn!(self.conn);
        conn.query_row(
            "SELECT id, name, settings_config, website_url, category, created_at,
                    sort_index, notes, icon, icon_color, meta
             FROM providers WHERE id=?1 AND app_type=?2",
            params![id, app_type],
            decode_provider,
        )
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn save_provider(&self, app_type: &str, provider: &Provider) -> Result<(), AppError> {
        let settings_config = serde_json::to_string(&provider.settings_config)
            .map_err(|e| AppError::Config(e.to_string()))?;
        let meta = serde_json::to_string(&provider.meta.clone().unwrap_or_default())
            .map_err(|e| AppError::Config(e.to_string()))?;
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO providers
             (id, app_type, name, settings_config, website_url, category, created_at,
              sort_index, notes, icon, icon_color, meta, is_current)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12,
                     COALESCE((SELECT is_current FROM providers WHERE id=?1 AND app_type=?2), 0))
             ON CONFLICT(id, app_type) DO UPDATE SET
               name=excluded.name, settings_config=excluded.settings_config,
               website_url=excluded.website_url, category=excluded.category,
               created_at=excluded.created_at, sort_index=excluded.sort_index,
               notes=excluded.notes, icon=excluded.icon, icon_color=excluded.icon_color,
               meta=excluded.meta",
            params![
                provider.id,
                app_type,
                provider.name,
                settings_config,
                provider.website_url,
                provider.category,
                provider.created_at,
                provider.sort_index,
                provider.notes,
                provider.icon,
                provider.icon_color,
                meta
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn delete_provider(&self, app_type: &str, id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM providers WHERE id=?1 AND app_type=?2",
            params![id, app_type],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn get_current_provider(&self, app_type: &str) -> Result<Option<String>, AppError> {
        let conn = lock_conn!(self.conn);
        conn.query_row(
            "SELECT id FROM providers WHERE app_type=?1 AND is_current=1 LIMIT 1",
            params![app_type],
            |row| row.get(0),
        )
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
    }

    pub fn set_current_provider(&self, app_type: &str, id: &str) -> Result<(), AppError> {
        let mut conn = lock_conn!(self.conn);
        let tx = conn
            .transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;
        tx.execute(
            "UPDATE providers SET is_current=0 WHERE app_type=?1",
            params![app_type],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        let updated = tx
            .execute(
                "UPDATE providers SET is_current=1 WHERE id=?1 AND app_type=?2",
                params![id, app_type],
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        if updated != 1 {
            return Err(AppError::InvalidInput(format!(
                "Provider '{id}' not found for {app_type}"
            )));
        }
        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn update_provider_settings_config(
        &self,
        app_type: &str,
        provider_id: &str,
        settings_config: &serde_json::Value,
    ) -> Result<(), AppError> {
        let value =
            serde_json::to_string(settings_config).map_err(|e| AppError::Config(e.to_string()))?;
        let conn = lock_conn!(self.conn);
        conn.execute(
            "UPDATE providers SET settings_config=?1 WHERE id=?2 AND app_type=?3",
            params![value, provider_id, app_type],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn is_providers_empty(&self) -> Result<bool, AppError> {
        let conn = lock_conn!(self.conn);
        let exists: bool = conn
            .query_row("SELECT EXISTS(SELECT 1 FROM providers)", [], |row| {
                row.get(0)
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(!exists)
    }

    pub fn get_provider_ids(&self, app_type: &str) -> Result<HashSet<String>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare("SELECT id FROM providers WHERE app_type=?1")
            .map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map(params![app_type], |row| row.get::<_, String>(0))
            .map_err(|e| AppError::Database(e.to_string()))?;
        rows.map(|row| row.map_err(|e| AppError::Database(e.to_string())))
            .collect()
    }

    pub fn has_any_provider_for_app(&self, app_type: &str) -> Result<bool, AppError> {
        Ok(!self.get_provider_ids(app_type)?.is_empty())
    }

    pub fn has_non_official_seed_provider(&self, app_type: &str) -> Result<bool, AppError> {
        self.has_any_provider_for_app(app_type)
    }

    pub fn init_default_official_providers(&self) -> Result<usize, AppError> {
        Ok(0)
    }

    pub fn ensure_official_seed_by_id(
        &self,
        _seed_id: &str,
        _app_type: crate::app_config::AppType,
    ) -> Result<bool, AppError> {
        Ok(false)
    }
}
