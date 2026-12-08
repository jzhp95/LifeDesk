use std::sync::Arc;

use sqlx::SqlitePool;
use tokio::sync::RwLock;

use crate::core::paths::DataPaths;

#[derive(Clone)]
pub struct AppState {
    pub paths: DataPaths,
    pub pool: Arc<RwLock<SqlitePool>>,
}

impl AppState {
    pub fn new(paths: DataPaths, pool: SqlitePool) -> Self {
        Self {
            paths,
            pool: Arc::new(RwLock::new(pool)),
        }
    }

    pub async fn pool(&self) -> SqlitePool {
        self.pool.read().await.clone()
    }
}
