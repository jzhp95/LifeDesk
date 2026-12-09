use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_date_ymd, AccountKind};
use crate::modules::accounts::service::get_account;
use crate::modules::cards::domain::{
    CardStatementDto, CreateCreditCardInput, CreditCardDto, ParsedStatementTx,
    RecordCardRepaymentInput, StatementCommitResult, UpsertStatementInput,
};
use crate::modules::finance::domain::{
    CategoryKind, CreateCategoryInput, RecordTransactionInput, TransactionKind,
};
use crate::modules::finance::service::{
    create_category, list_categories, record_transaction_in_tx,
};

pub async fn create_credit_card(
    pool: &SqlitePool,
    input: CreateCreditCardInput,
) -> AppResult<CreditCardDto> {
    let issuer = input.issuer.trim().to_string();
    if issuer.is_empty() {
        return Err(AppError::validation("issuer", "发卡行不能为空"));
    }
    if !(1..=31).contains(&input.billing_day) || !(1..=31).contains(&input.due_day) {
        return Err(AppError::validation(
            "billingDay",
            "账单日和还款日必须在 1~31 之间",
        ));
    }
    if input.limit_minor < 0 {
        return Err(AppError::validation("limitMinor", "固定额度不能为负数"));
    }

    let last4 = match input.last4 {
        Some(ref s) if !s.trim().is_empty() => {
            let trimmed = s.trim();
            if trimmed.len() != 4 || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
                return Err(AppError::validation("last4", "卡号后四位必须为 4 位数字"));
            }
            Some(trimmed.to_string())
        }
        _ => None,
    };

    let acc = get_account(pool, &input.account_id).await?;
    if acc.kind != AccountKind::Liability {
        return Err(AppError::validation(
            "accountId",
            "信用卡必须绑定负债类账户",
        ));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO credit_cards (id, account_id, issuer, last4, limit_minor, temporary_limit_minor, temporary_until, billing_day, due_day, annual_fee_minor, waiver_rule)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&input.account_id)
    .bind(&issuer)
    .bind(&last4)
    .bind(input.limit_minor)
    .bind(input.temporary_limit_minor)
    .bind(&input.temporary_until)
    .bind(input.billing_day)
    .bind(input.due_day)
    .bind(input.annual_fee_minor)
    .bind(&input.waiver_rule)
    .execute(pool)
    .await?;

    list_credit_cards(pool)
        .await?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| AppError::NotFound("创建信用卡后读取失败".to_string()))
}

pub async fn list_credit_cards(pool: &SqlitePool) -> AppResult<Vec<CreditCardDto>> {
    let rows = sqlx::query(
        r#"
        SELECT
            c.id, c.account_id, a.name AS account_name, a.currency,
            c.issuer, c.last4, c.limit_minor, c.temporary_limit_minor, c.temporary_until,
            c.billing_day, c.due_day, c.annual_fee_minor, c.waiver_rule, c.created_at,
            COALESCE(-SUM(CASE WHEN j.status = 'posted' THEN p.amount_minor ELSE 0 END), 0) AS debt_minor
        FROM credit_cards c
        JOIN accounts a ON a.id = c.account_id
        LEFT JOIN postings p ON p.account_id = a.id
        LEFT JOIN journal_entries j ON j.id = p.entry_id
        GROUP BY c.id
        ORDER BY c.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let limit_minor: i64 = row.try_get("limit_minor")?;
        let temp_limit: Option<i64> = row.try_get("temporary_limit_minor")?;
        let debt_minor: i64 = row.try_get("debt_minor")?;
        let effective_limit_minor = temp_limit.unwrap_or(limit_minor).max(limit_minor);
        out.push(CreditCardDto {
            id: row.try_get("id")?,
            account_id: row.try_get("account_id")?,
            account_name: row.try_get("account_name")?,
            currency: row.try_get("currency")?,
            issuer: row.try_get("issuer")?,
            last4: row.try_get("last4")?,
            limit_minor,
            temporary_limit_minor: temp_limit,
            temporary_until: row.try_get("temporary_until")?,
            effective_limit_minor,
            billing_day: row.try_get("billing_day")?,
            due_day: row.try_get("due_day")?,
            annual_fee_minor: row.try_get("annual_fee_minor")?,
            waiver_rule: row.try_get("waiver_rule")?,
            debt_minor,
            available_limit_minor: effective_limit_minor - debt_minor,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn upsert_statement(
    pool: &SqlitePool,
    input: UpsertStatementInput,
) -> AppResult<CardStatementDto> {
    let start = validate_date_ymd(&input.period_start, "periodStart")?;
    let end = validate_date_ymd(&input.period_end, "periodEnd")?;
    let due_on = validate_date_ymd(&input.due_on, "dueOn")?;

    let existing: Option<(String, i64)> = sqlx::query_as(
        "SELECT id, paid_minor FROM card_statements WHERE card_id = ? AND period_end = ?",
    )
    .bind(&input.card_id)
    .bind(&end)
    .fetch_optional(pool)
    .await?;

    let id = match existing {
        Some((eid, paid_minor)) => {
            let status = if paid_minor >= input.total_minor && input.total_minor > 0 {
                "paid"
            } else if paid_minor > 0 {
                "partial"
            } else {
                "open"
            };
            sqlx::query(
                "UPDATE card_statements SET period_start = ?, due_on = ?, total_minor = ?, min_payment_minor = ?, status = ? WHERE id = ?",
            )
            .bind(&start)
            .bind(&due_on)
            .bind(input.total_minor)
            .bind(input.min_payment_minor)
            .bind(status)
            .bind(&eid)
            .execute(pool)
            .await?;
            eid
        }
        None => {
            let new_id = Uuid::new_v4().to_string();
            sqlx::query(
                "INSERT INTO card_statements (id, card_id, period_start, period_end, due_on, total_minor, min_payment_minor, paid_minor, status) VALUES (?, ?, ?, ?, ?, ?, ?, 0, 'open')",
            )
            .bind(&new_id)
            .bind(&input.card_id)
            .bind(&start)
            .bind(&end)
            .bind(&due_on)
            .bind(input.total_minor)
            .bind(input.min_payment_minor)
            .execute(pool)
            .await?;
            new_id
        }
    };

    list_statements(pool, &input.card_id)
        .await?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| AppError::NotFound("保存账单后读取失败".to_string()))
}

pub async fn list_statements(pool: &SqlitePool, card_id: &str) -> AppResult<Vec<CardStatementDto>> {
    let rows = sqlx::query(
        "SELECT id, card_id, period_start, period_end, due_on, total_minor, min_payment_minor, paid_minor, status, created_at FROM card_statements WHERE card_id = ? ORDER BY period_end DESC",
    )
    .bind(card_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(CardStatementDto {
            id: row.try_get("id")?,
            card_id: row.try_get("card_id")?,
            period_start: row.try_get("period_start")?,
            period_end: row.try_get("period_end")?,
            due_on: row.try_get("due_on")?,
            total_minor: row.try_get("total_minor")?,
            min_payment_minor: row.try_get("min_payment_minor")?,
            paid_minor: row.try_get("paid_minor")?,
            status: row.try_get("status")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn record_card_repayment(
    pool: &SqlitePool,
    input: RecordCardRepaymentInput,
) -> AppResult<CardStatementDto> {
    if input.amount_minor <= 0 {
        return Err(AppError::validation("amountMinor", "还款金额必须大于 0"));
    }
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;

    let stmt = sqlx::query(
        "SELECT s.id, s.card_id, s.total_minor, s.paid_minor, c.account_id FROM card_statements s JOIN credit_cards c ON c.id = s.card_id WHERE s.id = ?",
    )
    .bind(&input.statement_id)
    .fetch_optional(pool)
    .await?;

    let Some(stmt) = stmt else {
        return Err(AppError::NotFound("账单不存在".to_string()));
    };
    let card_id: String = stmt.try_get("card_id")?;
    let card_account_id: String = stmt.try_get("account_id")?;
    let total_minor: i64 = stmt.try_get("total_minor")?;
    let prev_paid: i64 = stmt.try_get("paid_minor")?;

    let mut tx = pool.begin().await?;
    let entry_id = record_transaction_in_tx(
        &mut tx,
        RecordTransactionInput {
            kind: TransactionKind::Transfer,
            account_id: input.from_account_id,
            counterparty_account_id: Some(card_account_id),
            category_id: None,
            amount_minor: input.amount_minor,
            occurred_on,
            note: Some(input.note.unwrap_or_else(|| "信用卡还款".to_string())),
            tags: Some(vec!["信用卡还款".to_string()]),
            source_key: None,
        },
    )
    .await?;

    sqlx::query(
        "INSERT INTO card_payments (statement_id, entry_id, amount_minor) VALUES (?, ?, ?)",
    )
    .bind(&input.statement_id)
    .bind(&entry_id)
    .bind(input.amount_minor)
    .execute(&mut *tx)
    .await?;

    let new_paid = prev_paid + input.amount_minor;
    let new_status = if new_paid >= total_minor {
        "paid"
    } else {
        "partial"
    };

    sqlx::query("UPDATE card_statements SET paid_minor = ?, status = ? WHERE id = ?")
        .bind(new_paid)
        .bind(new_status)
        .bind(&input.statement_id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    list_statements(pool, &card_id)
        .await?
        .into_iter()
        .find(|s| s.id == input.statement_id)
        .ok_or_else(|| AppError::NotFound("还款后读取账单失败".to_string()))
}

pub async fn compensate_card_reminders(pool: &SqlitePool) -> AppResult<usize> {
    let open_stmts = sqlx::query(
        r#"
        SELECT s.id, s.due_on, s.total_minor, s.paid_minor, c.issuer, c.last4
        FROM card_statements s
        JOIN credit_cards c ON c.id = s.card_id
        WHERE s.status <> 'paid'
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut count = 0usize;
    for row in open_stmts {
        let stmt_id: String = row.try_get("id")?;
        let due_on: String = row.try_get("due_on")?;
        let issuer: String = row.try_get("issuer")?;
        let last4: Option<String> = row.try_get("last4")?;
        let title = format!(
            "{}信用卡{}到期还款",
            issuer,
            last4.map(|l| format!("(*{l})")).unwrap_or_default()
        );
        let res = sqlx::query(
            "INSERT OR IGNORE INTO reminders (id, source_type, source_id, occurrence_key, due_at, title, status) VALUES (?, 'credit_card', ?, ?, ?, ?, 'pending')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&stmt_id)
        .bind(format!("stmt:{stmt_id}"))
        .bind(&due_on)
        .bind(&title)
        .execute(pool)
        .await?;
        if res.rows_affected() > 0 {
            count += 1;
        }
    }
    Ok(count)
}

pub async fn commit_parsed_statement(
    pool: &SqlitePool,
    card_id: &str,
    statement_input: Option<UpsertStatementInput>,
    transactions: Vec<ParsedStatementTx>,
) -> AppResult<StatementCommitResult> {
    let card_row: Option<(String, String)> = sqlx::query_as(
        "SELECT c.account_id, a.currency FROM credit_cards c JOIN accounts a ON a.id = c.account_id WHERE c.id = ?",
    )
    .bind(card_id)
    .fetch_optional(pool)
    .await?;
    let Some((card_account_id, card_currency)) = card_row else {
        return Err(AppError::NotFound("信用卡不存在".to_string()));
    };

    let statement_id = match statement_input {
        Some(si) => Some(upsert_statement(pool, si).await?.id),
        None => None,
    };

    // Ensure default expense category exists for imported card spend
    let cats = list_categories(pool, false).await?;
    let exp_cat_id = match cats.iter().find(|c| c.kind == CategoryKind::Expense) {
        Some(c) => c.id.clone(),
        None => {
            create_category(
                pool,
                CreateCategoryInput {
                    name: "信用卡消费".to_string(),
                    kind: CategoryKind::Expense,
                    parent_id: None,
                },
            )
            .await?
            .id
        }
    };

    let mut tx = pool.begin().await?;
    let mut inserted_count = 0usize;
    let mut skipped_count = 0usize;

    for row in transactions {
        if row.classified_kind != "expense" || row.currency != card_currency {
            skipped_count += 1;
            continue;
        }

        let dup: Option<(String,)> =
            sqlx::query_as("SELECT id FROM journal_entries WHERE source_key = ?")
                .bind(&row.source_key)
                .fetch_optional(&mut *tx)
                .await?;
        if dup.is_some() {
            skipped_count += 1;
            continue;
        }

        record_transaction_in_tx(
            &mut tx,
            RecordTransactionInput {
                kind: TransactionKind::Expense,
                account_id: card_account_id.clone(),
                counterparty_account_id: None,
                category_id: Some(exp_cat_id.clone()),
                amount_minor: row.amount_minor,
                occurred_on: row.trade_date,
                note: Some(format!("[*{}] {}", row.card_last4, row.description)),
                tags: Some(vec!["信用卡账单".to_string()]),
                source_key: Some(row.source_key),
            },
        )
        .await?;

        inserted_count += 1;
    }

    tx.commit().await?;
    let _ = compensate_card_reminders(pool).await;

    Ok(StatementCommitResult {
        statement_id,
        inserted_count,
        skipped_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::CreateAccountInput;
    use crate::modules::accounts::service::create_account;
    use crate::modules::cards::parser::parse_ccb_statement_text;
    use crate::modules::finance::service::get_monthly_summary;
    use tempfile::TempDir;

    #[tokio::test]
    async fn t03_card_statement_import_and_repayment_do_not_double_count_expense() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let bank = create_account(
            &pool,
            CreateAccountInput {
                name: "建行储蓄卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 500_000,
                occurred_on: Some("2026-11-01".to_string()),
            },
        )
        .await
        .unwrap();

        let card_acc = create_account(
            &pool,
            CreateAccountInput {
                name: "建行龙卡".to_string(),
                kind: AccountKind::Liability,
                subtype: "credit_card".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-11-01".to_string()),
            },
        )
        .await
        .unwrap();

        let card = create_credit_card(
            &pool,
            CreateCreditCardInput {
                account_id: card_acc.id.clone(),
                issuer: "中国建设银行".to_string(),
                last4: Some("4961".to_string()),
                limit_minor: 5_000_000,
                temporary_limit_minor: None,
                temporary_until: None,
                billing_day: 27,
                due_day: 16,
                annual_fee_minor: None,
                waiver_rule: None,
            },
        )
        .await
        .unwrap();

        let sample = r#"
账单周期 20261028-20261127
本期到期还款日 20261216
20261120 20261120 4961 支付宝-日常消费 CNY 200.00 CNY 200.00
*20261121 20261121 4961 分期金额(不计入账单)银联-京东 CNY 900.00 CNY 900.00
"#;
        let parsed = parse_ccb_statement_text(sample, &card.id).unwrap();
        let stmt_input = UpsertStatementInput {
            card_id: card.id.clone(),
            period_start: parsed.header.period_start.clone().unwrap(),
            period_end: parsed.header.period_end.clone().unwrap(),
            due_on: parsed.header.due_on.clone().unwrap(),
            total_minor: 20_000,
            min_payment_minor: Some(2_000),
        };

        let commit1 = commit_parsed_statement(
            &pool,
            &card.id,
            Some(stmt_input),
            parsed.transactions.clone(),
        )
        .await
        .unwrap();
        assert_eq!(commit1.inserted_count, 1);
        assert_eq!(commit1.skipped_count, 1);

        // Repeat import skips idempotently
        let commit2 = commit_parsed_statement(&pool, &card.id, None, parsed.transactions)
            .await
            .unwrap();
        assert_eq!(commit2.inserted_count, 0);

        // Repay 200.00 from bank -> statement becomes paid, expense stays 200.00
        let repaid = record_card_repayment(
            &pool,
            RecordCardRepaymentInput {
                statement_id: commit1.statement_id.unwrap(),
                from_account_id: bank.id.clone(),
                amount_minor: 20_000,
                occurred_on: "2026-11-28".to_string(),
                note: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(repaid.status, "paid");

        let summary = get_monthly_summary(&pool, "2026-11", "CNY").await.unwrap();
        assert_eq!(summary.expense_minor, 20_000);
        assert_eq!(
            get_account(&pool, &card_acc.id)
                .await
                .unwrap()
                .balance_minor,
            0
        );
    }
}
