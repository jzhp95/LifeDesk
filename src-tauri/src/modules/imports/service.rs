use std::collections::HashMap;
use std::fs;
use std::io::Cursor;

use calamine::{open_workbook_auto_from_rs, Data, Reader};
use chrono::Utc;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::DataPaths;
use crate::modules::accounts::domain::{validate_date_ymd, AccountKind};
use crate::modules::finance::domain::{
    CategoryKind, CreateCategoryInput, LedgerFilterInput, RecordTransactionInput, TransactionKind,
};
use crate::modules::finance::service::{
    create_category, list_categories, list_journal_entries, record_transaction_in_tx,
};
use crate::modules::imports::domain::{
    ExportResultDto, ImportColumnMapping, ImportCommitResultDto, ImportPreviewDto, ImportRowError,
    ParsedImportRow,
};

const MAX_IMPORT_BYTES: usize = 20 * 1024 * 1024;

pub fn sanitize_csv_text(raw: &str) -> String {
    if let Some(first) = raw.chars().next() {
        if matches!(first, '=' | '+' | '-' | '@' | '\t' | '\r') {
            return format!("'{raw}");
        }
    }
    raw.to_string()
}

pub fn parse_decimal_to_minor_str(raw: &str, currency: &str) -> AppResult<i64> {
    let trimmed = raw.trim().replace(',', "");
    if trimmed.is_empty() {
        return Err(AppError::validation("amount", "金额不能为空"));
    }
    let (neg, unsigned) = if let Some(rest) = trimmed.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = trimmed.strip_prefix('+') {
        (false, rest)
    } else {
        (false, trimmed.as_str())
    };

    let parts: Vec<&str> = unsigned.split('.').collect();
    if parts.len() > 2 || parts[0].is_empty() || !parts[0].bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::validation("amount", "金额格式无效"));
    }

    let frac = if parts.len() == 2 { parts[1] } else { "" };
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return Err(AppError::validation("amount", "金额小数格式无效"));
    }

    let digits = if matches!(currency.to_uppercase().as_str(), "JPY" | "KRW") {
        0
    } else {
        2
    };

    if frac.len() > digits {
        return Err(AppError::validation(
            "amount",
            format!("{currency} 最多支持 {digits} 位小数"),
        ));
    }

    let combined = if digits == 0 {
        parts[0].to_string()
    } else {
        format!("{}{:0<width$}", parts[0], frac, width = digits)
    };

    let abs_val: i64 = combined
        .parse()
        .map_err(|_| AppError::validation("amount", "金额超出整数范围"))?;
    Ok(if neg { -abs_val } else { abs_val })
}

fn read_table_from_bytes(
    file_name: &str,
    bytes: &[u8],
) -> AppResult<(Vec<String>, Vec<Vec<String>>)> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(AppError::validation("file", "导入文件大小不能超过 20 MB"));
    }

    let lower = file_name.to_lowercase();
    if lower.ends_with(".csv") {
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_reader(Cursor::new(bytes));
        let headers = rdr
            .headers()
            .map_err(|e| AppError::validation("file", format!("解析 CSV 表头失败: {e}")))?
            .iter()
            .map(|s| s.trim().to_string())
            .collect::<Vec<_>>();

        let mut rows = Vec::new();
        for rec in rdr.records() {
            let record =
                rec.map_err(|e| AppError::validation("file", format!("解析 CSV 行失败: {e}")))?;
            rows.push(record.iter().map(|s| s.trim().to_string()).collect());
        }
        return Ok((headers, rows));
    }

    if lower.ends_with(".xlsx") || lower.ends_with(".xls") {
        let mut workbook = open_workbook_auto_from_rs(Cursor::new(bytes))
            .map_err(|e| AppError::validation("file", format!("读取表格失败: {e}")))?;
        let sheet_name = workbook
            .sheet_names()
            .first()
            .cloned()
            .ok_or_else(|| AppError::validation("file", "表格中未找到工作表"))?;
        let range = workbook
            .worksheet_range(&sheet_name)
            .map_err(|e| AppError::validation("file", format!("读取工作表失败: {e}")))?;

        let mut iter = range.rows();
        let Some(header_row) = iter.next() else {
            return Ok((Vec::new(), Vec::new()));
        };
        let headers = header_row.iter().map(cell_to_string).collect::<Vec<_>>();
        let rows = iter
            .map(|r| r.iter().map(cell_to_string).collect::<Vec<_>>())
            .collect::<Vec<_>>();
        return Ok((headers, rows));
    }

    Err(AppError::validation("file", "仅支持 CSV 或 XLSX/XLS 文件"))
}

fn cell_to_string(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(s) => s.trim().to_string(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => format!("{f}"),
        Data::Bool(b) => b.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.trim().to_string(),
        Data::Error(e) => format!("{e:?}"),
    }
}

fn compute_source_key(
    account_id: &str,
    occurred_on: &str,
    kind: &str,
    amount_minor: i64,
    note: &str,
    occurrence_idx: usize,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!(
        "imp|{account_id}|{occurred_on}|{kind}|{amount_minor}|{note}|{occurrence_idx}"
    ));
    format!("imp_{}", hex::encode(hasher.finalize()))
}

pub fn preview_import(
    file_name: &str,
    bytes: &[u8],
    account_id: &str,
    currency: &str,
    mapping: &ImportColumnMapping,
) -> AppResult<ImportPreviewDto> {
    let (headers, raw_rows) = read_table_from_bytes(file_name, bytes)?;
    let mut valid_rows = Vec::new();
    let mut error_rows = Vec::new();
    let mut occurrence_counts: HashMap<String, usize> = HashMap::new();

    for (idx, cols) in raw_rows.iter().enumerate() {
        let row_number = idx + 2; // 1-based + header row
        let date_raw = cols.get(mapping.date_col).map(String::as_str).unwrap_or("");
        let kind_raw = cols.get(mapping.kind_col).map(String::as_str).unwrap_or("");
        let amt_raw = cols
            .get(mapping.amount_col)
            .map(String::as_str)
            .unwrap_or("");
        let cat_raw = mapping
            .category_col
            .and_then(|c| cols.get(c))
            .map(String::as_str)
            .unwrap_or("")
            .trim();
        let note_raw = mapping
            .note_col
            .and_then(|c| cols.get(c))
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string);

        let occurred_on = match validate_date_ymd(date_raw, "date") {
            Ok(d) => d,
            Err(e) => {
                error_rows.push(ImportRowError {
                    row_number,
                    field: "date".to_string(),
                    message: e.to_ipc().message,
                });
                continue;
            }
        };

        let kind = match kind_raw.trim().to_lowercase().as_str() {
            "income" | "收入" => "income".to_string(),
            "expense" | "支出" => "expense".to_string(),
            _ => {
                error_rows.push(ImportRowError {
                    row_number,
                    field: "kind".to_string(),
                    message: "类型必须为 income/收入 或 expense/支出".to_string(),
                });
                continue;
            }
        };

        let amount_minor = match parse_decimal_to_minor_str(amt_raw, currency) {
            Ok(v) if v > 0 => v,
            Ok(_) => {
                error_rows.push(ImportRowError {
                    row_number,
                    field: "amount".to_string(),
                    message: "导入金额必须大于 0".to_string(),
                });
                continue;
            }
            Err(e) => {
                error_rows.push(ImportRowError {
                    row_number,
                    field: "amount".to_string(),
                    message: e.to_ipc().message,
                });
                continue;
            }
        };

        let category_name = if cat_raw.is_empty() {
            "其他".to_string()
        } else {
            cat_raw.to_string()
        };

        let sig = format!(
            "{account_id}|{occurred_on}|{kind}|{amount_minor}|{}",
            note_raw.as_deref().unwrap_or("")
        );
        let occ = occurrence_counts.entry(sig).or_insert(0);
        *occ += 1;

        let source_key = compute_source_key(
            account_id,
            &occurred_on,
            &kind,
            amount_minor,
            note_raw.as_deref().unwrap_or(""),
            *occ,
        );

        valid_rows.push(ParsedImportRow {
            row_number,
            occurred_on,
            kind,
            amount_minor,
            category_name,
            note: note_raw,
            source_key,
        });
    }

    Ok(ImportPreviewDto {
        headers,
        total_rows: raw_rows.len(),
        valid_rows,
        error_rows,
    })
}

pub async fn commit_import_rows(
    pool: &SqlitePool,
    account_id: &str,
    rows: Vec<ParsedImportRow>,
) -> AppResult<ImportCommitResultDto> {
    if rows.is_empty() {
        return Ok(ImportCommitResultDto {
            inserted_count: 0,
            skipped_count: 0,
        });
    }

    // Ensure target account is valid before starting batch
    let acc_row: Option<(String,)> =
        sqlx::query_as("SELECT kind FROM accounts WHERE id = ? AND is_system = 0")
            .bind(account_id)
            .fetch_optional(pool)
            .await?;
    let Some((acc_kind,)) = acc_row else {
        return Err(AppError::validation("accountId", "目标账户不存在"));
    };
    let parsed_kind = AccountKind::parse(&acc_kind)?;
    if !matches!(parsed_kind, AccountKind::Asset | AccountKind::Liability) {
        return Err(AppError::validation(
            "accountId",
            "仅资产或负债账户支持导入",
        ));
    }

    let existing_cats = list_categories(pool, false).await?;
    let mut cat_map: HashMap<(String, String), String> = existing_cats
        .into_iter()
        .map(|c| ((c.kind.as_str().to_string(), c.name), c.id))
        .collect();

    // Pre-create missing categories before batch transaction or inside? Better inside single tx if possible,
    // here we create any missing categories first or lookup; let's create inside tx using a helper?
    // Since create_category takes &SqlitePool, we can ensure categories first or resolve inside tx.
    for row in &rows {
        let key = (row.kind.clone(), row.category_name.clone());
        if let std::collections::hash_map::Entry::Vacant(e) = cat_map.entry(key) {
            let ck = CategoryKind::parse(&row.kind)?;
            let created = create_category(
                pool,
                CreateCategoryInput {
                    name: row.category_name.clone(),
                    kind: ck,
                    parent_id: None,
                },
            )
            .await?;
            e.insert(created.id);
        }
    }

    let mut tx = pool.begin().await?;
    let mut inserted_count = 0usize;
    let mut skipped_count = 0usize;

    for row in rows {
        let dup: Option<(String,)> =
            sqlx::query_as("SELECT id FROM journal_entries WHERE source_key = ?")
                .bind(&row.source_key)
                .fetch_optional(&mut *tx)
                .await?;
        if dup.is_some() {
            skipped_count += 1;
            continue;
        }

        let tx_kind = match row.kind.as_str() {
            "income" => TransactionKind::Income,
            "expense" => TransactionKind::Expense,
            _ => return Err(AppError::validation("kind", "无效的导入交易类型")),
        };
        let cat_id = cat_map
            .get(&(row.kind.clone(), row.category_name.clone()))
            .cloned();

        record_transaction_in_tx(
            &mut tx,
            RecordTransactionInput {
                kind: tx_kind,
                account_id: account_id.to_string(),
                counterparty_account_id: None,
                category_id: cat_id,
                amount_minor: row.amount_minor,
                occurred_on: row.occurred_on,
                note: row.note,
                tags: Some(vec!["导入".to_string()]),
                source_key: Some(row.source_key),
            },
        )
        .await?;

        inserted_count += 1;
    }

    tx.commit().await?;

    Ok(ImportCommitResultDto {
        inserted_count,
        skipped_count,
    })
}

pub async fn export_ledger_csv(
    pool: &SqlitePool,
    paths: &DataPaths,
    filter: LedgerFilterInput,
) -> AppResult<ExportResultDto> {
    let entries = list_journal_entries(pool, filter).await?;
    let stamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let file_name = format!("ledger-{stamp}.csv");
    let out_path = DataPaths::resolve_safe_child(&paths.exports_dir, &file_name)?;

    let mut wtr = csv::Writer::from_path(&out_path)
        .map_err(|e| AppError::Backup(format!("创建 CSV 导出文件失败: {e}")))?;

    wtr.write_record([
        "id",
        "occurred_on",
        "kind",
        "account_name",
        "counterparty_account_name",
        "category_name",
        "currency",
        "amount_minor",
        "note",
        "tags",
    ])
    .map_err(|e| AppError::Backup(format!("写入 CSV 表头失败: {e}")))?;

    for e in &entries {
        wtr.write_record([
            e.id.as_str(),
            e.occurred_on.as_str(),
            e.kind.as_str(),
            &sanitize_csv_text(&e.account_name),
            &sanitize_csv_text(e.counterparty_account_name.as_deref().unwrap_or("")),
            &sanitize_csv_text(e.category_name.as_deref().unwrap_or("")),
            e.currency.as_str(),
            &e.amount_minor.to_string(),
            &sanitize_csv_text(e.note.as_deref().unwrap_or("")),
            &sanitize_csv_text(&e.tags.join(";")),
        ])
        .map_err(|err| AppError::Backup(format!("写入 CSV 行失败: {err}")))?;
    }

    wtr.flush()
        .map_err(|e| AppError::Backup(format!("刷新 CSV 文件失败: {e}")))?;

    Ok(ExportResultDto {
        file_path: out_path.to_string_lossy().to_string(),
        record_count: entries.len(),
    })
}

pub async fn export_ledger_json(
    pool: &SqlitePool,
    paths: &DataPaths,
    filter: LedgerFilterInput,
) -> AppResult<ExportResultDto> {
    let entries = list_journal_entries(pool, filter).await?;
    let stamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let file_name = format!("ledger-{stamp}.json");
    let out_path = DataPaths::resolve_safe_child(&paths.exports_dir, &file_name)?;

    let payload = serde_json::json!({
        "schemaVersion": 1,
        "exportedAt": Utc::now().to_rfc3339(),
        "recordCount": entries.len(),
        "entries": entries,
    });
    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| AppError::Backup(format!("序列化 JSON 失败: {e}")))?;
    fs::write(&out_path, json)?;

    Ok(ExportResultDto {
        file_path: out_path.to_string_lossy().to_string(),
        record_count: entries.len(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::CreateAccountInput;
    use crate::modules::accounts::service::create_account;
    use tempfile::TempDir;

    #[tokio::test]
    async fn t06_import_preview_locates_errors_commits_idempotently_and_sanitizes_csv() {
        let tmp = TempDir::new().expect("tempdir");
        let paths = DataPaths::from_root(tmp.path().to_path_buf()).expect("paths");
        let pool = open_sqlite_pool(&paths.db_file).await.expect("open db");

        let acc = create_account(
            &pool,
            CreateAccountInput {
                name: "导入银行卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        let csv_data = "date,kind,amount,category,note\n2026-12-01,expense,120.50,餐饮,=CMD()\n2026-99-99,expense,10,餐饮,bad date\n2026-12-02,income,500,工资,奖金\n";
        let mapping = ImportColumnMapping {
            date_col: 0,
            kind_col: 1,
            amount_col: 2,
            category_col: Some(3),
            note_col: Some(4),
        };

        let preview = preview_import("test.csv", csv_data.as_bytes(), &acc.id, "CNY", &mapping)
            .expect("preview");
        assert_eq!(preview.total_rows, 3);
        assert_eq!(preview.valid_rows.len(), 2);
        assert_eq!(preview.error_rows.len(), 1);
        assert_eq!(preview.error_rows[0].row_number, 3);

        // First commit inserts 2 rows
        let res1 = commit_import_rows(&pool, &acc.id, preview.valid_rows.clone())
            .await
            .expect("commit 1");
        assert_eq!(res1.inserted_count, 2);
        assert_eq!(res1.skipped_count, 0);

        // Second commit with same rows skips both idempotently (T06)
        let res2 = commit_import_rows(&pool, &acc.id, preview.valid_rows)
            .await
            .expect("commit 2");
        assert_eq!(res2.inserted_count, 0);
        assert_eq!(res2.skipped_count, 2);

        // Export CSV and verify formula injection protection on `=CMD()`
        let exported = export_ledger_csv(&pool, &paths, LedgerFilterInput::default())
            .await
            .expect("export csv");
        let csv_content = fs::read_to_string(&exported.file_path).expect("read exported");
        assert!(csv_content.contains("'=CMD()"));
        assert!(!csv_content.contains(",=CMD()"));
    }
}
