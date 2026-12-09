use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::AppResult;
use crate::modules::automation::domain::{AutomationStatusDto, JobRunDto};
use crate::modules::investments::domain::UpsertQuoteInput;
use crate::modules::investments::service::{list_instruments, upsert_quote};

const KEY_NETWORK_ENABLED: &str = "automation.network_enabled";

pub trait QuoteProvider: Send + Sync {
    fn fetch_quote(&self, code: &str) -> Result<Decimal, String>;
}

pub struct OfflineNoopProvider;

impl QuoteProvider for OfflineNoopProvider {
    fn fetch_quote(&self, _code: &str) -> Result<Decimal, String> {
        Err("OFFLINE_NOOP".to_string())
    }
}

pub async fn get_network_enabled(pool: &SqlitePool) -> AppResult<bool> {
    let row: Option<(String,)> = sqlx::query_as("SELECT value_json FROM settings WHERE key = ?")
        .bind(KEY_NETWORK_ENABLED)
        .fetch_optional(pool)
        .await?;
    Ok(row
        .and_then(|(raw,)| serde_json::from_str::<bool>(&raw).ok())
        .unwrap_or(false))
}

pub async fn set_network_enabled(pool: &SqlitePool, enabled: bool) -> AppResult<bool> {
    let json = serde_json::to_string(&enabled).unwrap_or_else(|_| "false".to_string());
    sqlx::query(
        "INSERT INTO settings (key, value_json) VALUES (?, ?) ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json",
    )
    .bind(KEY_NETWORK_ENABLED)
    .bind(json)
    .execute(pool)
    .await?;
    get_network_enabled(pool).await
}

pub async fn list_job_runs(pool: &SqlitePool) -> AppResult<Vec<JobRunDto>> {
    let rows = sqlx::query(
        "SELECT id, job_name, occurrence_key, status, started_at, finished_at, error_code FROM job_runs ORDER BY started_at DESC LIMIT 50",
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(JobRunDto {
            id: row.try_get("id")?,
            job_name: row.try_get("job_name")?,
            occurrence_key: row.try_get("occurrence_key")?,
            status: row.try_get("status")?,
            started_at: row.try_get("started_at")?,
            finished_at: row.try_get("finished_at")?,
            error_code: row.try_get("error_code")?,
        });
    }
    Ok(out)
}

pub async fn get_automation_status(pool: &SqlitePool) -> AppResult<AutomationStatusDto> {
    Ok(AutomationStatusDto {
        network_enabled: get_network_enabled(pool).await?,
        recent_jobs: list_job_runs(pool).await?,
    })
}

/// Idempotent quote sync with failure isolation: preserves previous valid quotes on any provider failure.
pub async fn sync_quotes_with_provider(
    pool: &SqlitePool,
    provider: &dyn QuoteProvider,
    occurrence_key: &str,
    quoted_on: &str,
) -> AppResult<JobRunDto> {
    let job_name = "quote_sync";

    if let Some(existing) = sqlx::query(
        "SELECT id, job_name, occurrence_key, status, started_at, finished_at, error_code FROM job_runs WHERE job_name = ? AND occurrence_key = ? AND status = 'succeeded'",
    )
    .bind(job_name)
    .bind(occurrence_key)
    .fetch_optional(pool)
    .await?
    {
        return Ok(JobRunDto {
            id: existing.try_get("id")?,
            job_name: existing.try_get("job_name")?,
            occurrence_key: existing.try_get("occurrence_key")?,
            status: existing.try_get("status")?,
            started_at: existing.try_get("started_at")?,
            finished_at: existing.try_get("finished_at")?,
            error_code: existing.try_get("error_code")?,
        });
    }

    let id = Uuid::new_v4().to_string();
    if !get_network_enabled(pool).await? {
        sqlx::query(
            "INSERT INTO job_runs (id, job_name, occurrence_key, status, finished_at, error_code) VALUES (?, ?, ?, 'skipped_offline', CURRENT_TIMESTAMP, 'NETWORK_DISABLED') ON CONFLICT(job_name, occurrence_key) DO UPDATE SET status = 'skipped_offline', finished_at = CURRENT_TIMESTAMP, error_code = 'NETWORK_DISABLED'",
        )
        .bind(&id)
        .bind(job_name)
        .bind(occurrence_key)
        .execute(pool)
        .await?;

        return list_job_runs(pool)
            .await?
            .into_iter()
            .find(|j| j.job_name == job_name && j.occurrence_key == occurrence_key)
            .ok_or_else(|| crate::core::error::AppError::NotFound("读取任务日志失败".to_string()));
    }

    let instruments = list_instruments(pool).await?;
    let mut last_error: Option<String> = None;

    for inst in instruments {
        let Some(ref code) = inst.code else {
            continue;
        };
        match provider.fetch_quote(code) {
            Ok(price) if price > Decimal::ZERO => {
                upsert_quote(
                    pool,
                    UpsertQuoteInput {
                        instrument_id: inst.id,
                        quoted_on: quoted_on.to_string(),
                        source: "provider".to_string(),
                        price_decimal: price.normalize().to_string(),
                    },
                )
                .await?;
            }
            Ok(_) => {
                last_error = Some("INVALID_NON_POSITIVE_QUOTE".to_string());
            }
            Err(e) => {
                last_error = Some(e);
            }
        }
    }

    let final_status = if last_error.is_some() {
        "failed"
    } else {
        "succeeded"
    };

    sqlx::query(
        "INSERT INTO job_runs (id, job_name, occurrence_key, status, finished_at, error_code) VALUES (?, ?, ?, ?, CURRENT_TIMESTAMP, ?) ON CONFLICT(job_name, occurrence_key) DO UPDATE SET status = excluded.status, finished_at = CURRENT_TIMESTAMP, error_code = excluded.error_code",
    )
    .bind(&id)
    .bind(job_name)
    .bind(occurrence_key)
    .bind(final_status)
    .bind(&last_error)
    .execute(pool)
    .await?;

    list_job_runs(pool)
        .await?
        .into_iter()
        .find(|j| j.job_name == job_name && j.occurrence_key == occurrence_key)
        .ok_or_else(|| crate::core::error::AppError::NotFound("读取任务日志失败".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::investments::domain::CreateInstrumentInput;
    use crate::modules::investments::service::create_instrument;
    use tempfile::TempDir;

    struct FailingProvider;
    impl QuoteProvider for FailingProvider {
        fn fetch_quote(&self, _code: &str) -> Result<Decimal, String> {
            Err("TIMEOUT".to_string())
        }
    }

    #[tokio::test]
    async fn t11_t14_provider_failure_preserves_valid_quote_and_network_can_be_disabled() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let inst = create_instrument(
            &pool,
            CreateInstrumentInput {
                code: Some("510300".to_string()),
                name: "沪深300ETF".to_string(),
                kind: "etf".to_string(),
                currency: "CNY".to_string(),
            },
        )
        .await
        .unwrap();

        upsert_quote(
            &pool,
            UpsertQuoteInput {
                instrument_id: inst.id.clone(),
                quoted_on: "2026-12-08".to_string(),
                source: "manual".to_string(),
                price_decimal: "4.20".to_string(),
            },
        )
        .await
        .unwrap();

        // Default network_enabled is false -> skipped_offline
        let skipped =
            sync_quotes_with_provider(&pool, &FailingProvider, "2026-12-09", "2026-12-09")
                .await
                .unwrap();
        assert_eq!(skipped.status, "skipped_offline");

        // Enable network, run failing provider -> fails with error_code, preserves 4.20 quote
        set_network_enabled(&pool, true).await.unwrap();
        let failed = sync_quotes_with_provider(&pool, &FailingProvider, "2026-12-09", "2026-12-09")
            .await
            .unwrap();
        assert_eq!(failed.status, "failed");
        assert_eq!(failed.error_code.as_deref(), Some("TIMEOUT"));

        let after = list_instruments(&pool).await.unwrap();
        assert_eq!(after[0].latest_price_decimal.as_deref(), Some("4.2"));
    }
}
