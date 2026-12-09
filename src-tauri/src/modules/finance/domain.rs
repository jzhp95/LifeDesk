use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CategoryKind {
    Income,
    Expense,
}

impl CategoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
        }
    }

    pub fn parse(raw: &str) -> AppResult<Self> {
        match raw {
            "income" => Ok(Self::Income),
            "expense" => Ok(Self::Expense),
            _ => Err(AppError::validation("kind", "无效的分类类型")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDto {
    pub id: String,
    pub name: String,
    pub kind: CategoryKind,
    pub parent_id: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCategoryInput {
    pub name: String,
    pub kind: CategoryKind,
    pub parent_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCategoryInput {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TransactionKind {
    Income,
    Expense,
    Transfer,
}

impl TransactionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Income => "income",
            Self::Expense => "expense",
            Self::Transfer => "transfer",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordTransactionInput {
    pub kind: TransactionKind,
    pub account_id: String,
    pub counterparty_account_id: Option<String>,
    pub category_id: Option<String>,
    pub amount_minor: i64,
    pub occurred_on: String,
    pub note: Option<String>,
    pub tags: Option<Vec<String>>,
    pub source_key: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordRefundInput {
    pub original_entry_id: String,
    pub amount_minor: i64,
    pub occurred_on: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReverseEntryInput {
    pub entry_id: String,
    pub occurred_on: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LedgerFilterInput {
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub account_id: Option<String>,
    pub category_id: Option<String>,
    pub kind: Option<String>,
    pub query: Option<String>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JournalEntryDto {
    pub id: String,
    pub kind: String,
    pub occurred_on: String,
    pub note: Option<String>,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub status: String,
    pub source_key: Option<String>,
    pub reversal_of: Option<String>,
    pub currency: String,
    pub amount_minor: i64,
    pub account_id: String,
    pub account_name: String,
    pub counterparty_account_id: Option<String>,
    pub counterparty_account_name: Option<String>,
    pub tags: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MonthlyFinanceSummaryDto {
    pub year_month: String,
    pub currency: String,
    pub income_minor: i64,
    pub expense_minor: i64,
    pub surplus_minor: i64,
    pub entry_count: i64,
}

pub fn validate_category_name(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("name", "分类名称不能为空"));
    }
    if trimmed.chars().count() > 40 {
        return Err(AppError::validation("name", "分类名称不能超过 40 个字符"));
    }
    Ok(trimmed.to_string())
}

pub fn validate_positive_amount(amount_minor: i64) -> AppResult<i64> {
    if amount_minor <= 0 {
        return Err(AppError::validation(
            "amountMinor",
            "金额必须为大于 0 的整数",
        ));
    }
    if amount_minor.checked_neg().is_none() {
        return Err(AppError::validation(
            "amountMinor",
            "金额超出有符号整数范围",
        ));
    }
    Ok(amount_minor)
}
