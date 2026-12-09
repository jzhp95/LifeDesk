use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetStatusDto {
    pub id: String,
    pub category_id: String,
    pub category_name: String,
    pub period_start: String,
    pub period_end: String,
    pub currency: String,
    pub limit_minor: i64,
    pub spent_minor: i64,
    pub remaining_minor: i64,
    pub overspent_minor: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertBudgetInput {
    pub category_id: String,
    pub period_start: String,
    pub period_end: String,
    pub currency: String,
    pub limit_minor: i64,
}
