use std::path::Path;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions, SqliteSynchronous};
use sqlx::SqlitePool;

use crate::core::error::AppResult;

pub async fn open_sqlite_pool(db_path: &Path) -> AppResult<SqlitePool> {
    let options = SqliteConnectOptions::new()
        .filename(db_path)
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .synchronous(SqliteSynchronous::Normal)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn migration_is_idempotent_and_enforces_foreign_keys() {
        let tmp = TempDir::new().expect("tempdir");
        let db_path = tmp.path().join("personal.db");

        let pool = open_sqlite_pool(&db_path).await.expect("first open");
        let fk_enabled: (i64,) = sqlx::query_as("PRAGMA foreign_keys;")
            .fetch_one(&pool)
            .await
            .expect("pragma fk");
        assert_eq!(fk_enabled.0, 1);

        let journal_mode: (String,) = sqlx::query_as("PRAGMA journal_mode;")
            .fetch_one(&pool)
            .await
            .expect("pragma wal");
        assert_eq!(journal_mode.0.to_lowercase(), "wal");

        // Running migration a second time must be idempotent and preserve data
        pool.close().await;
        let pool2 = open_sqlite_pool(&db_path).await.expect("second open");

        // Inserting a posting with non-existent entry/account must fail FK check
        let fk_err = sqlx::query(
            "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES ('p1', 'missing-entry', 'missing-acc', 100)",
        )
        .execute(&pool2)
        .await;
        assert!(fk_err.is_err());

        // Verify v0.2 tables exist and accept valid category row
        sqlx::query("INSERT INTO categories (id, name, kind) VALUES ('cat1', '餐饮', 'expense')")
            .execute(&pool2)
            .await
            .expect("categories table ready");
    }
}
