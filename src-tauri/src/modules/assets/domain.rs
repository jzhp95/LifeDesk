use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AssetDto {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub linked_account_id: Option<String>,
    pub archived_at: Option<String>,
    pub latest_valuation_minor: Option<i64>,
    pub latest_valued_on: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAssetInput {
    pub name: String,
    pub kind: String,
    pub currency: String,
    pub linked_account_id: Option<String>,
    pub initial_valuation_minor: Option<i64>,
    pub valued_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordValuationInput {
    pub asset_id: String,
    pub valued_on: String,
    pub amount_minor: i64,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeRateDto {
    pub base_currency: String,
    pub quote_currency: String,
    pub quoted_on: String,
    pub rate_decimal: String,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertExchangeRateInput {
    pub base_currency: String,
    pub quote_currency: String,
    pub quoted_on: String,
    pub rate_decimal: String,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetWorthSnapshotDto {
    pub id: String,
    pub valued_on: String,
    pub base_currency: String,
    pub assets_minor: i64,
    pub liabilities_minor: i64,
    pub net_worth_minor: i64,
    pub coverage_json: String,
    pub created_at: String,
}
