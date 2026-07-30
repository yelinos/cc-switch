use crate::app_config::{McpApps, McpServer};
use crate::database::{lock_conn, Database};
use crate::error::AppError;
use indexmap::IndexMap;
use rusqlite::params;

impl Database {
    pub fn get_all_mcp_servers(&self) -> Result<IndexMap<String, McpServer>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn.prepare(
            "SELECT id, name, server_config, description, homepage, docs, tags, enabled_omp FROM mcp_servers ORDER BY name, id",
        ).map_err(|e| AppError::Database(e.to_string()))?;
        let rows = stmt
            .query_map([], |row| {
                let id: String = row.get(0)?;
                let server_json: String = row.get(2)?;
                let tags_json: String = row.get(6)?;
                Ok((
                    id.clone(),
                    McpServer {
                        id,
                        name: row.get(1)?,
                        server: serde_json::from_str(&server_json).unwrap_or_default(),
                        description: row.get(3)?,
                        homepage: row.get(4)?,
                        docs: row.get(5)?,
                        tags: serde_json::from_str(&tags_json).unwrap_or_default(),
                        apps: McpApps { omp: row.get(7)? },
                    },
                ))
            })
            .map_err(|e| AppError::Database(e.to_string()))?;
        let mut result = IndexMap::new();
        for row in rows {
            let (id, server) = row.map_err(|e| AppError::Database(e.to_string()))?;
            result.insert(id, server);
        }
        Ok(result)
    }

    pub fn save_mcp_server(&self, server: &McpServer) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO mcp_servers (id, name, server_config, description, homepage, docs, tags, enabled_omp)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET name=excluded.name, server_config=excluded.server_config,
             description=excluded.description, homepage=excluded.homepage, docs=excluded.docs,
             tags=excluded.tags, enabled_omp=excluded.enabled_omp",
            params![server.id, server.name, serde_json::to_string(&server.server).map_err(|e| AppError::Config(e.to_string()))?, server.description, server.homepage, server.docs, serde_json::to_string(&server.tags).map_err(|e| AppError::Config(e.to_string()))?, server.apps.omp],
        ).map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn delete_mcp_server(&self, id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute("DELETE FROM mcp_servers WHERE id=?1", params![id])
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
