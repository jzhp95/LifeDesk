use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_date_ymd, AccountKind};
use crate::modules::accounts::service::get_account;
use crate::modules::finance::domain::{RecordTransactionInput, TransactionKind};
use crate::modules::finance::service::record_transaction_in_tx;
use crate::modules::housing::domain::{
    HousingEventDto, HousingSummaryDto, RecordHousingEventInput,
};

pub async fn record_housing_event(
    pool: &SqlitePool,
    input: RecordHousingEventInput,
) -> AppResult<HousingEventDto> {
    if !matches!(
        input.kind.as_str(),
        "personal_deposit" | "employer_deposit" | "withdrawal" | "interest"
    ) {
        return Err(AppError::validation("kind", "无效的公积金事件类型"));
    }
    if input.amount_minor <= 0 {
        return Err(AppError::validation("amountMinor", "金额必须大于 0"));
    }
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;
    let acc = get_account(pool, &input.account_id).await?;
    if acc.kind != AccountKind::Asset {
        return Err(AppError::validation(
            "accountId",
            "公积金账户必须为资产类账户",
        ));
    }

    let mut tx = pool.begin().await?;
    let entry_id = if input.kind == "withdrawal" {
        let target_id = input
            .target_bank_account_id
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| {
                AppError::validation("targetBankAccountId", "公积金提取必须选择转入银行账户")
            })?;

        record_transaction_in_tx(
            &mut tx,
            RecordTransactionInput {
                kind: TransactionKind::Transfer,
                account_id: input.account_id.clone(),
                counterparty_account_id: Some(target_id.to_string()),
                category_id: None,
                amount_minor: input.amount_minor,
                occurred_on: occurred_on.clone(),
                note: Some(
                    input
                        .note
                        .clone()
                        .unwrap_or_else(|| "公积金提取".to_string()),
                ),
                tags: Some(vec!["公积金提取".to_string()]),
                source_key: None,
            },
        )
        .await?
    } else {
        // Deposits and interest adjust housing asset via system equity account (not sys_income)
        let eq_id = format!("sys_equity_{}", acc.currency);
        let existing_eq: Option<(String,)> = sqlx::query_as("SELECT id FROM accounts WHERE id = ?")
            .bind(&eq_id)
            .fetch_optional(&mut *tx)
            .await?;
        if existing_eq.is_none() {
            sqlx::query(
                "INSERT INTO accounts (id, name, kind, subtype, currency, is_system) VALUES (?, ?, 'equity', 'opening_balance', ?, 1)",
            )
            .bind(&eq_id)
            .bind(format!("期初/调整权益 ({})", acc.currency))
            .bind(&acc.currency)
            .execute(&mut *tx)
            .await?;
        }

        let eid = Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO journal_entries (id, kind, occurred_on, note, status) VALUES (?, 'general', ?, ?, 'posted')",
        )
        .bind(&eid)
        .bind(&occurred_on)
        .bind(input.note.as_deref().unwrap_or("公积金入账"))
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&eid)
        .bind(&input.account_id)
        .bind(input.amount_minor)
        .execute(&mut *tx)
        .await?;

        sqlx::query(
            "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&eid)
        .bind(&eq_id)
        .bind(-input.amount_minor)
        .execute(&mut *tx)
        .await?;

        eid
    };

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO housing_events (id, account_id, kind, occurred_on, amount_minor, note, entry_id) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.account_id)
    .bind(&input.kind)
    .bind(&occurred_on)
    .bind(input.amount_minor)
    .bind(&input.note)
    .bind(&entry_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    list_housing_events(pool, Some(&input.account_id))
        .await?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| AppError::NotFound("记录公积金事件后读取失败".to_string()))
}

pub async fn list_housing_events(
    pool: &SqlitePool,
    account_id: Option<&str>,
) -> AppResult<Vec<HousingEventDto>> {
    let rows = sqlx::query(
        r#"
        SELECT h.id, h.account_id, a.name AS account_name, a.currency, h.kind, h.occurred_on, h.amount_minor, h.note, h.entry_id, h.created_at
        FROM housing_events h
        JOIN accounts a ON a.id = h.account_id
        WHERE (?1 IS NULL OR h.account_id = ?1)
        ORDER BY h.occurred_on DESC, h.created_at DESC
        "#,
    )
    .bind(account_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(HousingEventDto {
            id: row.try_get("id")?,
            account_id: row.try_get("account_id")?,
            account_name: row.try_get("account_name")?,
            currency: row.try_get("currency")?,
            kind: row.try_get("kind")?,
            occurred_on: row.try_get("occurred_on")?,
            amount_minor: row.try_get("amount_minor")?,
            note: row.try_get("note")?,
            entry_id: row.try_get("entry_id")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn get_housing_summary(
    pool: &SqlitePool,
    account_id: &str,
) -> AppResult<HousingSummaryDto> {
    let events = list_housing_events(pool, Some(account_id)).await?;
    let mut personal_deposit_minor = 0i64;
    let mut employer_deposit_minor = 0i64;
    let mut interest_minor = 0i64;
    let mut withdrawal_minor = 0i64;

    for ev in events {
        match ev.kind.as_str() {
            "personal_deposit" => personal_deposit_minor += ev.amount_minor,
            "employer_deposit" => employer_deposit_minor += ev.amount_minor,
            "interest" => interest_minor += ev.amount_minor,
            "withdrawal" => withdrawal_minor += ev.amount_minor,
            _ => {}
        }
    }

    let acc = get_account(pool, account_id).await?;
    Ok(HousingSummaryDto {
        personal_deposit_minor,
        employer_deposit_minor,
        interest_minor,
        withdrawal_minor,
        current_balance_minor: acc.balance_minor,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::CreateAccountInput;
    use crate::modules::accounts::service::create_account;
    use crate::modules::finance::service::get_monthly_summary;
    use tempfile::TempDir;

    #[tokio::test]
    async fn housing_withdrawal_transfers_between_assets_without_inflating_income() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let hf = create_account(
            &pool,
            CreateAccountInput {
                name: "北京公积金".to_string(),
                kind: AccountKind::Asset,
                subtype: "housing_fund".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 500_000,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        let bank = create_account(
            &pool,
            CreateAccountInput {
                name: "工资卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        record_housing_event(
            &pool,
            RecordHousingEventInput {
                account_id: hf.id.clone(),
                target_bank_account_id: Some(bank.id.clone()),
                kind: "withdrawal".to_string(),
                occurred_on: "2026-12-08".to_string(),
                amount_minor: 200_000,
                note: Some("租房提取".to_string()),
            },
        )
        .await
        .unwrap();

        assert_eq!(
            get_account(&pool, &hf.id).await.unwrap().balance_minor,
            300_000
        );
        assert_eq!(
            get_account(&pool, &bank.id).await.unwrap().balance_minor,
            200_000
        );
        assert_eq!(
            get_monthly_summary(&pool, "2026-12", "CNY")
                .await
                .unwrap()
                .income_minor,
            0
        );
    }
}
