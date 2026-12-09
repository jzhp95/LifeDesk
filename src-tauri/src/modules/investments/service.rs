use std::collections::HashMap;
use std::str::FromStr;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_currency, validate_date_ymd};
use crate::modules::investments::domain::{
    parse_decimal, CreateInstrumentInput, CreateInvestmentPlanInput, HoldingDto, InstrumentDto,
    InvestmentPlanDto, RecordTradeInput, TradeDto, UpsertQuoteInput,
};

pub async fn create_instrument(
    pool: &SqlitePool,
    input: CreateInstrumentInput,
) -> AppResult<InstrumentDto> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("name", "标的名称不能为空"));
    }
    if !matches!(
        input.kind.as_str(),
        "fund" | "stock" | "etf" | "bond" | "other"
    ) {
        return Err(AppError::validation("kind", "无效的标的类型"));
    }
    let currency = validate_currency(&input.currency)?;
    let code = input
        .code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO instruments (id, code, name, kind, currency) VALUES (?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(&code)
        .bind(&name)
        .bind(&input.kind)
        .bind(&currency)
        .execute(pool)
        .await?;

    list_instruments(pool)
        .await?
        .into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| AppError::NotFound("创建标的后读取失败".to_string()))
}

pub async fn list_instruments(pool: &SqlitePool) -> AppResult<Vec<InstrumentDto>> {
    let rows = sqlx::query(
        r#"
        SELECT i.id, i.code, i.name, i.kind, i.currency,
               q.price_decimal AS latest_price, q.quoted_on AS latest_quoted_on
        FROM instruments i
        LEFT JOIN quotes q ON q.instrument_id = i.id
          AND q.quoted_on = (SELECT MAX(q2.quoted_on) FROM quotes q2 WHERE q2.instrument_id = i.id)
        GROUP BY i.id
        ORDER BY i.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(InstrumentDto {
            id: row.try_get("id")?,
            code: row.try_get("code")?,
            name: row.try_get("name")?,
            kind: row.try_get("kind")?,
            currency: row.try_get("currency")?,
            latest_price_decimal: row.try_get("latest_price")?,
            latest_quoted_on: row.try_get("latest_quoted_on")?,
        });
    }
    Ok(out)
}

pub async fn upsert_quote(pool: &SqlitePool, input: UpsertQuoteInput) -> AppResult<()> {
    let quoted_on = validate_date_ymd(&input.quoted_on, "quotedOn")?;
    let price = parse_decimal(&input.price_decimal, "priceDecimal")?;
    if price <= Decimal::ZERO {
        return Err(AppError::validation("priceDecimal", "行情价格必须大于 0"));
    }
    let source = if input.source.trim().is_empty() {
        "manual"
    } else {
        input.source.trim()
    };

    sqlx::query(
        r#"
        INSERT INTO quotes (instrument_id, quoted_on, source, price_decimal)
        VALUES (?, ?, ?, ?)
        ON CONFLICT(instrument_id, quoted_on, source)
        DO UPDATE SET price_decimal = excluded.price_decimal, fetched_at = CURRENT_TIMESTAMP
        "#,
    )
    .bind(&input.instrument_id)
    .bind(&quoted_on)
    .bind(source)
    .bind(price.normalize().to_string())
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn record_trade(pool: &SqlitePool, input: RecordTradeInput) -> AppResult<TradeDto> {
    if !matches!(input.kind.as_str(), "buy" | "sell" | "dividend" | "fee") {
        return Err(AppError::validation("kind", "无效的投资交易类型"));
    }
    let trade_on = validate_date_ymd(&input.trade_on, "tradeOn")?;
    let qty = parse_decimal(&input.quantity_decimal, "quantityDecimal")?;
    let price = parse_decimal(&input.price_decimal, "priceDecimal")?;
    if input.fee_minor < 0 {
        return Err(AppError::validation("feeMinor", "手续费不能为负数"));
    }
    if input.amount_minor < 0 {
        return Err(AppError::validation("amountMinor", "交易金额不能为负数"));
    }

    if matches!(input.kind.as_str(), "buy" | "sell")
        && (qty <= Decimal::ZERO || price <= Decimal::ZERO)
    {
        return Err(AppError::validation(
            "quantityDecimal",
            "买卖份额与单价必须大于 0",
        ));
    }

    // Oversell guard: compute existing quantity before allowing sell
    if input.kind == "sell" {
        let existing_trades = sqlx::query(
            "SELECT kind, quantity_decimal FROM investment_trades WHERE account_id = ? AND instrument_id = ? ORDER BY trade_on ASC, created_at ASC",
        )
        .bind(&input.account_id)
        .bind(&input.instrument_id)
        .fetch_all(pool)
        .await?;

        let mut current_qty = Decimal::ZERO;
        for row in existing_trades {
            let k: String = row.try_get("kind")?;
            let q_str: String = row.try_get("quantity_decimal")?;
            let q = Decimal::from_str(&q_str).unwrap_or(Decimal::ZERO);
            match k.as_str() {
                "buy" => current_qty += q,
                "sell" => current_qty -= q,
                _ => {}
            }
        }

        if qty > current_qty {
            return Err(AppError::validation(
                "quantityDecimal",
                format!("卖出份额 ({qty}) 不能超过当前持仓 ({current_qty})"),
            ));
        }
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        r#"
        INSERT INTO investment_trades (id, account_id, instrument_id, kind, trade_on, quantity_decimal, price_decimal, amount_minor, fee_minor)
        VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(&id)
    .bind(&input.account_id)
    .bind(&input.instrument_id)
    .bind(&input.kind)
    .bind(&trade_on)
    .bind(qty.normalize().to_string())
    .bind(price.normalize().to_string())
    .bind(input.amount_minor)
    .bind(input.fee_minor)
    .execute(pool)
    .await?;

    Ok(TradeDto {
        id,
        account_id: input.account_id,
        instrument_id: input.instrument_id,
        kind: input.kind,
        trade_on,
        quantity_decimal: qty.normalize().to_string(),
        price_decimal: price.normalize().to_string(),
        amount_minor: input.amount_minor,
        fee_minor: input.fee_minor,
    })
}

pub async fn compute_holdings(pool: &SqlitePool) -> AppResult<Vec<HoldingDto>> {
    let rows = sqlx::query(
        r#"
        SELECT t.account_id, a.name AS account_name, t.instrument_id, i.name AS instrument_name,
               i.code, i.currency, t.kind, t.quantity_decimal, t.amount_minor, t.fee_minor
        FROM investment_trades t
        JOIN accounts a ON a.id = t.account_id
        JOIN instruments i ON i.id = t.instrument_id
        ORDER BY t.trade_on ASC, t.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    struct AccState {
        account_name: String,
        instrument_name: String,
        code: Option<String>,
        currency: String,
        qty: Decimal,
        cost_basis_minor: Decimal,
        realized_pnl_minor: i64,
        dividend_minor: i64,
        fee_minor: i64,
    }

    let mut map: HashMap<(String, String), AccState> = HashMap::new();
    for row in rows {
        let acc_id: String = row.try_get("account_id")?;
        let inst_id: String = row.try_get("instrument_id")?;
        let key = (acc_id, inst_id);
        let state = map.entry(key).or_insert(AccState {
            account_name: row.try_get("account_name")?,
            instrument_name: row.try_get("instrument_name")?,
            code: row.try_get("code")?,
            currency: row.try_get("currency")?,
            qty: Decimal::ZERO,
            cost_basis_minor: Decimal::ZERO,
            realized_pnl_minor: 0,
            dividend_minor: 0,
            fee_minor: 0,
        });

        let kind: String = row.try_get("kind")?;
        let qty = Decimal::from_str(&row.try_get::<String, _>("quantity_decimal")?)
            .unwrap_or(Decimal::ZERO);
        let amount_minor: i64 = row.try_get("amount_minor")?;
        let fee_minor: i64 = row.try_get("fee_minor")?;
        state.fee_minor += fee_minor;

        match kind.as_str() {
            "buy" => {
                state.qty += qty;
                state.cost_basis_minor += Decimal::from(amount_minor);
            }
            "sell" => {
                if state.qty > Decimal::ZERO {
                    let avg_cost_minor = state.cost_basis_minor / state.qty;
                    let sold_cost = (avg_cost_minor * qty).round();
                    let sold_cost_i64 = sold_cost.to_i64().unwrap_or(0);
                    state.realized_pnl_minor += amount_minor - sold_cost_i64;
                    state.cost_basis_minor =
                        (state.cost_basis_minor - sold_cost).max(Decimal::ZERO);
                    state.qty = (state.qty - qty).max(Decimal::ZERO);
                }
            }
            "dividend" => {
                state.dividend_minor += amount_minor;
            }
            _ => {}
        }
    }

    let instruments = list_instruments(pool).await?;
    let quote_map: HashMap<String, Option<String>> = instruments
        .into_iter()
        .map(|i| (i.id, i.latest_price_decimal))
        .collect();

    let mut out = Vec::new();
    for ((acc_id, inst_id), st) in map {
        let avg_cost = if st.qty > Decimal::ZERO {
            (st.cost_basis_minor / Decimal::from(100) / st.qty).round_dp(4)
        } else {
            Decimal::ZERO
        };
        let cost_basis_i64 = st.cost_basis_minor.round().to_i64().unwrap_or(0);
        let latest_price_str = quote_map.get(&inst_id).cloned().flatten();
        let (quote_missing, market_value_minor, unrealized_pnl_minor) = if st.qty == Decimal::ZERO {
            (false, Some(0), Some(0))
        } else if let Some(ref p_str) = latest_price_str {
            if let Ok(p) = Decimal::from_str(p_str) {
                let mv = (st.qty * p * Decimal::from(100))
                    .round()
                    .to_i64()
                    .unwrap_or(0);
                (false, Some(mv), Some(mv - cost_basis_i64))
            } else {
                (true, None, None)
            }
        } else {
            (true, None, None)
        };

        out.push(HoldingDto {
            account_id: acc_id,
            account_name: st.account_name,
            instrument_id: inst_id,
            instrument_name: st.instrument_name,
            code: st.code,
            currency: st.currency,
            quantity_decimal: st.qty.normalize().to_string(),
            avg_cost_decimal: avg_cost.normalize().to_string(),
            cost_basis_minor: cost_basis_i64,
            latest_price_decimal: latest_price_str,
            quote_missing,
            market_value_minor,
            unrealized_pnl_minor,
            realized_pnl_minor: st.realized_pnl_minor,
            dividend_minor: st.dividend_minor,
            fee_minor: st.fee_minor,
        });
    }

    Ok(out)
}

pub async fn create_investment_plan(
    pool: &SqlitePool,
    input: CreateInvestmentPlanInput,
) -> AppResult<InvestmentPlanDto> {
    if input.amount_minor <= 0 {
        return Err(AppError::validation("amountMinor", "定投金额必须大于 0"));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO investment_plans (id, account_id, instrument_id, amount_minor, rule_json, active) VALUES (?, ?, ?, ?, ?, 1)",
    )
    .bind(&id)
    .bind(&input.account_id)
    .bind(&input.instrument_id)
    .bind(input.amount_minor)
    .bind(&input.rule_json)
    .execute(pool)
    .await?;

    list_investment_plans(pool)
        .await?
        .into_iter()
        .find(|p| p.id == id)
        .ok_or_else(|| AppError::NotFound("创建定投计划后读取失败".to_string()))
}

pub async fn list_investment_plans(pool: &SqlitePool) -> AppResult<Vec<InvestmentPlanDto>> {
    let rows = sqlx::query(
        "SELECT p.id, p.account_id, p.instrument_id, i.name AS instrument_name, p.amount_minor, p.rule_json, p.active FROM investment_plans p JOIN instruments i ON i.id = p.instrument_id ORDER BY p.created_at DESC",
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let active: i64 = row.try_get("active")?;
        out.push(InvestmentPlanDto {
            id: row.try_get("id")?,
            account_id: row.try_get("account_id")?,
            instrument_id: row.try_get("instrument_id")?,
            instrument_name: row.try_get("instrument_name")?,
            amount_minor: row.try_get("amount_minor")?,
            rule_json: row.try_get("rule_json")?,
            active: active != 0,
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
    use tempfile::TempDir;

    #[tokio::test]
    async fn t05_t11_rejects_oversell_and_flags_missing_quote() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let inv_acc = create_account(
            &pool,
            CreateAccountInput {
                name: "证券账户".to_string(),
                kind: AccountKind::Asset,
                subtype: "brokerage".to_string(),
                currency: "CNY".to_string(),
                opening_balance_minor: 0,
                occurred_on: Some("2026-12-01".to_string()),
            },
        )
        .await
        .unwrap();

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

        record_trade(
            &pool,
            RecordTradeInput {
                account_id: inv_acc.id.clone(),
                instrument_id: inst.id.clone(),
                kind: "buy".to_string(),
                trade_on: "2026-12-02".to_string(),
                quantity_decimal: "100".to_string(),
                price_decimal: "4.00".to_string(),
                amount_minor: 40_000,
                fee_minor: 500,
            },
        )
        .await
        .unwrap();

        // T05: oversell 120 > 100 must fail
        let oversell = record_trade(
            &pool,
            RecordTradeInput {
                account_id: inv_acc.id.clone(),
                instrument_id: inst.id.clone(),
                kind: "sell".to_string(),
                trade_on: "2026-12-03".to_string(),
                quantity_decimal: "120".to_string(),
                price_decimal: "4.50".to_string(),
                amount_minor: 54_000,
                fee_minor: 500,
            },
        )
        .await;
        assert!(oversell.is_err());

        // T11: without quote, quote_missing must be true and market_value_minor must be None (not 0)
        let holdings1 = compute_holdings(&pool).await.unwrap();
        assert!(holdings1[0].quote_missing);
        assert!(holdings1[0].market_value_minor.is_none());

        // Add quote -> market value & unrealized PnL computed
        upsert_quote(
            &pool,
            UpsertQuoteInput {
                instrument_id: inst.id.clone(),
                quoted_on: "2026-12-05".to_string(),
                source: "manual".to_string(),
                price_decimal: "4.20".to_string(),
            },
        )
        .await
        .unwrap();

        let holdings2 = compute_holdings(&pool).await.unwrap();
        assert!(!holdings2[0].quote_missing);
        assert_eq!(holdings2[0].market_value_minor, Some(42_000));
        assert_eq!(holdings2[0].unrealized_pnl_minor, Some(2_000));
    }
}
