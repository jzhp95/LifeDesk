use sqlx::{Row, Sqlite, SqlitePool, Transaction};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_date_ymd, AccountKind};
use crate::modules::finance::domain::{
    validate_category_name, validate_positive_amount, CategoryDto, CategoryKind,
    CreateCategoryInput, JournalEntryDto, LedgerFilterInput, MonthlyFinanceSummaryDto,
    RecordRefundInput, RecordTransactionInput, ReverseEntryInput, TransactionKind,
    UpdateCategoryInput,
};

async fn ensure_system_clearing_account(
    tx: &mut Transaction<'_, Sqlite>,
    kind: CategoryKind,
    currency: &str,
) -> AppResult<String> {
    let prefix = match kind {
        CategoryKind::Income => "sys_income",
        CategoryKind::Expense => "sys_expense",
    };
    let acc_id = format!("{prefix}_{currency}");
    let existing: Option<(String,)> = sqlx::query_as("SELECT id FROM accounts WHERE id = ?")
        .bind(&acc_id)
        .fetch_optional(&mut **tx)
        .await?;

    if existing.is_none() {
        let label = match kind {
            CategoryKind::Income => format!("系统收入清算 ({currency})"),
            CategoryKind::Expense => format!("系统支出清算 ({currency})"),
        };
        sqlx::query(
            "INSERT INTO accounts (id, name, kind, subtype, currency, is_system) VALUES (?, ?, ?, 'clearing', ?, 1)",
        )
        .bind(&acc_id)
        .bind(label)
        .bind(kind.as_str())
        .bind(currency)
        .execute(&mut **tx)
        .await?;
    }

    Ok(acc_id)
}

async fn load_account_for_tx(
    tx: &mut Transaction<'_, Sqlite>,
    account_id: &str,
    field: &str,
) -> AppResult<(AccountKind, String, bool, Option<String>)> {
    let row =
        sqlx::query("SELECT kind, currency, is_system, archived_at FROM accounts WHERE id = ?")
            .bind(account_id)
            .fetch_optional(&mut **tx)
            .await?;

    let Some(row) = row else {
        return Err(AppError::validation(field, "指定账户不存在"));
    };

    let kind_str: String = row.try_get("kind")?;
    let kind = AccountKind::parse(&kind_str)?;
    let currency: String = row.try_get("currency")?;
    let is_system: i64 = row.try_get("is_system")?;
    let archived_at: Option<String> = row.try_get("archived_at")?;

    if is_system != 0 {
        return Err(AppError::validation(field, "不能直接选择系统内置清算账户"));
    }
    if archived_at.is_some() {
        return Err(AppError::validation(field, "已归档账户不能录入新交易"));
    }
    if !matches!(kind, AccountKind::Asset | AccountKind::Liability) {
        return Err(AppError::validation(field, "仅资产或负债账户支持日常交易"));
    }

    Ok((kind, currency, is_system != 0, archived_at))
}

async fn attach_tags(
    tx: &mut Transaction<'_, Sqlite>,
    entry_id: &str,
    tags: &[String],
) -> AppResult<()> {
    for raw in tags {
        let name = raw.trim();
        if name.is_empty() {
            continue;
        }
        let existing: Option<(String,)> = sqlx::query_as("SELECT id FROM tags WHERE name = ?")
            .bind(name)
            .fetch_optional(&mut **tx)
            .await?;

        let tag_id = match existing {
            Some((id,)) => id,
            None => {
                let id = Uuid::new_v4().to_string();
                sqlx::query("INSERT INTO tags (id, name) VALUES (?, ?)")
                    .bind(&id)
                    .bind(name)
                    .execute(&mut **tx)
                    .await?;
                id
            }
        };

        sqlx::query("INSERT OR IGNORE INTO entry_tags (entry_id, tag_id) VALUES (?, ?)")
            .bind(entry_id)
            .bind(&tag_id)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

async fn record_audit(
    tx: &mut Transaction<'_, Sqlite>,
    action: &str,
    entity_type: &str,
    entity_id: &str,
    metadata: serde_json::Value,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO audit_events (id, action, entity_type, entity_id, metadata_json) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(action)
    .bind(entity_type)
    .bind(entity_id)
    .bind(metadata.to_string())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn list_categories(
    pool: &SqlitePool,
    include_archived: bool,
) -> AppResult<Vec<CategoryDto>> {
    let rows = sqlx::query(
        r#"
        SELECT id, name, kind, parent_id, archived_at, created_at
        FROM categories
        WHERE (?1 = 1 OR archived_at IS NULL)
        ORDER BY kind ASC, parent_id IS NOT NULL ASC, created_at ASC
        "#,
    )
    .bind(if include_archived { 1 } else { 0 })
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let kind_str: String = row.try_get("kind")?;
        out.push(CategoryDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            kind: CategoryKind::parse(&kind_str)?,
            parent_id: row.try_get("parent_id")?,
            archived_at: row.try_get("archived_at")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn create_category(
    pool: &SqlitePool,
    input: CreateCategoryInput,
) -> AppResult<CategoryDto> {
    let name = validate_category_name(&input.name)?;
    let id = Uuid::new_v4().to_string();

    if let Some(ref pid) = input.parent_id {
        let parent: Option<(String,)> = sqlx::query_as("SELECT kind FROM categories WHERE id = ?")
            .bind(pid)
            .fetch_optional(pool)
            .await?;
        let Some((p_kind,)) = parent else {
            return Err(AppError::validation("parentId", "父分类不存在"));
        };
        if p_kind != input.kind.as_str() {
            return Err(AppError::validation(
                "parentId",
                "子分类类型必须与父分类一致",
            ));
        }
    }

    sqlx::query("INSERT INTO categories (id, name, kind, parent_id) VALUES (?, ?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(input.kind.as_str())
        .bind(&input.parent_id)
        .execute(pool)
        .await?;

    list_categories(pool, true)
        .await?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| AppError::NotFound("分类创建后读取失败".to_string()))
}

pub async fn update_category(
    pool: &SqlitePool,
    input: UpdateCategoryInput,
) -> AppResult<CategoryDto> {
    let name = validate_category_name(&input.name)?;
    let res = sqlx::query("UPDATE categories SET name = ? WHERE id = ?")
        .bind(&name)
        .bind(&input.id)
        .execute(pool)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("未找到分类: {}", input.id)));
    }

    list_categories(pool, true)
        .await?
        .into_iter()
        .find(|c| c.id == input.id)
        .ok_or_else(|| AppError::NotFound(format!("未找到分类: {}", input.id)))
}

pub async fn set_category_archived(
    pool: &SqlitePool,
    id: &str,
    archived: bool,
) -> AppResult<CategoryDto> {
    let res = if archived {
        sqlx::query("UPDATE categories SET archived_at = CURRENT_TIMESTAMP WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?
    } else {
        sqlx::query("UPDATE categories SET archived_at = NULL WHERE id = ?")
            .bind(id)
            .execute(pool)
            .await?
    };

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("未找到分类: {id}")));
    }

    list_categories(pool, true)
        .await?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| AppError::NotFound(format!("未找到分类: {id}")))
}

pub async fn record_transaction_in_tx(
    tx: &mut Transaction<'_, Sqlite>,
    input: RecordTransactionInput,
) -> AppResult<String> {
    let amount = validate_positive_amount(input.amount_minor)?;
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;

    if let Some(ref sk) = input.source_key {
        let dup: Option<(String,)> =
            sqlx::query_as("SELECT id FROM journal_entries WHERE source_key = ?")
                .bind(sk)
                .fetch_optional(&mut **tx)
                .await?;
        if dup.is_some() {
            return Err(AppError::Conflict(format!("重复的来源键: {sk}")));
        }
    }

    let (_acc_kind, currency, _, _) =
        load_account_for_tx(tx, &input.account_id, "accountId").await?;

    let entry_id = Uuid::new_v4().to_string();
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    match input.kind {
        TransactionKind::Income | TransactionKind::Expense => {
            let cat_id = input
                .category_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| AppError::validation("categoryId", "收支交易必须选择分类"))?;

            let cat_row: Option<(String, Option<String>)> =
                sqlx::query_as("SELECT kind, archived_at FROM categories WHERE id = ?")
                    .bind(cat_id)
                    .fetch_optional(&mut **tx)
                    .await?;
            let Some((cat_kind, cat_archived)) = cat_row else {
                return Err(AppError::validation("categoryId", "所选分类不存在"));
            };
            if cat_archived.is_some() {
                return Err(AppError::validation(
                    "categoryId",
                    "已归档分类不可用于新记账",
                ));
            }
            if cat_kind != input.kind.as_str() {
                return Err(AppError::validation(
                    "categoryId",
                    "分类类型与交易类型不匹配",
                ));
            }

            let clearing_kind = if input.kind == TransactionKind::Income {
                CategoryKind::Income
            } else {
                CategoryKind::Expense
            };
            let clearing_id = ensure_system_clearing_account(tx, clearing_kind, &currency).await?;

            // Income: debit asset/liability (+amount), credit sys_income (-amount)
            // Expense: credit asset/liability (-amount), debit sys_expense (+amount)
            let (acc_posting, clearing_posting) = if input.kind == TransactionKind::Income {
                (amount, -amount)
            } else {
                (-amount, amount)
            };

            sqlx::query(
                "INSERT INTO journal_entries (id, kind, occurred_on, note, category_id, status, source_key) VALUES (?, ?, ?, ?, ?, 'posted', ?)",
            )
            .bind(&entry_id)
            .bind(input.kind.as_str())
            .bind(&occurred_on)
            .bind(&note)
            .bind(cat_id)
            .bind(&input.source_key)
            .execute(&mut **tx)
            .await?;

            sqlx::query(
                "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&entry_id)
            .bind(&input.account_id)
            .bind(acc_posting)
            .execute(&mut **tx)
            .await?;

            sqlx::query(
                "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&entry_id)
            .bind(&clearing_id)
            .bind(clearing_posting)
            .execute(&mut **tx)
            .await?;
        }
        TransactionKind::Transfer => {
            let target_id = input
                .counterparty_account_id
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| {
                    AppError::validation("counterpartyAccountId", "内部转账必须选择转入账户")
                })?;

            if target_id == input.account_id {
                return Err(AppError::validation(
                    "counterpartyAccountId",
                    "转出账户与转入账户不能相同",
                ));
            }

            let (_target_kind, target_currency, _, _) =
                load_account_for_tx(tx, target_id, "counterpartyAccountId").await?;
            if target_currency != currency {
                return Err(AppError::validation(
                    "counterpartyAccountId",
                    "首版内部转账仅支持相同币种账户",
                ));
            }

            sqlx::query(
                "INSERT INTO journal_entries (id, kind, occurred_on, note, category_id, status, source_key) VALUES (?, 'transfer', ?, ?, NULL, 'posted', ?)",
            )
            .bind(&entry_id)
            .bind(&occurred_on)
            .bind(&note)
            .bind(&input.source_key)
            .execute(&mut **tx)
            .await?;

            sqlx::query(
                "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&entry_id)
            .bind(&input.account_id)
            .bind(-amount)
            .execute(&mut **tx)
            .await?;

            sqlx::query(
                "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&entry_id)
            .bind(target_id)
            .bind(amount)
            .execute(&mut **tx)
            .await?;
        }
    }

    if let Some(ref tags) = input.tags {
        attach_tags(tx, &entry_id, tags).await?;
    }

    record_audit(
        tx,
        "finance.entry_created",
        "journal_entry",
        &entry_id,
        serde_json::json!({ "kind": input.kind.as_str(), "amountMinor": amount, "currency": currency }),
    )
    .await?;

    Ok(entry_id)
}

pub async fn record_transaction(
    pool: &SqlitePool,
    input: RecordTransactionInput,
) -> AppResult<JournalEntryDto> {
    let mut tx = pool.begin().await?;
    let entry_id = record_transaction_in_tx(&mut tx, input).await?;
    tx.commit().await?;
    get_journal_entry(pool, &entry_id).await
}

pub async fn record_refund(
    pool: &SqlitePool,
    input: RecordRefundInput,
) -> AppResult<JournalEntryDto> {
    let refund_amount = validate_positive_amount(input.amount_minor)?;
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;

    let mut tx = pool.begin().await?;
    let orig = sqlx::query("SELECT kind, status, category_id FROM journal_entries WHERE id = ?")
        .bind(&input.original_entry_id)
        .fetch_optional(&mut *tx)
        .await?;

    let Some(orig) = orig else {
        return Err(AppError::NotFound("原支出分录不存在".to_string()));
    };
    let orig_kind: String = orig.try_get("kind")?;
    let orig_status: String = orig.try_get("status")?;
    let orig_category_id: Option<String> = orig.try_get("category_id")?;

    if orig_kind != "expense" || orig_status != "posted" {
        return Err(AppError::Conflict(
            "仅已过账的支出分录支持关联退款".to_string(),
        ));
    }

    // Find original user account posting (negative amount on user account) and clearing posting
    let orig_postings = sqlx::query(
        r#"
        SELECT p.account_id, p.amount_minor, a.currency, a.is_system
        FROM postings p
        JOIN accounts a ON a.id = p.account_id
        WHERE p.entry_id = ?
        "#,
    )
    .bind(&input.original_entry_id)
    .fetch_all(&mut *tx)
    .await?;

    let mut user_account_id = None;
    let mut clearing_account_id = None;
    let mut orig_expense_minor = 0i64;
    for p in orig_postings {
        let is_sys: i64 = p.try_get("is_system")?;
        let amt: i64 = p.try_get("amount_minor")?;
        let acc_id: String = p.try_get("account_id")?;
        if is_sys == 0 {
            user_account_id = Some(acc_id);
            orig_expense_minor = amt.abs();
        } else {
            clearing_account_id = Some(acc_id);
        }
    }

    let Some(user_acc) = user_account_id else {
        return Err(AppError::Conflict("无法定位原支出资金账户".to_string()));
    };
    let Some(clearing_acc) = clearing_account_id else {
        return Err(AppError::Conflict("无法定位原支出清算账户".to_string()));
    };

    let existing_refunded: (i64,) = sqlx::query_as(
        r#"
        SELECT COALESCE(SUM(ABS(p.amount_minor)), 0)
        FROM journal_entries j
        JOIN postings p ON p.entry_id = j.id
        JOIN accounts a ON a.id = p.account_id
        WHERE j.reversal_of = ? AND j.kind = 'refund' AND j.status = 'posted' AND a.is_system = 0
        "#,
    )
    .bind(&input.original_entry_id)
    .fetch_one(&mut *tx)
    .await?;

    if existing_refunded.0 + refund_amount > orig_expense_minor {
        return Err(AppError::validation(
            "amountMinor",
            "累计退款金额不能超过原支出金额",
        ));
    }

    let refund_id = Uuid::new_v4().to_string();
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("支出退款");

    sqlx::query(
        "INSERT INTO journal_entries (id, kind, occurred_on, note, category_id, status, reversal_of) VALUES (?, 'refund', ?, ?, ?, 'posted', ?)",
    )
    .bind(&refund_id)
    .bind(&occurred_on)
    .bind(note)
    .bind(&orig_category_id)
    .bind(&input.original_entry_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&refund_id)
    .bind(&user_acc)
    .bind(refund_amount)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(&refund_id)
    .bind(&clearing_acc)
    .bind(-refund_amount)
    .execute(&mut *tx)
    .await?;

    record_audit(
        &mut tx,
        "finance.refund_created",
        "journal_entry",
        &refund_id,
        serde_json::json!({ "originalEntryId": input.original_entry_id, "amountMinor": refund_amount }),
    )
    .await?;

    tx.commit().await?;
    get_journal_entry(pool, &refund_id).await
}

pub async fn reverse_entry(
    pool: &SqlitePool,
    input: ReverseEntryInput,
) -> AppResult<JournalEntryDto> {
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;
    let mut tx = pool.begin().await?;

    let orig = sqlx::query("SELECT kind, status, category_id FROM journal_entries WHERE id = ?")
        .bind(&input.entry_id)
        .fetch_optional(&mut *tx)
        .await?;
    let Some(orig) = orig else {
        return Err(AppError::NotFound("原分录不存在".to_string()));
    };

    let orig_kind: String = orig.try_get("kind")?;
    let orig_status: String = orig.try_get("status")?;
    let orig_category_id: Option<String> = orig.try_get("category_id")?;

    if orig_status != "posted" {
        return Err(AppError::Conflict("仅已过账分录支持冲正".to_string()));
    }
    if orig_kind == "reversal" {
        return Err(AppError::Conflict("冲正分录不可再次冲正".to_string()));
    }

    let already_reversed: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM journal_entries WHERE reversal_of = ? AND kind = 'reversal' AND status = 'posted'",
    )
    .bind(&input.entry_id)
    .fetch_optional(&mut *tx)
    .await?;
    if already_reversed.is_some() {
        return Err(AppError::Conflict("该分录已被冲正".to_string()));
    }

    let orig_postings =
        sqlx::query("SELECT account_id, amount_minor FROM postings WHERE entry_id = ?")
            .bind(&input.entry_id)
            .fetch_all(&mut *tx)
            .await?;

    let rev_id = Uuid::new_v4().to_string();
    let note = input
        .note
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("分录冲正");

    sqlx::query(
        "INSERT INTO journal_entries (id, kind, occurred_on, note, category_id, status, reversal_of) VALUES (?, 'reversal', ?, ?, ?, 'posted', ?)",
    )
    .bind(&rev_id)
    .bind(&occurred_on)
    .bind(note)
    .bind(&orig_category_id)
    .bind(&input.entry_id)
    .execute(&mut *tx)
    .await?;

    for p in orig_postings {
        let acc_id: String = p.try_get("account_id")?;
        let amt: i64 = p.try_get("amount_minor")?;
        sqlx::query(
            "INSERT INTO postings (id, entry_id, account_id, amount_minor) VALUES (?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&rev_id)
        .bind(acc_id)
        .bind(-amt)
        .execute(&mut *tx)
        .await?;
    }

    record_audit(
        &mut tx,
        "finance.entry_reversed",
        "journal_entry",
        &rev_id,
        serde_json::json!({ "originalEntryId": input.entry_id }),
    )
    .await?;

    tx.commit().await?;
    get_journal_entry(pool, &rev_id).await
}

pub async fn list_journal_entries(
    pool: &SqlitePool,
    filter: LedgerFilterInput,
) -> AppResult<Vec<JournalEntryDto>> {
    let limit = filter.limit.unwrap_or(200).clamp(1, 1000);
    let offset = filter.offset.unwrap_or(0).max(0);
    let query_like = filter
        .query
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query(
        r#"
        SELECT
            j.id, j.kind, j.occurred_on, j.note, j.category_id, c.name AS category_name,
            j.status, j.source_key, j.reversal_of, j.created_at
        FROM journal_entries j
        LEFT JOIN categories c ON c.id = j.category_id
        WHERE (?1 IS NULL OR j.occurred_on >= ?1)
          AND (?2 IS NULL OR j.occurred_on <= ?2)
          AND (?3 IS NULL OR j.category_id = ?3)
          AND (?4 IS NULL OR j.kind = ?4)
          AND (?5 IS NULL OR EXISTS (
                SELECT 1 FROM postings p WHERE p.entry_id = j.id AND p.account_id = ?5
          ))
          AND (?6 IS NULL OR COALESCE(j.note, '') LIKE ?6 OR COALESCE(c.name, '') LIKE ?6)
        ORDER BY j.occurred_on DESC, j.created_at DESC
        LIMIT ?7 OFFSET ?8
        "#,
    )
    .bind(&filter.start_date)
    .bind(&filter.end_date)
    .bind(&filter.category_id)
    .bind(&filter.kind)
    .bind(&filter.account_id)
    .bind(&query_like)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    let mut result = Vec::with_capacity(rows.len());
    for row in rows {
        let entry_id: String = row.try_get("id")?;
        let postings = sqlx::query(
            r#"
            SELECT p.account_id, a.name, a.currency, a.is_system, p.amount_minor
            FROM postings p
            JOIN accounts a ON a.id = p.account_id
            WHERE p.entry_id = ?
            ORDER BY p.amount_minor ASC
            "#,
        )
        .bind(&entry_id)
        .fetch_all(pool)
        .await?;

        let mut user_legs: Vec<(String, String, String, i64)> = Vec::new();
        let mut fallback_currency = String::from("CNY");
        for p in postings {
            let is_sys: i64 = p.try_get("is_system")?;
            let cur: String = p.try_get("currency")?;
            fallback_currency = cur.clone();
            if is_sys == 0 {
                user_legs.push((
                    p.try_get("account_id")?,
                    p.try_get("name")?,
                    cur,
                    p.try_get("amount_minor")?,
                ));
            }
        }

        let (account_id, account_name, currency, amount_minor, counterparty_id, counterparty_name) =
            if user_legs.len() >= 2 {
                // Transfer or 2-leg entry: first leg is negative (source), second leg is positive (dest)
                let src = &user_legs[0];
                let dst = &user_legs[1];
                (
                    src.0.clone(),
                    src.1.clone(),
                    src.2.clone(),
                    dst.3.abs(),
                    Some(dst.0.clone()),
                    Some(dst.1.clone()),
                )
            } else if let Some(leg) = user_legs.first() {
                (
                    leg.0.clone(),
                    leg.1.clone(),
                    leg.2.clone(),
                    leg.3,
                    None,
                    None,
                )
            } else {
                (
                    String::new(),
                    String::new(),
                    fallback_currency,
                    0,
                    None,
                    None,
                )
            };

        let tag_rows: Vec<(String,)> = sqlx::query_as(
            "SELECT t.name FROM entry_tags et JOIN tags t ON t.id = et.tag_id WHERE et.entry_id = ? ORDER BY t.name ASC",
        )
        .bind(&entry_id)
        .fetch_all(pool)
        .await?;

        result.push(JournalEntryDto {
            id: entry_id,
            kind: row.try_get("kind")?,
            occurred_on: row.try_get("occurred_on")?,
            note: row.try_get("note")?,
            category_id: row.try_get("category_id")?,
            category_name: row.try_get("category_name")?,
            status: row.try_get("status")?,
            source_key: row.try_get("source_key")?,
            reversal_of: row.try_get("reversal_of")?,
            currency,
            amount_minor,
            account_id,
            account_name,
            counterparty_account_id: counterparty_id,
            counterparty_account_name: counterparty_name,
            tags: tag_rows.into_iter().map(|t| t.0).collect(),
            created_at: row.try_get("created_at")?,
        });
    }

    Ok(result)
}

pub async fn get_journal_entry(pool: &SqlitePool, id: &str) -> AppResult<JournalEntryDto> {
    let list = list_journal_entries(
        pool,
        LedgerFilterInput {
            limit: Some(1000),
            ..Default::default()
        },
    )
    .await?;
    list.into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| AppError::NotFound(format!("未找到分录: {id}")))
}

pub async fn get_monthly_summary(
    pool: &SqlitePool,
    year_month: &str,
    currency: &str,
) -> AppResult<MonthlyFinanceSummaryDto> {
    let ym = year_month.trim();
    if ym.len() != 7 || ym.as_bytes().get(4) != Some(&b'-') {
        return Err(AppError::validation("yearMonth", "月份格式必须为 YYYY-MM"));
    }
    let cur = currency.trim().to_uppercase();
    let prefix = format!("{ym}-%");
    let sys_income_id = format!("sys_income_{cur}");
    let sys_expense_id = format!("sys_expense_{cur}");

    // sys_income receives negative postings on income (+expense/reversal negates appropriately)
    let income_row: (i64,) = sqlx::query_as(
        r#"
        SELECT COALESCE(-SUM(p.amount_minor), 0)
        FROM postings p
        JOIN journal_entries j ON j.id = p.entry_id
        WHERE p.account_id = ? AND j.status = 'posted' AND j.occurred_on LIKE ?
        "#,
    )
    .bind(&sys_income_id)
    .bind(&prefix)
    .fetch_one(pool)
    .await?;

    // sys_expense receives positive postings on expense, negative on refund/reversal
    let expense_row: (i64,) = sqlx::query_as(
        r#"
        SELECT COALESCE(SUM(p.amount_minor), 0)
        FROM postings p
        JOIN journal_entries j ON j.id = p.entry_id
        WHERE p.account_id = ? AND j.status = 'posted' AND j.occurred_on LIKE ?
        "#,
    )
    .bind(&sys_expense_id)
    .bind(&prefix)
    .fetch_one(pool)
    .await?;

    let count_row: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM journal_entries WHERE status = 'posted' AND occurred_on LIKE ? AND kind IN ('income', 'expense', 'transfer', 'refund', 'reversal')",
    )
    .bind(&prefix)
    .fetch_one(pool)
    .await?;

    Ok(MonthlyFinanceSummaryDto {
        year_month: ym.to_string(),
        currency: cur,
        income_minor: income_row.0,
        expense_minor: expense_row.0,
        surplus_minor: income_row.0 - expense_row.0,
        entry_count: count_row.0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::CreateAccountInput;
    use crate::modules::accounts::service::{create_account, get_account};
    use tempfile::TempDir;

    #[tokio::test]
    async fn t01_t02_t03_t04_t05_double_entry_invariants() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let bank_a = create_account(
            &pool,
            CreateAccountInput {
                name: "银行A".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 100_000, // 1000.00
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .expect("bank A");

        let bank_b = create_account(
            &pool,
            CreateAccountInput {
                name: "银行B".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .expect("bank B");

        let card = create_account(
            &pool,
            CreateAccountInput {
                name: "信用卡".to_string(),
                kind: AccountKind::Liability,
                subtype: "credit_card".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .expect("card");

        let cat_salary = create_category(
            &pool,
            CreateCategoryInput {
                name: "工资".to_string(),
                kind: CategoryKind::Income,
                parent_id: None,
            },
        )
        .await
        .expect("cat salary");

        let cat_food = create_category(
            &pool,
            CreateCategoryInput {
                name: "餐饮".to_string(),
                kind: CategoryKind::Expense,
                parent_id: None,
            },
        )
        .await
        .expect("cat food");

        // T01: income 200, expense 100 -> balance 1100
        record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Income,
                account_id: bank_a.id.clone(),
                counterparty_account_id: None,
                category_id: Some(cat_salary.id.clone()),
                amount_minor: 20_000,
                occurred_on: "2026-12-02".to_string(),
                note: Some("奖金".to_string()),
                tags: Some(vec!["日常".to_string()]),
                source_key: None,
            },
        )
        .await
        .expect("income");

        let exp = record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Expense,
                account_id: bank_a.id.clone(),
                counterparty_account_id: None,
                category_id: Some(cat_food.id.clone()),
                amount_minor: 10_000,
                occurred_on: "2026-12-03".to_string(),
                note: Some("聚餐".to_string()),
                tags: None,
                source_key: None,
            },
        )
        .await
        .expect("expense");

        assert_eq!(
            get_account(&pool, &bank_a.id).await.unwrap().balance_minor,
            110_000
        );

        // T02: transfer 300 from bank_a to bank_b -> total unchanged, summary income=200, expense=100
        record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Transfer,
                account_id: bank_a.id.clone(),
                counterparty_account_id: Some(bank_b.id.clone()),
                category_id: None,
                amount_minor: 30_000,
                occurred_on: "2026-12-04".to_string(),
                note: Some("内部转账".to_string()),
                tags: None,
                source_key: None,
            },
        )
        .await
        .expect("transfer");

        assert_eq!(
            get_account(&pool, &bank_a.id).await.unwrap().balance_minor,
            80_000
        );
        assert_eq!(
            get_account(&pool, &bank_b.id).await.unwrap().balance_minor,
            30_000
        );

        // T03: credit card expense 200, repayment 200 -> expense counted once, liability returns to 0
        record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Expense,
                account_id: card.id.clone(),
                counterparty_account_id: None,
                category_id: Some(cat_food.id.clone()),
                amount_minor: 20_000,
                occurred_on: "2026-12-05".to_string(),
                note: Some("刷卡消费".to_string()),
                tags: None,
                source_key: None,
            },
        )
        .await
        .expect("card expense");
        assert_eq!(
            get_account(&pool, &card.id).await.unwrap().balance_minor,
            20_000
        );

        record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Transfer,
                account_id: bank_a.id.clone(),
                counterparty_account_id: Some(card.id.clone()),
                category_id: None,
                amount_minor: 20_000,
                occurred_on: "2026-12-06".to_string(),
                note: Some("还信用卡".to_string()),
                tags: None,
                source_key: None,
            },
        )
        .await
        .expect("card repay");
        assert_eq!(get_account(&pool, &card.id).await.unwrap().balance_minor, 0);

        // T04: refund 50 against first expense 100 -> net expense drops by 50 (100+200-50 = 250)
        record_refund(
            &pool,
            RecordRefundInput {
                original_entry_id: exp.id.clone(),
                amount_minor: 5_000,
                occurred_on: "2026-12-07".to_string(),
                note: Some("部分退款".to_string()),
            },
        )
        .await
        .expect("refund");

        let summary = get_monthly_summary(&pool, "2026-12", "CNY")
            .await
            .expect("summary");
        assert_eq!(summary.income_minor, 20_000);
        assert_eq!(summary.expense_minor, 25_000);

        // T05: reject invalid zero/negative amount without partial write
        let bad = record_transaction(
            &pool,
            RecordTransactionInput {
                kind: TransactionKind::Expense,
                account_id: bank_a.id.clone(),
                counterparty_account_id: None,
                category_id: Some(cat_food.id.clone()),
                amount_minor: 0,
                occurred_on: "2026-12-08".to_string(),
                note: None,
                tags: None,
                source_key: None,
            },
        )
        .await;
        assert!(bad.is_err());

        // Verify all posted journal entries balance to 0
        let unbalanced: Vec<(String, i64)> = sqlx::query_as(
            "SELECT entry_id, SUM(amount_minor) AS total FROM postings GROUP BY entry_id HAVING total <> 0",
        )
        .fetch_all(&pool)
        .await
        .expect("balance check");
        assert!(unbalanced.is_empty());
    }
}
