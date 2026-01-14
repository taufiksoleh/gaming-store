use sqlx::SqlitePool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub db: SqlitePool,
    pub api_client: Arc<reqwest::Client>,
}

impl AppState {
    pub fn new(db: SqlitePool) -> Self {
        let api_client = Arc::new(reqwest::Client::new());
        Self { db, api_client }
    }
}
