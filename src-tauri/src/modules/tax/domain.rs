use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxBracket {
    pub up_to_minor: Option<i64>,
    pub rate: String,
    pub quick_deduction_minor: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxPolicyConfig {
    pub standard_deduction_minor: i64,
    pub brackets: Vec<TaxBracket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxRecordDto {
    pub id: String,
    pub tax_year: i64,
    pub tax_month: Option<i64>,
    pub kind: String,
    pub amount_minor: i64,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaxRecordInput {
    pub tax_year: i64,
    pub tax_month: Option<i64>,
    pub kind: String, // salary | bonus | deduction | paid_tax
    pub amount_minor: i64,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxSimulationResult {
    pub tax_year: i64,
    pub region: String,
    pub policy_version: String,
    pub gross_income_minor: i64,
    pub total_deduction_minor: i64,
    pub taxable_income_minor: i64,
    pub estimated_tax_minor: i64,
    pub paid_tax_minor: i64,
    pub balance_due_or_refund_minor: i64, // > 0 means tax due, < 0 means refund
    pub disclaimer: String,
}
