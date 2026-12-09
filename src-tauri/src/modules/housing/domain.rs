use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HousingEventDto {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub currency: String,
    pub kind: String,
    pub occurred_on: String,
    pub amount_minor: i64,
    pub note: Option<String>,
    pub entry_id: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordHousingEventInput {
    pub account_id: String,
    pub target_bank_account_id: Option<String>,
    pub kind: String, // personal_deposit | employer_deposit | withdrawal | interest
    pub occurred_on: String,
    pub amount_minor: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HousingSummaryDto {
    pub personal_deposit_minor: i64,
    pub employer_deposit_minor: i64,
    pub interest_minor: i64,
    pub withdrawal_minor: i64,
    pub current_balance_minor: i64,
}
