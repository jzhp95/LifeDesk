use sqlx::SqlitePool;
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::service::list_accounts;
use crate::modules::ai::domain::ReadonlyReportDto;
use crate::modules::assets::service::list_net_worth_snapshots;
use crate::modules::finance::service::get_monthly_summary;
use crate::modules::tasks::service::list_tasks;

pub async fn generate_readonly_report(
    pool: &SqlitePool,
    year_month: &str,
    currency: &str,
) -> AppResult<ReadonlyReportDto> {
    let accounts = list_accounts(pool, false, false).await?;
    let summary = get_monthly_summary(pool, year_month, currency).await?;
    let tasks = list_tasks(pool, false, None).await?;
    let open_tasks_count = tasks.iter().filter(|t| t.status == "open").count();
    let snaps = list_net_worth_snapshots(pool).await?;
    let latest_nw = snaps.first().map(|s| s.net_worth_minor);

    let markdown = format!(
        "### PersonalOS 月度只读摘要 ({year_month})\n- 活跃账户数：{}\n- 本月收入：{} 分 ({})\n- 本月净支出：{} 分 ({})\n- 本月结余：{} 分 ({})\n- 未完成待办：{} 项\n- 最新净资产快照：{}",
        accounts.len(),
        summary.income_minor,
        summary.currency,
        summary.expense_minor,
        summary.currency,
        summary.surplus_minor,
        summary.currency,
        open_tasks_count,
        latest_nw
            .map(|v| format!("{v} 分"))
            .unwrap_or_else(|| "未录入".to_string())
    );

    Ok(ReadonlyReportDto {
        year_month: year_month.to_string(),
        currency: summary.currency,
        active_accounts_count: accounts.len(),
        income_minor: summary.income_minor,
        expense_minor: summary.expense_minor,
        surplus_minor: summary.surplus_minor,
        open_tasks_count,
        latest_net_worth_minor: latest_nw,
        markdown,
    })
}

pub async fn authorize_ai_write_gate(
    pool: &SqlitePool,
    action_name: &str,
    confirmed_by_user: bool,
) -> AppResult<()> {
    if !confirmed_by_user {
        let _ = sqlx::query(
            "INSERT INTO audit_events (id, action, entity_type, entity_id, metadata_json) VALUES (?, 'ai.write_rejected', 'mcp', ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(action_name)
        .bind(serde_json::json!({ "reason": "user_confirmation_required" }).to_string())
        .execute(pool)
        .await;
        return Err(AppError::Security(
            "未获用户显式授权确认，已拒绝 AI/MCP 写入请求".to_string(),
        ));
    }

    sqlx::query(
        "INSERT INTO audit_events (id, action, entity_type, entity_id, metadata_json) VALUES (?, 'ai.write_confirmed', 'mcp', ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(action_name)
    .bind(serde_json::json!({ "confirmed": true }).to_string())
    .execute(pool)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn t14_rejects_unconfirmed_ai_write_and_records_audit() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let denied = authorize_ai_write_gate(&pool, "record_transaction", false).await;
        assert!(denied.is_err());

        let rejected_count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM audit_events WHERE action = 'ai.write_rejected'")
                .fetch_one(&pool)
                .await
                .unwrap();
        assert_eq!(rejected_count.0, 1);

        let report = generate_readonly_report(&pool, "2026-12", "CNY")
            .await
            .unwrap();
        assert!(report.markdown.contains("PersonalOS 月度只读摘要"));
    }
}
