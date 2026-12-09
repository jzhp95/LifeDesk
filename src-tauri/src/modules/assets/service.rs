use std::collections::{HashMap, HashSet};
use std::str::FromStr;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_currency, validate_date_ymd, AccountKind};
use crate::modules::accounts::service::list_accounts;
use crate::modules::assets::domain::{
    AssetDto, CreateAssetInput, ExchangeRateDto, NetWorthSnapshotDto, RecordValuationInput,
    UpsertExchangeRateInput,
};
use crate::modules::investments::domain::parse_decimal;
use crate::modules::investments::service::compute_holdings;

pub async fn create_asset(pool: &SqlitePool, input: CreateAssetInput) -> AppResult<AssetDto> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("name", "资产名称不能为空"));
    }
    if !matches!(
        input.kind.as_str(),
        "property" | "vehicle" | "collectible" | "other"
    ) {
        return Err(AppError::validation("kind", "无效的资产类型"));
    }
    let currency = validate_currency(&input.currency)?;

    let id = Uuid::new_v4().to_string();
    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO assets (id, name, kind, currency, linked_account_id) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&input.kind)
    .bind(&currency)
    .bind(&input.linked_account_id)
    .execute(&mut *tx)
    .await?;

    if let (Some(val), Some(ref d)) = (input.initial_valuation_minor, input.valued_on) {
        if val < 0 {
            return Err(AppError::validation(
                "initialValuationMinor",
                "估值不能为负数",
            ));
        }
        let valued_on = validate_date_ymd(d, "valuedOn")?;
        sqlx::query(
            "INSERT INTO valuations (asset_id, valued_on, amount_minor, source) VALUES (?, ?, ?, 'manual')",
        )
        .bind(&id)
        .bind(&valued_on)
        .bind(val)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    list_assets(pool, true)
        .await?
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| AppError::NotFound("创建资产后读取失败".to_string()))
}

pub async fn list_assets(pool: &SqlitePool, include_archived: bool) -> AppResult<Vec<AssetDto>> {
    let rows = sqlx::query(
        r#"
        SELECT a.id, a.name, a.kind, a.currency, a.linked_account_id, a.archived_at, a.created_at,
               v.amount_minor AS latest_val, v.valued_on AS latest_valued_on
        FROM assets a
        LEFT JOIN valuations v ON v.asset_id = a.id
          AND v.valued_on = (SELECT MAX(v2.valued_on) FROM valuations v2 WHERE v2.asset_id = a.id)
        WHERE (?1 = 1 OR a.archived_at IS NULL)
        ORDER BY a.created_at ASC
        "#,
    )
    .bind(if include_archived { 1 } else { 0 })
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(AssetDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            kind: row.try_get("kind")?,
            currency: row.try_get("currency")?,
            linked_account_id: row.try_get("linked_account_id")?,
            archived_at: row.try_get("archived_at")?,
            latest_valuation_minor: row.try_get("latest_val")?,
            latest_valued_on: row.try_get("latest_valued_on")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn record_valuation(pool: &SqlitePool, input: RecordValuationInput) -> AppResult<()> {
    let valued_on = validate_date_ymd(&input.valued_on, "valuedOn")?;
    if input.amount_minor < 0 {
        return Err(AppError::validation("amountMinor", "估值不能为负数"));
    }
    let source = input
        .source
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("manual");

    sqlx::query(
        r#"
        INSERT INTO valuations (asset_id, valued_on, amount_minor, source)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(asset_id, valued_on)
        DO UPDATE SET amount_minor = excluded.amount_minor, source = excluded.source
        "#,
    )
    .bind(&input.asset_id)
    .bind(&valued_on)
    .bind(input.amount_minor)
    .bind(source)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn upsert_exchange_rate(
    pool: &SqlitePool,
    input: UpsertExchangeRateInput,
) -> AppResult<()> {
    let base = validate_currency(&input.base_currency)?;
    let quote = validate_currency(&input.quote_currency)?;
    let quoted_on = validate_date_ymd(&input.quoted_on, "quotedOn")?;
    let rate = parse_decimal(&input.rate_decimal, "rateDecimal")?;
    if rate <= Decimal::ZERO {
        return Err(AppError::validation("rateDecimal", "汇率必须大于 0"));
    }

    sqlx::query(
        r#"
        INSERT INTO exchange_rates (base_currency, quote_currency, quoted_on, rate_decimal, source)
        VALUES (?, ?, ?, ?, ?)
        ON CONFLICT(base_currency, quote_currency, quoted_on)
        DO UPDATE SET rate_decimal = excluded.rate_decimal, source = excluded.source
        "#,
    )
    .bind(&base)
    .bind(&quote)
    .bind(&quoted_on)
    .bind(rate.normalize().to_string())
    .bind(input.source.unwrap_or_else(|| "manual".to_string()))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_exchange_rates(pool: &SqlitePool) -> AppResult<Vec<ExchangeRateDto>> {
    let rows = sqlx::query(
        "SELECT base_currency, quote_currency, quoted_on, rate_decimal, source FROM exchange_rates ORDER BY quoted_on DESC",
    )
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(ExchangeRateDto {
            base_currency: row.try_get("base_currency")?,
            quote_currency: row.try_get("quote_currency")?,
            quoted_on: row.try_get("quoted_on")?,
            rate_decimal: row.try_get("rate_decimal")?,
            source: row.try_get("source")?,
        });
    }
    Ok(out)
}

pub async fn generate_net_worth_snapshot(
    pool: &SqlitePool,
    valued_on: &str,
    base_currency: &str,
) -> AppResult<NetWorthSnapshotDto> {
    let date = validate_date_ymd(valued_on, "valuedOn")?;
    let target_cur = validate_currency(base_currency)?;

    let rates = list_exchange_rates(pool).await?;
    let mut rate_map: HashMap<String, Decimal> = HashMap::new();
    rate_map.insert(target_cur.clone(), Decimal::ONE);
    for r in rates {
        if r.quote_currency == target_cur && !rate_map.contains_key(&r.base_currency) {
            if let Ok(d) = Decimal::from_str(&r.rate_decimal) {
                rate_map.insert(r.base_currency, d);
            }
        }
    }

    let mut excluded_currencies: HashSet<String> = HashSet::new();
    let mut missing_valuations: Vec<String> = Vec::new();
    let mut missing_quotes: Vec<String> = Vec::new();

    let convert = |minor: i64, cur: &str, excluded: &mut HashSet<String>| -> Option<i64> {
        if let Some(rate) = rate_map.get(cur) {
            let converted = (Decimal::from(minor) * *rate).round().to_i64().unwrap_or(0);
            Some(converted)
        } else {
            excluded.insert(cur.to_string());
            None
        }
    };

    let assets_list = list_assets(pool, false).await?;
    let linked_account_ids: HashSet<String> = assets_list
        .iter()
        .filter_map(|a| a.linked_account_id.clone())
        .collect();

    let mut total_assets: i64 = 0;
    let mut total_liabilities: i64 = 0;

    // 1. Account balances (skip linked accounts so assets & accounts aren't double-counted)
    let accounts = list_accounts(pool, false, false).await?;
    for acc in accounts {
        if linked_account_ids.contains(&acc.id) {
            continue;
        }
        if matches!(acc.kind, AccountKind::Asset) {
            if let Some(v) = convert(acc.balance_minor, &acc.currency, &mut excluded_currencies) {
                total_assets += v;
            }
        } else if matches!(acc.kind, AccountKind::Liability) {
            if let Some(v) = convert(acc.balance_minor, &acc.currency, &mut excluded_currencies) {
                total_liabilities += v;
            }
        }
    }

    // 2. Physical / registered assets latest valuations
    for ast in assets_list {
        match ast.latest_valuation_minor {
            Some(val) => {
                if let Some(v) = convert(val, &ast.currency, &mut excluded_currencies) {
                    total_assets += v;
                }
            }
            None => missing_valuations.push(ast.name),
        }
    }

    // 3. Investment holdings market values (explicitly disclose missing quotes)
    let holdings = compute_holdings(pool).await?;
    for h in holdings {
        if let Some(mv) = h.market_value_minor {
            if let Some(v) = convert(mv, &h.currency, &mut excluded_currencies) {
                total_assets += v;
            }
        } else if h.quote_missing {
            missing_quotes.push(h.instrument_name);
        }
    }

    let net_worth = total_assets - total_liabilities;
    let mut excluded_vec: Vec<String> = excluded_currencies.into_iter().collect();
    excluded_vec.sort();
    let coverage_json = serde_json::json!({
        "excludedCurrencies": excluded_vec,
        "missingValuations": missing_valuations,
        "missingQuotes": missing_quotes,
    })
    .to_string();

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO net_worth_snapshots (id, valued_on, base_currency, assets_minor, liabilities_minor, net_worth_minor, coverage_json)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(valued_on, base_currency)
        DO UPDATE SET assets_minor = excluded.assets_minor, liabilities_minor = excluded.liabilities_minor, net_worth_minor = excluded.net_worth_minor, coverage_json = excluded.coverage_json
        "#,
    )
    .bind(&id)
    .bind(&date)
    .bind(&target_cur)
    .bind(total_assets)
    .bind(total_liabilities)
    .bind(net_worth)
    .bind(&coverage_json)
    .execute(pool)
    .await?;

    list_net_worth_snapshots(pool)
        .await?
        .into_iter()
        .find(|s| s.valued_on == date && s.base_currency == target_cur)
        .ok_or_else(|| AppError::NotFound("保存净资产快照后读取失败".to_string()))
}

pub async fn list_net_worth_snapshots(pool: &SqlitePool) -> AppResult<Vec<NetWorthSnapshotDto>> {
    let rows = sqlx::query(
        "SELECT id, valued_on, base_currency, assets_minor, liabilities_minor, net_worth_minor, coverage_json, created_at FROM net_worth_snapshots ORDER BY valued_on DESC",
    )
    .fetch_all(pool)
    .await?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(NetWorthSnapshotDto {
            id: row.try_get("id")?,
            valued_on: row.try_get("valued_on")?,
            base_currency: row.try_get("base_currency")?,
            assets_minor: row.try_get("assets_minor")?,
            liabilities_minor: row.try_get("liabilities_minor")?,
            net_worth_minor: row.try_get("net_worth_minor")?,
            coverage_json: row.try_get("coverage_json")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::accounts::domain::CreateAccountInput;
    use crate::modules::accounts::service::create_account;
    use tempfile::TempDir;

    #[tokio::test]
    async fn t11_snapshot_deduplicates_linked_accounts_and_discloses_missing_fx() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let cny_acc = create_account(
            &pool,
            CreateAccountInput {
                name: "CNY 储蓄卡".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 100_000,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        create_account(
            &pool,
            CreateAccountInput {
                name: "USD 账户".to_string(),
                kind: AccountKind::Asset,
                subtype: "bank".to_string(),
                currency: "USD".to_string(),
                opening_balance_minor: 50_000,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

        // Linked asset replaces linked account balance to avoid double count
        create_asset(
            &pool,
            CreateAssetInput {
                name: "关联资产".to_string(),
                kind: "other".to_string(),
                currency: "CNY".to_string(),
                linked_account_id: Some(cny_acc.id),
                initial_valuation_minor: Some(120_000),
                valued_on: Some("2026-12-08".to_string()),
            },
        )
        .await
        .unwrap();

        let snap = generate_net_worth_snapshot(&pool, "2026-12-08", "CNY")
            .await
            .unwrap();
        assert_eq!(snap.assets_minor, 120_000);
        assert!(snap.coverage_json.contains("USD"));
    }
}
