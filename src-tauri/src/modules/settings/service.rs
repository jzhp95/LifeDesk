use sqlx::SqlitePool;

use crate::core::error::AppResult;
use crate::core::paths::DataPaths;
use crate::modules::settings::domain::{
    validate_settings_input, AppSettingsDto, ThemeMode, UpdateSettingsInput,
};

const KEY_THEME: &str = "app.theme";
const KEY_BASE_CURRENCY: &str = "app.base_currency";
const KEY_TIMEZONE: &str = "app.timezone";

async fn read_setting<T: serde::de::DeserializeOwned>(
    pool: &SqlitePool,
    key: &str,
) -> AppResult<Option<T>> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value_json FROM settings WHERE key = ?")
        .bind(key)
        .fetch_optional(pool)
        .await?;

    match row {
        Some((raw,)) => Ok(serde_json::from_str(&raw).ok()),
        None => Ok(None),
    }
}

async fn write_setting<T: serde::Serialize>(
    pool: &SqlitePool,
    key: &str,
    value: &T,
) -> AppResult<()> {
    let json = serde_json::to_string(value)
        .map_err(|e| crate::core::error::AppError::Backup(format!("序列化设置失败: {e}")))?;

    sqlx::query(
        "INSERT INTO settings (key, value_json) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
    )
    .bind(key)
    .bind(json)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn get_settings(pool: &SqlitePool, paths: &DataPaths) -> AppResult<AppSettingsDto> {
    let theme = read_setting::<ThemeMode>(pool, KEY_THEME)
        .await?
        .unwrap_or_default();
    let base_currency = read_setting::<String>(pool, KEY_BASE_CURRENCY)
        .await?
        .unwrap_or_else(|| "CNY".to_string());
    let timezone = read_setting::<String>(pool, KEY_TIMEZONE)
        .await?
        .unwrap_or_else(|| "Asia/Shanghai".to_string());

    Ok(AppSettingsDto {
        theme,
        base_currency,
        timezone,
        data_root: paths.root.to_string_lossy().to_string(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn update_settings(
    pool: &SqlitePool,
    paths: &DataPaths,
    input: UpdateSettingsInput,
) -> AppResult<AppSettingsDto> {
    let validated = validate_settings_input(&input)?;
    write_setting(pool, KEY_THEME, &validated.theme).await?;
    write_setting(pool, KEY_BASE_CURRENCY, &validated.base_currency).await?;
    write_setting(pool, KEY_TIMEZONE, &validated.timezone).await?;

    get_settings(pool, paths).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn settings_persist_across_restarts() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = DataPaths::from_root(tmp.path().to_path_buf()).expect("paths");
        let pool = open_sqlite_pool(&paths.db_file).await.expect("open");

        let defaults = get_settings(&pool, &paths).await.expect("defaults");
        assert_eq!(defaults.theme, ThemeMode::Light);
        assert_eq!(defaults.base_currency, "CNY");

        let updated = update_settings(
            &pool,
            &paths,
            UpdateSettingsInput {
                theme: ThemeMode::Dark,
                base_currency: "usd".to_string(),
                timezone: "Asia/Shanghai".to_string(),
            },
        )
        .await
        .expect("update");
        assert_eq!(updated.theme, ThemeMode::Dark);
        assert_eq!(updated.base_currency, "USD");

        pool.close().await;
        let pool2 = open_sqlite_pool(&paths.db_file).await.expect("reopen");
        let reloaded = get_settings(&pool2, &paths).await.expect("reload");
        assert_eq!(reloaded.theme, ThemeMode::Dark);
        assert_eq!(reloaded.base_currency, "USD");
    }
}
