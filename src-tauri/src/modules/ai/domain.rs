use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadonlyReportDto {
    pub year_month: String,
    pub currency: String,
    pub active_accounts_count: usize,
    pub income_minor: i64,
    pub expense_minor: i64,
    pub surplus_minor: i64,
    pub open_tasks_count: usize,
    pub latest_net_worth_minor: Option<i64>,
    pub markdown: String,
}
