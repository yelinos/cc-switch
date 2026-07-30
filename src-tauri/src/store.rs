use crate::database::Database;
use std::sync::Arc;

/// Shared application state for Pi Switch.
pub struct AppState {
    pub db: Arc<Database>,
}

impl AppState {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }
}
