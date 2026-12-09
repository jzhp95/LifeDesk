use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_currency, validate_date_ymd};
use crate::modules::budgets::domain::{BudgetStatusDto, UpsertBudgetInput};

pub async fn upsert_budget(
    pool: &SqlitePool,
    input: UpsertBudgetInput,
) -> AppResult<BudgetStatusDto> {
    let start = validate_date_ymd(&input.period_start, "periodStart")?;
    let end = validate_date_ymd(&input.period_end, "periodEnd")?;
    if end < start {
        return Err(AppError::validation(
            "periodEnd",
            "结束日期不能早于开始日期",
        ));
    }
    if input.limit_minor < 0 {
        return Err(AppError::validation("limitMinor", "预算上限不能为负数"));
    }
    let currency = validate_currency(&input.currency)?;

    let cat: Option<(String,)> = sqlx::query_as("SELECT kind FROM categories WHERE id = ?")
        .bind(&input.category_id)
        .fetch_optional(pool)
        .await?;
    let Some((cat_kind,)) = cat else {
        return Err(AppError::validation("categoryId", "所选分类不存在"));
    };
    if cat_kind != "expense" {
        return Err(AppError::validation("categoryId", "仅支出分类支持设置预算"));
    }

    let existing: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM budgets WHERE category_id = ? AND period_start = ? AND period_end = ? AND currency = ?",
    )
    .bind(&input.category_id)
    .bind(&start)
    .bind(&end)
    .bind(&currency)
    .fetch_optional(pool)
    .await?;

    let id = match existing {
        Some((existing_id,)) => {
            sqlx::query(
                "UPDATE budgets SET limit_minor = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
            )
            .bind(input.limit_minor)
            .bind(&existing_id)
            .execute(pool)
            .await?;
            existing_id
        }
        None => {
            let new_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO budgets (id, category_id, period_start, period_end, currency, limit_minor) VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&new_id)
            .bind(&input.category_id)
            .bind(&start)
            .bind(&end)
            .bind(&currency)
            .bind(input.limit_minor)
            .execute(pool)
            .await?;
            new_id
        }
    };

    list_budgets(pool, None, None)
        .await?
        .into_iter()
        .find(|b| b.id == id)
        .ok_or_else(|| AppError::NotFound("预算保存后读取失败".to_string()))
}

pub async fn delete_budget(pool: &SqlitePool, id: &str) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM budgets WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("未找到预算: {id}")));
    }
    Ok(())
}

pub async fn list_budgets(
    pool: &SqlitePool,
    period_start: Option<&str>,
    period_end: Option<&str>,
) -> AppResult<Vec<BudgetStatusDto>> {
    let rows = sqlx::query(
        r#"
        SELECT b.id, b.category_id, c.name AS category_name, b.period_start, b.period_end, b.currency, b.limit_minor
        FROM budgets b
        JOIN categories c ON c.id = b.category_id
        WHERE (?1 IS NULL OR b.period_start >= ?1)
          AND (?2 IS NULL OR b.period_end <= ?2)
        ORDER BY b.period_start DESC, c.name ASC
        "#,
    )
    .bind(period_start)
    .bind(period_end)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let cat_id: String = row.try_get("category_id")?;
        let p_start: String = row.try_get("period_start")?;
        let p_end: String = row.try_get("period_end")?;
        let currency: String = row.try_get("currency")?;
        let limit_minor: i64 = row.try_get("limit_minor")?;
        let sys_expense_id = format!("sys_expense_{currency}");

        let spent_row: (i64,) = sqlx::query_as(
            r#"
            WITH RECURSIVE cat_tree(id) AS (
                SELECT ?1
                UNION ALL
                SELECT c.id FROM categories c JOIN cat_tree ct ON c.parent_id = ct.id
            )
            SELECT COALESCE(SUM(p.amount_minor), 0)
            FROM postings p
            JOIN journal_entries j ON j.id = p.entry_id
            WHERE p.account_id = ?2
              AND j.status = 'posted'
              AND j.occurred_on >= ?3
              AND j.occurred_on <= ?4
              AND j.category_id IN (SELECT id FROM cat_tree)
            "#,
        )
        .bind(&cat_id)
        .bind(&sys_expense_id)
        .bind(&p_start)
        .bind(&p_end)
        .fetch_one(pool)
        .await?;

        let spent_minor = spent_row.0;
        let remaining_minor = limit_minor - spent_minor;
        let overspent_minor = if spent_minor > limit_minor {
            spent_minor - limit_minor
        } else {
            0
        };

        out.push(BudgetStatusDto {
            id: row.try_get("id")?,
            category_id: cat_id,
            category_name: row.try_get("category_name")?,
            period_start: p_start,
            period_end: p_end,
            currency,
            limit_minor,
            spent_minor,
            remaining_minor,
            overspent_minor,
        });
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::{AccountKind, CreateAccountInput};
    use crate::modules::accounts::service::create_account;
    use crate::modules::finance::domain::{
        CategoryKind, CreateCategoryInput, RecordRefundInput, RecordTransactionInput,
        TransactionKind,
    };
    use crate::modules::finance::service::{create_category, record_refund, record_transaction};
    use tempfile::TempDir;

    #[tokio::test]
    async fn budget_calculates_net_spent_and_overspend_after_refund() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let acc = create_account(
            &pool,
            CreateAccountInput {
                name: "储蓄卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 500_000,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        let food = create_category(
            &pool,
            CreateCategoryInput {
                name: "餐饮".to_string(),
                kind: CategoryKind::Expense,
                parent_id: None,
            },
        )
        .await
        .unwrap();

        upsert_budget(
            &pool,
            UpsertBudgetInput {
                category_id: food.id.clone(),
                period_start: "2026-12-01".to_string(),
                period_end: "2026-12-31".to_string(),
                currency: "CNY".to_string(),
                limit_minor: 200_000, // 2000.00
            },
        )
        .await
        .unwrap();

        let exp = record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Expense,
                account_id: acc.id.clone(),
                counterparty_account_id: None,
                category_id: Some(food.id.clone()),
                amount_minor: 250_000, // 2500.00
                occurred_on: "2026-12-05".to_string(),
                note: None,
                tags: None,
                source_key: None,
            },
        )
        .await
        .unwrap();

        let list1 = list_budgets(&pool, None, None).await.unwrap();
        assert_eq!(list1[0].spent_minor, 250_000);
        assert_eq!(list1[0].overspent_minor, 50_000);

        record_refund(
            &pool,
            RecordRefundInput {
                original_entry_id: exp.id,
                amount_minor: 100_000,
                occurred_on: "2026-12-06".to_string(),
                note: None,
            },
        )
        .await
        .unwrap();

        let list2 = list_budgets(&pool, None, None).await.unwrap();
        assert_eq!(list2[0].spent_minor, 150_000);
        assert_eq!(list2[0].remaining_minor, 50_000);
        assert_eq!(list2[0].overspent_minor, 0);
    }
}
