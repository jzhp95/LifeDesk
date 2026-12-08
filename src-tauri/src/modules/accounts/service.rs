use chrono::Utc;
use sqlx::{Row, Sqlite, SqlitePool, Transaction};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{
    validate_currency, validate_date_ymd, validate_name, validate_subtype, AccountDto, AccountKind,
    AdjustBalanceInput, CreateAccountInput, UpdateAccountInput,
};

async fn ensure_system_equity_account(
    tx: &mut Transaction<'_, Sqlite>,
    currency: &str,
) -> AppResult<String> {
    let eq_id = format!("sys_equity_{currency}");
    let existing: Option<(String,)> = sqlx::query_as("SELECT id FROM accounts WHERE id = ?")
        .bind(&eq_id)
        .fetch_optional(&mut **tx)
        .await?;

    if existing.is_none() {
        sqlx::query(
            "INSERT INTO accounts (id, name, kind, subtype, currency, is_system) VALUES (?, ?, 'equity', 'opening_balance', ?, 1)",
        )
        .bind(&eq_id)
        .bind(format!("期初/调整权益 ({currency})"))
        .bind(currency)
        .execute(&mut **tx)
        .await?;
    }

    Ok(eq_id)
}

async fn insert_balanced_pair(
    tx: &mut Transaction<'_, Sqlite>,
    entry_kind: &str,
    occurred_on: &str,
    note: Option<&str>,
    account_id: &str,
    equity_id: &str,
    account_delta_ledger_minor: i64,
) -> AppResult<()> {
    if account_delta_ledger_minor == 0 {
        return Ok(());
    }

    let equity_delta_ledger_minor = account_delta_ledger_minor
        .checked_neg()
        .ok_or_else(|| AppError::validation("amount", "金额超出有符号整数范围"))?;

    let entry_id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO journal_entries (id, kind, occurred_on, note, status) VALUES (?, ?, ?, ?, 'posted')",
    )
    .bind(&entry_id)
    .bind(entry_kind)
    .bind(occurred_on)
    .bind(note)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&entry_id)
    .bind(account_id)
    .bind(account_delta_ledger_minor)
    .execute(&mut **tx)
    .await?;

    sqlx::query(
        "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&entry_id)
    .bind(equity_id)
    .bind(equity_delta_ledger_minor)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

async fn record_audit(
    tx: &mut Transaction<'_, Sqlite>,
    action: &str,
    entity_id: &str,
    metadata: serde_json::Value,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO audit_events (id, action, entity_type, entity_id, metadata_json) VALUES (?, ?, 'account', ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(action)
    .bind(entity_id)
    .bind(metadata.to_string())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn list_accounts(
    pool: &SqlitePool,
    include_archived: bool,
    include_system: bool,
) -> AppResult<Vec<AccountDto>> {
    let rows = sqlx::query(
        r#"
        SELECT
            a.id,
            a.name,
            a.kind,
            a.subtype,
            a.currency,
            a.is_system,
            a.archived_at,
            a.created_at,
            a.updated_at,
            COALESCE(SUM(CASE WHEN j.status = 'posted' THEN p.amount_minor ELSE 0 END), 0) AS ledger_balance
        FROM accounts a
        LEFT JOIN postings p ON p.account_id = a.id
        LEFT JOIN journal_entries j ON j.id = p.entry_id
        WHERE (?1 = 1 OR a.archived_at IS NULL)
          AND (?2 = 1 OR a.is_system = 0)
        GROUP BY a.id
        ORDER BY a.is_system ASC, a.archived_at IS NOT NULL ASC, a.created_at ASC
        "#,
    )
    .bind(if include_archived { 1 } else { 0 })
    .bind(if include_system { 1 } else { 0 })
    .fetch_all(pool)
    .await?;

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let kind_str: String = row.try_get("kind")?;
        let kind = AccountKind::parse(&kind_str)?;
        let ledger_balance: i64 = row.try_get("ledger_balance")?;
        let is_system: i64 = row.try_get("is_system")?;

        result.push(AccountDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            kind,
            subtype: row.try_get("subtype")?,
            currency: row.try_get("currency")?,
            is_system: is_system != 0,
            archived_at: row.try_get("archived_at")?,
            balance_minor: ledger_balance * kind.display_sign(),
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
        });
    }

    Ok(result)
}

pub async fn get_account(pool: &SqlitePool, id: &str) -> AppResult<AccountDto> {
    let accounts = list_accounts(pool, true, true).await?;
    accounts
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| AppError::NotFound(format!("未找到账户: {id}")))
}

pub async fn create_account(pool: &SqlitePool, input: CreateAccountInput) -> AppResult<AccountDto> {
    let name = validate_name(&input.name)?;
    let subtype = validate_subtype(&input.subtype)?;
    let currency = validate_currency(&input.currency)?;
    let occurred_on = match input.occurred_on {
        Some(ref d) if !d.trim().is_empty() => validate_date_ymd(d, "occurredOn")?,
        _ => Utc::now().format("%Y-%m-%d").to_string(),
    };

    if input.kind == AccountKind::Equity && input.opening_balance_minor != 0 {
        return Err(AppError::validation(
            "openingBalanceMinor",
            "权益账户不支持设置非零期初余额",
        ));
    }

    let account_id = Uuid::new_v4().to_string();
    let mut tx = pool.begin().await?;

    sqlx::query(
        "INSERT INTO accounts (id, name, kind, subtype, currency, is_system) VALUES (?, ?, ?, ?, ?, 0)",
    )
    .bind(&account_id)
    .bind(&name)
    .bind(input.kind.as_str())
    .bind(&subtype)
    .bind(&currency)
    .execute(&mut *tx)
    .await?;

    if input.opening_balance_minor != 0 {
        let equity_id = ensure_system_equity_account(&mut tx, &currency).await?;
        let ledger_delta = input
            .opening_balance_minor
            .checked_mul(input.kind.display_sign())
            .ok_or_else(|| AppError::validation("openingBalanceMinor", "期初金额超出范围"))?;
        insert_balanced_pair(
            &mut tx,
            "opening",
            &occurred_on,
            Some("期初余额"),
            &account_id,
            &equity_id,
            ledger_delta,
        )
        .await?;
    }

    record_audit(
        &mut tx,
        "account.created",
        &account_id,
        serde_json::json!({
            "name": name,
            "kind": input.kind.as_str(),
            "currency": currency,
            "openingBalanceMinor": input.opening_balance_minor,
        }),
    )
    .await?;

    tx.commit().await?;
    get_account(pool, &account_id).await
}

pub async fn update_account(pool: &SqlitePool, input: UpdateAccountInput) -> AppResult<AccountDto> {
    let name = validate_name(&input.name)?;
    let subtype = validate_subtype(&input.subtype)?;

    let mut tx = pool.begin().await?;
    let existing: Option<(i64,)> = sqlx::query_as("SELECT is_system FROM accounts WHERE id = ?")
        .bind(&input.id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some((is_system,)) = existing else {
        return Err(AppError::NotFound(format!("未找到账户: {}", input.id)));
    };
    if is_system != 0 {
        return Err(AppError::Conflict("系统内置账户不可编辑".to_string()));
    }

    sqlx::query(
        "UPDATE accounts SET name = ?, subtype = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    )
    .bind(&name)
    .bind(&subtype)
    .bind(&input.id)
    .execute(&mut *tx)
    .await?;

    record_audit(
        &mut tx,
        "account.updated",
        &input.id,
        serde_json::json!({ "name": name, "subtype": subtype }),
    )
    .await?;

    tx.commit().await?;
    get_account(pool, &input.id).await
}

pub async fn set_account_archived(
    pool: &SqlitePool,
    id: &str,
    archived: bool,
) -> AppResult<AccountDto> {
    let mut tx = pool.begin().await?;
    let existing: Option<(i64,)> = sqlx::query_as("SELECT is_system FROM accounts WHERE id = ?")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some((is_system,)) = existing else {
        return Err(AppError::NotFound(format!("未找到账户: {id}")));
    };
    if is_system != 0 {
        return Err(AppError::Conflict("系统内置账户不可归档".to_string()));
    }

    if archived {
        sqlx::query(
            "UPDATE accounts SET archived_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    } else {
        sqlx::query(
            "UPDATE accounts SET archived_at = NULL, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    record_audit(
        &mut tx,
        if archived {
            "account.archived"
        } else {
            "account.unarchived"
        },
        id,
        serde_json::json!({ "archived": archived }),
    )
    .await?;

    tx.commit().await?;
    get_account(pool, id).await
}

pub async fn adjust_account_balance(
    pool: &SqlitePool,
    input: AdjustBalanceInput,
) -> AppResult<AccountDto> {
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;
    let current = get_account(pool, &input.account_id).await?;

    if current.is_system {
        return Err(AppError::Conflict(
            "系统内置账户不支持直接调整余额".to_string(),
        ));
    }
    if current.archived_at.is_some() {
        return Err(AppError::Conflict(
            "已归档账户请先恢复后再调整余额".to_string(),
        ));
    }
    if !matches!(current.kind, AccountKind::Asset | AccountKind::Liability) {
        return Err(AppError::validation(
            "accountId",
            "仅资产或负债账户支持余额调整",
        ));
    }

    let display_delta = input
        .target_balance_minor
        .checked_sub(current.balance_minor)
        .ok_or_else(|| AppError::validation("targetBalanceMinor", "调整差额超出范围"))?;

    if display_delta == 0 {
        return Ok(current);
    }

    let ledger_delta = display_delta
        .checked_mul(current.kind.display_sign())
        .ok_or_else(|| AppError::validation("targetBalanceMinor", "金额超出范围"))?;

    let mut tx = pool.begin().await?;
    let equity_id = ensure_system_equity_account(&mut tx, &current.currency).await?;
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("余额调整");

    insert_balanced_pair(
        &mut tx,
        "adjustment",
        &occurred_on,
        Some(note),
        &current.id,
        &equity_id,
        ledger_delta,
    )
    .await?;

    record_audit(
        &mut tx,
        "account.balance_adjusted",
        &current.id,
        serde_json::json!({
            "previousBalanceMinor": current.balance_minor,
            "targetBalanceMinor": input.target_balance_minor,
            "deltaMinor": display_delta,
        }),
    )
    .await?;

    tx.commit().await?;
    get_account(pool, &current.id).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn create_account_with_opening_balance_persists_and_balances() {
        let tmp = TempDir::new().expect("tempdir");
        let db_path = tmp.path().join("personal.db");
        let pool = open_sqlite_pool(&db_path).await.expect("open db");

        let created = create_account(
            &pool,
            CreateAccountInput {
                name: "招商银行储蓄卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "cny".to_string(),
                opening_balance_minor: 100_000, // 1000.00
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .expect("create account");

        assert_eq!(created.currency, "CNY");
        assert_eq!(created.balance_minor, 100_000);

        // Verify double-entry sum is 0 across every posted journal entry
        let unbalanced: Vec<(String, i64)> = sqlx::query_as(
            "SELECT entry_id, SUM(amount_minor) AS total FROM postings GROUP BY entry_id HAVING total <> 0",
        )
        .fetch_all(&pool)
        .await
        .expect("balance check");
        assert!(unbalanced.is_empty());

        // Reopen DB to verify persistence across restarts
        pool.close().await;
        let pool2 = open_sqlite_pool(&db_path).await.expect("reopen db");
        let listed = list_accounts(&pool2, false, false).await.expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].balance_minor, 100_000);
    }

    #[tokio::test]
    async fn rejects_invalid_currency_without_partial_writes() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let err = create_account(
            &pool,
            CreateAccountInput {
                name: "非法币种账户".to_string(),
                kind: AccountKind::Asset,
                subtype: "cash".to_string(),
                currency: "CN".to_string(),
                opening_balance_minor: 5000,
                occurred_on: None,
            },
        )
        .await;
        assert!(err.is_err());

        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM accounts")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(count.0, 0);
    }

    #[tokio::test]
    async fn adjust_balance_creates_new_entry_and_archive_preserves_history() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let created = create_account(
            &pool,
            CreateAccountInput {
                name: "现金钱包".to_string(),
                kind: AccountKind::Asset,
                subtype: "cash".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 100_000,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .expect("create");

        let adjusted = adjust_account_balance(
            &pool,
            AdjustBalanceInput {
                account_id: created.id.clone(),
                target_balance_minor: 115_000,
                occurred_on: "2026-12-08".to_string(),
                note: Some("盘点现金".to_string()),
            },
        )
        .await
        .expect("adjust");
        assert_eq!(adjusted.balance_minor, 115_000);

        let entry_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM journal_entries")
            .fetch_one(&pool)
            .await
            .expect("entries");
        assert_eq!(entry_count.0, 2);

        let archived = set_account_archived(&pool, &created.id, true)
            .await
            .expect("archive");
        assert!(archived.archived_at.is_some());
        assert_eq!(archived.balance_minor, 115_000);

        let active_only = list_accounts(&pool, false, false).await.expect("active");
        assert!(active_only.is_empty());
    }
}
