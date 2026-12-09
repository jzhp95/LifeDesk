use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_currency, validate_date_ymd};
use crate::modules::subscriptions::domain::{
    CreateSubscriptionInput, SubscriptionDto, SubscriptionRule,
};

pub fn compute_annualized_minor(amount_minor: i64, rule: &SubscriptionRule) -> i64 {
    let amt = Decimal::from(amount_minor);
    let factor = match rule.cycle.as_str() {
        "monthly" => Decimal::from(12),
        "yearly" => Decimal::from(1),
        "quarterly" => Decimal::from(4),
        "weekly" => Decimal::from(52),
        "custom_days" => {
            let d = rule.days.unwrap_or(30).max(1);
            Decimal::from(365) / Decimal::from(d)
        }
        _ => Decimal::from(12),
    };
    (amt * factor).round().to_i64().unwrap_or(0)
}

pub async fn create_subscription(
    pool: &SqlitePool,
    input: CreateSubscriptionInput,
) -> AppResult<SubscriptionDto> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("name", "订阅名称不能为空"));
    }
    if input.amount_minor < 0 {
        return Err(AppError::validation("amountMinor", "订阅金额不能为负数"));
    }
    let currency = validate_currency(&input.currency)?;
    let next_on = validate_date_ymd(&input.next_on, "nextOn")?;
    let rule_json = serde_json::to_string(&input.rule)
        .map_err(|e| AppError::validation("rule", format!("无效周期规则: {e}")))?;

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO subscriptions (id, name, currency, amount_minor, rule_json, next_on, auto_renew, active) VALUES (?, ?, ?, ?, ?, ?, ?, 1)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&currency)
    .bind(input.amount_minor)
    .bind(&rule_json)
    .bind(&next_on)
    .bind(if input.auto_renew { 1 } else { 0 })
    .execute(pool)
    .await?;

    list_subscriptions(pool, true)
        .await?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| AppError::NotFound("创建订阅后读取失败".to_string()))
}

pub async fn list_subscriptions(
    pool: &SqlitePool,
    include_inactive: bool,
) -> AppResult<Vec<SubscriptionDto>> {
    let rows = sqlx::query(
        "SELECT id, name, currency, amount_minor, rule_json, next_on, auto_renew, active, created_at FROM subscriptions WHERE (?1 = 1 OR active = 1) ORDER BY next_on ASC",
    )
    .bind(if include_inactive { 1 } else { 0 })
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let rule_raw: String = row.try_get("rule_json")?;
        let rule: SubscriptionRule = serde_json::from_str(&rule_raw).unwrap_or(SubscriptionRule {
            cycle: "monthly".to_string(),
            days: None,
        });
        let amount_minor: i64 = row.try_get("amount_minor")?;
        let active: i64 = row.try_get("active")?;
        let auto_renew: i64 = row.try_get("auto_renew")?;
        let annualized_minor = if active != 0 {
            compute_annualized_minor(amount_minor, &rule)
        } else {
            0
        };
        out.push(SubscriptionDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            currency: row.try_get("currency")?,
            amount_minor,
            rule,
            next_on: row.try_get("next_on")?,
            auto_renew: auto_renew != 0,
            active: active != 0,
            annualized_minor,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn set_subscription_active(pool: &SqlitePool, id: &str, active: bool) -> AppResult<()> {
    sqlx::query("UPDATE subscriptions SET active = ? WHERE id = ?")
        .bind(if active { 1 } else { 0 })
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Idempotent renewal reminder compensation: never auto-deducts or posts expenses.
pub async fn compensate_subscription_reminders(
    pool: &SqlitePool,
    up_to_ymd: &str,
) -> AppResult<usize> {
    let cutoff = validate_date_ymd(up_to_ymd, "upToYmd")?;
    let subs = sqlx::query(
        "SELECT id, name, next_on FROM subscriptions WHERE active = 1 AND next_on <= ?",
    )
    .bind(&cutoff)
    .fetch_all(pool)
    .await?;

    let mut count = 0usize;
    for row in subs {
        let id: String = row.try_get("id")?;
        let name: String = row.try_get("name")?;
        let next_on: String = row.try_get("next_on")?;
        let res = sqlx::query(
            "INSERT OR IGNORE INTO reminders (id, source_type, source_id, occurrence_key, due_at, title, status) VALUES (?, 'subscription', ?, ?, ?, ?, 'pending')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&id)
        .bind(format!("sub:{next_on}"))
        .bind(&next_on)
        .bind(format!("订阅到期提醒：{name}"))
        .execute(pool)
        .await?;
        if res.rows_affected() > 0 {
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn annualized_cost_and_idempotent_reminder_never_auto_post_expense() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        create_subscription(
            &pool,
            CreateSubscriptionInput {
                name: "云存储".to_string(),
                currency: "CNY".to_string(),
                amount_minor: 3_000,
                rule: SubscriptionRule {
                    cycle: "monthly".to_string(),
                    days: None,
                },
                next_on: "2026-12-09".to_string(),
                auto_renew: true,
            },
        )
        .await
        .unwrap();

        let subs = list_subscriptions(&pool, false).await.unwrap();
        assert_eq!(subs[0].annualized_minor, 36_000);

        let r1 = compensate_subscription_reminders(&pool, "2026-12-09")
            .await
            .unwrap();
        let r2 = compensate_subscription_reminders(&pool, "2026-12-09")
            .await
            .unwrap();
        assert_eq!(r1, 1);
        assert_eq!(r2, 0);

        let entries: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(entries.0, 0);
    }
}
