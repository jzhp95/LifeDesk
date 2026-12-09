use chrono::{Datelike, NaiveDate};
use serde::{Deserialize, Serialize};

use crate::core::error::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Normal,
    High,
    Urgent,
}

impl TaskPriority {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    pub fn parse(raw: &str) -> AppResult<Self> {
        match raw {
            "low" => Ok(Self::Low),
            "normal" => Ok(Self::Normal),
            "high" => Ok(Self::High),
            "urgent" => Ok(Self::Urgent),
            _ => Err(AppError::validation("priority", "无效的任务优先级")),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecurrenceFreq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecurrenceRule {
    pub freq: RecurrenceFreq,
    pub interval: u32,
    pub anchor_day: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskDto {
    pub id: String,
    pub title: String,
    pub parent_id: Option<String>,
    pub priority: TaskPriority,
    pub due_on: Option<String>,
    pub status: String,
    pub recurrence: Option<RecurrenceRule>,
    pub completed_at: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTaskInput {
    pub title: String,
    pub parent_id: Option<String>,
    pub priority: TaskPriority,
    pub due_on: Option<String>,
    pub recurrence: Option<RecurrenceRule>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTaskInput {
    pub id: String,
    pub title: String,
    pub priority: TaskPriority,
    pub due_on: Option<String>,
    pub recurrence: Option<RecurrenceRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderDto {
    pub id: String,
    pub source_type: String,
    pub source_id: String,
    pub occurrence_key: String,
    pub due_at: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarItemDto {
    pub id: String,
    pub date: String,
    pub source_type: String,
    pub source_id: String,
    pub title: String,
    pub status: String,
    pub route: String,
    pub meta: Option<String>,
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let next_month_first = if month == 12 {
        NaiveDate::from_ymd_opt(year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(year, month + 1, 1)
    };
    next_month_first
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(28)
}

/// Compute next occurrence date using anchor_day so month-end clamping never permanently drifts (T07).
pub fn next_recurrence_date(current_ymd: &str, rule: &RecurrenceRule) -> AppResult<String> {
    let current = NaiveDate::parse_from_str(current_ymd.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::validation("dueOn", "无效的任务截止日期"))?;
    let interval = rule.interval.max(1) as i32;

    let next = match rule.freq {
        RecurrenceFreq::Daily => current
            .checked_add_days(chrono::Days::new(interval as u64))
            .ok_or_else(|| AppError::validation("dueOn", "日期溢出"))?,
        RecurrenceFreq::Weekly => current
            .checked_add_days(chrono::Days::new((interval * 7) as u64))
            .ok_or_else(|| AppError::validation("dueOn", "日期溢出"))?,
        RecurrenceFreq::Monthly => {
            let anchor = rule.anchor_day.unwrap_or_else(|| current.day());
            let total_months = (current.year() * 12 + (current.month() as i32 - 1)) + interval;
            let target_year = total_months.div_euclid(12);
            let target_month = (total_months.rem_euclid(12) + 1) as u32;
            let clamped_day = anchor.min(days_in_month(target_year, target_month));
            NaiveDate::from_ymd_opt(target_year, target_month, clamped_day)
                .ok_or_else(|| AppError::validation("dueOn", "计算下一月度日期失败"))?
        }
        RecurrenceFreq::Yearly => {
            let anchor = rule.anchor_day.unwrap_or_else(|| current.day());
            let target_year = current.year() + interval;
            let target_month = current.month();
            let clamped_day = anchor.min(days_in_month(target_year, target_month));
            NaiveDate::from_ymd_opt(target_year, target_month, clamped_day)
                .ok_or_else(|| AppError::validation("dueOn", "计算下一年度日期失败"))?
        }
    };

    Ok(next.format("%Y-%m-%d").to_string())
}
