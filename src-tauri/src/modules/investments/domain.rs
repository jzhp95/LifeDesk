use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstrumentDto {
    pub id: String,
    pub code: Option<String>,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub latest_price_decimal: Option<String>,
    pub latest_quoted_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInstrumentInput {
    pub code: Option<String>,
    pub name: String,
    pub kind: String,
    pub currency: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTradeInput {
    pub account_id: String,
    pub instrument_id: String,
    pub kind: String, // buy | sell | dividend | fee
    pub trade_on: String,
    pub quantity_decimal: String,
    pub price_decimal: String,
    pub amount_minor: i64,
    pub fee_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeDto {
    pub id: String,
    pub account_id: String,
    pub instrument_id: String,
    pub kind: String,
    pub trade_on: String,
    pub quantity_decimal: String,
    pub price_decimal: String,
    pub amount_minor: i64,
    pub fee_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertQuoteInput {
    pub instrument_id: String,
    pub quoted_on: String,
    pub source: String,
    pub price_decimal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HoldingDto {
    pub account_id: String,
    pub account_name: String,
    pub instrument_id: String,
    pub instrument_name: String,
    pub code: Option<String>,
    pub currency: String,
    pub quantity_decimal: String,
    pub avg_cost_decimal: String,
    pub cost_basis_minor: i64,
    pub latest_price_decimal: Option<String>,
    pub quote_missing: bool,
    pub market_value_minor: Option<i64>,
    pub unrealized_pnl_minor: Option<i64>,
    pub realized_pnl_minor: i64,
    pub dividend_minor: i64,
    pub fee_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InvestmentPlanDto {
    pub id: String,
    pub account_id: String,
    pub instrument_id: String,
    pub instrument_name: String,
    pub amount_minor: i64,
    pub rule_json: String,
    pub active: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateInvestmentPlanInput {
    pub account_id: String,
    pub instrument_id: String,
    pub amount_minor: i64,
    pub rule_json: String,
}

pub fn parse_decimal(raw: &str, field: &str) -> AppResult<Decimal> {
    Decimal::from_str(raw.trim()).map_err(|_| AppError::validation(field, "请输入有效的十进制数值"))
}
