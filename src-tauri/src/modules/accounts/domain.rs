use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AccountKind {
    Asset,
    Liability,
    Income,
    Expense,
    Equity,
}

impl AccountKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asset => "asset",
            Self::Liability => "liability",
            Self::Income => "income",
            Self::Expense => "expense",
            Self::Equity => "equity",
        }
    }

    pub fn parse(raw: &str) -> AppResult<Self> {
        match raw {
            "asset" => Ok(Self::Asset),
            "liability" => Ok(Self::Liability),
            "income" => Ok(Self::Income),
            "expense" => Ok(Self::Expense),
            "equity" => Ok(Self::Equity),
            _ => Err(AppError::validation("kind", "无效的账户类型")),
        }
    }

    /// Credit-normal accounts (liability, income, equity) display negated ledger balance.
    pub fn display_sign(self) -> i64 {
        match self {
            Self::Asset | Self::Expense => 1,
            Self::Liability | Self::Income | Self::Equity => -1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub id: String,
    pub name: String,
    pub kind: AccountKind,
    pub subtype: String,
    pub currency: String,
    pub is_system: bool,
    pub archived_at: Option<String>,
    pub balance_minor: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountInput {
    pub name: String,
    pub kind: AccountKind,
    pub subtype: String,
    pub currency: String,
    pub opening_balance_minor: i64,
    pub occurred_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateAccountInput {
    pub id: String,
    pub name: String,
    pub subtype: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustBalanceInput {
    pub account_id: String,
    pub target_balance_minor: i64,
    pub occurred_on: String,
    pub note: Option<String>,
}

pub fn validate_name(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("name", "账户名称不能为空"));
    }
    if trimmed.chars().count() > 80 {
        return Err(AppError::validation("name", "账户名称不能超过 80 个字符"));
    }
    Ok(trimmed.to_string())
}

pub fn validate_subtype(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("subtype", "账户子类型不能为空"));
    }
    if trimmed.chars().count() > 40 {
        return Err(AppError::validation(
            "subtype",
            "账户子类型不能超过 40 个字符",
        ));
    }
    Ok(trimmed.to_string())
}

pub fn validate_currency(raw: &str) -> AppResult<String> {
    let normalized = raw.trim().to_uppercase();
    if normalized.len() != 3 || !normalized.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::validation(
            "currency",
            "币种必须为 3 位大写 ISO 4217 代码（如 CNY、USD）",
        ));
    }
    Ok(normalized)
}

pub fn validate_date_ymd(raw: &str, field: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if chrono::NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").is_err() {
        return Err(AppError::validation(field, "日期格式必须为 YYYY-MM-DD"));
    }
    Ok(trimmed.to_string())
}
