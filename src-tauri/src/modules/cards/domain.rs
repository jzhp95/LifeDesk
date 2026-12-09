use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreditCardDto {
    pub id: String,
    pub account_id: String,
    pub account_name: String,
    pub currency: String,
    pub issuer: String,
    pub last4: Option<String>,
    pub limit_minor: i64,
    pub temporary_limit_minor: Option<i64>,
    pub temporary_until: Option<String>,
    pub effective_limit_minor: i64,
    pub billing_day: i64,
    pub due_day: i64,
    pub annual_fee_minor: Option<i64>,
    pub waiver_rule: Option<String>,
    pub debt_minor: i64,
    pub available_limit_minor: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCreditCardInput {
    pub account_id: String,
    pub issuer: String,
    pub last4: Option<String>,
    pub limit_minor: i64,
    pub temporary_limit_minor: Option<i64>,
    pub temporary_until: Option<String>,
    pub billing_day: i64,
    pub due_day: i64,
    pub annual_fee_minor: Option<i64>,
    pub waiver_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardStatementDto {
    pub id: String,
    pub card_id: String,
    pub period_start: String,
    pub period_end: String,
    pub due_on: String,
    pub total_minor: i64,
    pub min_payment_minor: Option<i64>,
    pub paid_minor: i64,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertStatementInput {
    pub card_id: String,
    pub period_start: String,
    pub period_end: String,
    pub due_on: String,
    pub total_minor: i64,
    pub min_payment_minor: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordCardRepaymentInput {
    pub statement_id: String,
    pub from_account_id: String,
    pub amount_minor: i64,
    pub occurred_on: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedStatementHeader {
    pub issuer: String,
    pub statement_date: Option<String>,
    pub period_start: Option<String>,
    pub period_end: Option<String>,
    pub due_on: Option<String>,
    pub credit_limit_minor: Option<i64>,
    pub new_balance_minor: Option<i64>,
    pub min_payment_minor: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedStatementTx {
    pub line_number: usize,
    pub trade_date: String,
    pub post_date: String,
    pub card_last4: String,
    pub description: String,
    pub currency: String,
    pub amount_minor: i64,
    pub classified_kind: String, // "expense" | "refund" | "repayment" | "ignored_summary"
    pub source_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedStatementPreview {
    pub header: ParsedStatementHeader,
    pub transactions: Vec<ParsedStatementTx>,
    pub expense_count: usize,
    pub refund_count: usize,
    pub repayment_count: usize,
    pub ignored_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatementCommitResult {
    pub statement_id: Option<String>,
    pub inserted_count: usize,
    pub skipped_count: usize,
}
