use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionRule {
    pub cycle: String, // monthly | yearly | quarterly | weekly | custom_days
    pub days: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionDto {
    pub id: String,
    pub name: String,
    pub currency: String,
    pub amount_minor: i64,
    pub rule: SubscriptionRule,
    pub next_on: String,
    pub auto_renew: bool,
    pub active: bool,
    pub annualized_minor: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSubscriptionInput {
    pub name: String,
    pub currency: String,
    pub amount_minor: i64,
    pub rule: SubscriptionRule,
    pub next_on: String,
    pub auto_renew: bool,
}
