use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanDto {
    pub id: String,
    pub name: String,
    pub account_id: String,
    pub currency: String,
    pub principal_minor: i64,
    pub annual_rate_decimal: String,
    pub months: i64,
    pub method: String,
    pub start_on: String,
    pub remaining_principal_minor: i64,
    pub paid_principal_minor: i64,
    pub paid_interest_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateLoanInput {
    pub name: String,
    pub account_id: String,
    pub asset_id: Option<String>,
    pub principal_minor: i64,
    pub annual_rate_decimal: String,
    pub months: i64,
    pub method: String,
    pub start_on: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordLoanPaymentInput {
    pub loan_id: String,
    pub paid_on: String,
    pub principal_minor: i64,
    pub interest_minor: i64,
    pub fee_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanPaymentDto {
    pub id: String,
    pub loan_id: String,
    pub paid_on: String,
    pub principal_minor: i64,
    pub interest_minor: i64,
    pub fee_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulateLoanInput {
    pub principal_minor: i64,
    pub annual_rate_decimal: String,
    pub months: i64,
    pub method: String,
    pub prepay_after_month: Option<i64>,
    pub prepay_amount_minor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanScheduleRow {
    pub month_index: i64,
    pub principal_minor: i64,
    pub interest_minor: i64,
    pub total_payment_minor: i64,
    pub remaining_principal_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoanSimulationResult {
    pub total_interest_minor: i64,
    pub baseline_interest_minor: i64,
    pub saved_interest_minor: i64,
    pub schedule: Vec<LoanScheduleRow>,
}
