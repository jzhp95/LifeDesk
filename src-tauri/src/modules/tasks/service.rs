use chrono::{Datelike, NaiveDate, Utc};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::validate_date_ymd;
use crate::modules::tasks::domain::{
    next_recurrence_date, CalendarItemDto, CreateTaskInput, RecurrenceRule, ReminderDto, TaskDto,
    TaskPriority, UpdateTaskInput,
};

fn validate_title(raw: &str) -> AppResult<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation("title", "任务标题不能为空"));
    }
    if trimmed.chars().count() > 160 {
        return Err(AppError::validation("title", "任务标题不能超过 160 个字符"));
    }
    Ok(trimmed.to_string())
}

fn normalize_recurrence(
    due_on: Option<&str>,
    recurrence: Option<RecurrenceRule>,
) -> AppResult<Option<String>> {
    let Some(mut rule) = recurrence else {
        return Ok(None);
    };
    if rule.interval == 0 {
        rule.interval = 1;
    }
    if rule.anchor_day.is_none() {
        if let Some(d) = due_on {
            if let Ok(parsed) = NaiveDate::parse_from_str(d, "%Y-%m-%d") {
                rule.anchor_day = Some(parsed.day());
            }
        }
    }
    let json = serde_json::to_string(&rule)
        .map_err(|e| AppError::validation("recurrence", format!("序列化重复规则失败: {e}")))?;
    Ok(Some(json))
}

fn row_to_task(row: &sqlx::sqlite::SqliteRow) -> AppResult<TaskDto> {
    let prio_str: String = row.try_get("priority")?;
    let rec_raw: Option<String> = row.try_get("recurrence_json")?;
    let recurrence = match rec_raw {
        Some(ref s) if !s.trim().is_empty() => serde_json::from_str::<RecurrenceRule>(s).ok(),
        _ => None,
    };

    Ok(TaskDto {
        id: row.try_get("id")?,
        title: row.try_get("title")?,
        parent_id: row.try_get("parent_id")?,
        priority: TaskPriority::parse(&prio_str)?,
        due_on: row.try_get("due_on")?,
        status: row.try_get("status")?,
        recurrence,
        completed_at: row.try_get("completed_at")?,
        archived_at: row.try_get("archived_at")?,
        created_at: row.try_get("created_at")?,
        updated_at: row.try_get("updated_at")?,
    })
}

pub async fn list_tasks(
    pool: &SqlitePool,
    include_archived: bool,
    query: Option<&str>,
) -> AppResult<Vec<TaskDto>> {
    let query_like = query
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{s}%"));

    let rows = sqlx::query(
        r#"
        SELECT id, title, parent_id, priority, due_on, status, recurrence_json, completed_at, archived_at, created_at, updated_at
        FROM tasks
        WHERE (?1 = 1 OR archived_at IS NULL)
          AND (?2 IS NULL OR title LIKE ?2)
        ORDER BY status ASC, due_on IS NULL ASC, due_on ASC, created_at DESC
        "#,
    )
    .bind(if include_archived { 1 } else { 0 })
    .bind(&query_like)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(row_to_task(&row)?);
    }
    Ok(out)
}

pub async fn get_task(pool: &SqlitePool, id: &str) -> AppResult<TaskDto> {
    let row = sqlx::query(
        "SELECT id, title, parent_id, priority, due_on, status, recurrence_json, completed_at, archived_at, created_at, updated_at FROM tasks WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Err(AppError::NotFound(format!("未找到任务: {id}")));
    };
    row_to_task(&row)
}

pub async fn create_task(pool: &SqlitePool, input: CreateTaskInput) -> AppResult<TaskDto> {
    let title = validate_title(&input.title)?;
    let due_on = match input.due_on {
        Some(ref d) if !d.trim().is_empty() => Some(validate_date_ymd(d, "dueOn")?),
        _ => None,
    };

    if let Some(ref pid) = input.parent_id {
        let parent_exists: Option<(String,)> = sqlx::query_as("SELECT id FROM tasks WHERE id = ?")
            .bind(pid)
            .fetch_optional(pool)
            .await?;
        if parent_exists.is_none() {
            return Err(AppError::validation("parentId", "父任务不存在"));
        }
    }

    let rec_json = normalize_recurrence(due_on.as_deref(), input.recurrence)?;
    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO tasks (id, title, parent_id, priority, due_on, status, recurrence_json) VALUES (?, ?, ?, ?, ?, 'open', ?)",
    )
    .bind(&id)
    .bind(&title)
    .bind(&input.parent_id)
    .bind(input.priority.as_str())
    .bind(&due_on)
    .bind(&rec_json)
    .execute(pool)
    .await?;

    get_task(pool, &id).await
}

pub async fn update_task(pool: &SqlitePool, input: UpdateTaskInput) -> AppResult<TaskDto> {
    let title = validate_title(&input.title)?;
    let due_on = match input.due_on {
        Some(ref d) if !d.trim().is_empty() => Some(validate_date_ymd(d, "dueOn")?),
        _ => None,
    };
    let rec_json = normalize_recurrence(due_on.as_deref(), input.recurrence)?;

    let res = sqlx::query(
        "UPDATE tasks SET title = ?, priority = ?, due_on = ?, recurrence_json = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
    )
    .bind(&title)
    .bind(input.priority.as_str())
    .bind(&due_on)
    .bind(&rec_json)
    .bind(&input.id)
    .execute(pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("未找到任务: {}", input.id)));
    }

    get_task(pool, &input.id).await
}

pub async fn toggle_task_complete(
    pool: &SqlitePool,
    id: &str,
    completed: bool,
) -> AppResult<TaskDto> {
    let current = get_task(pool, id).await?;
    let mut tx = pool.begin().await?;

    if completed {
        if current.status == "done" {
            return Ok(current);
        }
        sqlx::query(
            "UPDATE tasks SET status = 'done', completed_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;

        // Generate next occurrence if recurring and has due_on
        if let (Some(ref rule), Some(ref due_on)) = (&current.recurrence, &current.due_on) {
            let next_due = next_recurrence_date(due_on, rule)?;
            let next_id = Uuid::new_v4().to_string();
            let rec_json = serde_json::to_string(rule).ok();
            sqlx::query(
                "INSERT INTO tasks (id, title, parent_id, priority, due_on, status, recurrence_json) VALUES (?, ?, ?, ?, ?, 'open', ?)",
            )
            .bind(&next_id)
            .bind(&current.title)
            .bind(&current.parent_id)
            .bind(current.priority.as_str())
            .bind(&next_due)
            .bind(&rec_json)
            .execute(&mut *tx)
            .await?;
        }
    } else {
        sqlx::query(
            "UPDATE tasks SET status = 'open', completed_at = NULL, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    get_task(pool, id).await
}

pub async fn set_task_archived(pool: &SqlitePool, id: &str, archived: bool) -> AppResult<TaskDto> {
    let res = if archived {
        sqlx::query(
            "UPDATE tasks SET archived_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(pool)
        .await?
    } else {
        sqlx::query(
            "UPDATE tasks SET archived_at = NULL, updated_at = CURRENT_TIMESTAMP WHERE id = ?",
        )
        .bind(id)
        .execute(pool)
        .await?
    };

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("未找到任务: {id}")));
    }

    get_task(pool, id).await
}

/// Idempotent startup compensation: generates reminders for due open tasks without duplicating (T06).
pub async fn compensate_due_reminders(
    pool: &SqlitePool,
    today_ymd: &str,
) -> AppResult<Vec<ReminderDto>> {
    let today = validate_date_ymd(today_ymd, "today")?;
    let due_tasks = sqlx::query(
        r#"
        SELECT id, title, due_on
        FROM tasks
        WHERE status = 'open' AND archived_at IS NULL AND due_on IS NOT NULL AND due_on <= ?
        "#,
    )
    .bind(&today)
    .fetch_all(pool)
    .await?;

    for row in due_tasks {
        let task_id: String = row.try_get("id")?;
        let title: String = row.try_get("title")?;
        let due_on: String = row.try_get("due_on")?;
        let occurrence_key = format!("due:{due_on}");
        let rem_id = Uuid::new_v4().to_string();

        sqlx::query(
            r#"
            INSERT OR IGNORE INTO reminders (id, source_type, source_id, occurrence_key, due_at, title, status)
            VALUES (?, 'task', ?, ?, ?, ?, 'pending')
            "#,
        )
        .bind(&rem_id)
        .bind(&task_id)
        .bind(&occurrence_key)
        .bind(&due_on)
        .bind(&title)
        .execute(pool)
        .await?;
    }

    list_reminders(pool, false).await
}

pub async fn list_reminders(pool: &SqlitePool, include_done: bool) -> AppResult<Vec<ReminderDto>> {
    let rows = sqlx::query(
        r#"
        SELECT id, source_type, source_id, occurrence_key, due_at, title, status, created_at
        FROM reminders
        WHERE (?1 = 1 OR status = 'pending')
        ORDER BY due_at ASC, created_at DESC
        "#,
    )
    .bind(if include_done { 1 } else { 0 })
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(ReminderDto {
            id: row.try_get("id")?,
            source_type: row.try_get("source_type")?,
            source_id: row.try_get("source_id")?,
            occurrence_key: row.try_get("occurrence_key")?,
            due_at: row.try_get("due_at")?,
            title: row.try_get("title")?,
            status: row.try_get("status")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn dismiss_reminder(pool: &SqlitePool, id: &str) -> AppResult<()> {
    sqlx::query("UPDATE reminders SET status = 'dismissed' WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_calendar_items(
    pool: &SqlitePool,
    start_date: &str,
    end_date: &str,
) -> AppResult<Vec<CalendarItemDto>> {
    let start = validate_date_ymd(start_date, "startDate")?;
    let end = validate_date_ymd(end_date, "endDate")?;
    let mut items = Vec::new();

    // 1. Tasks with due_on in range
    let task_rows = sqlx::query(
        r#"
        SELECT id, title, due_on, status, priority
        FROM tasks
        WHERE archived_at IS NULL AND due_on IS NOT NULL AND due_on >= ? AND due_on <= ?
        ORDER BY due_on ASC
        "#,
    )
    .bind(&start)
    .bind(&end)
    .fetch_all(pool)
    .await?;

    for row in task_rows {
        let id: String = row.try_get("id")?;
        let due_on: String = row.try_get("due_on")?;
        let title: String = row.try_get("title")?;
        let status: String = row.try_get("status")?;
        let priority: String = row.try_get("priority")?;
        items.push(CalendarItemDto {
            id: format!("task:{id}"),
            date: due_on,
            source_type: "task".to_string(),
            source_id: id,
            title,
            status,
            route: "/tasks".to_string(),
            meta: Some(priority),
        });
    }

    // 2. Posted finance entries in range
    let entry_rows = sqlx::query(
        r#"
        SELECT j.id, j.kind, j.occurred_on, j.note, c.name AS category_name
        FROM journal_entries j
        LEFT JOIN categories c ON c.id = j.category_id
        WHERE j.status = 'posted'
          AND j.kind IN ('income', 'expense', 'transfer', 'refund')
          AND j.occurred_on >= ? AND j.occurred_on <= ?
        ORDER BY j.occurred_on ASC
        "#,
    )
    .bind(&start)
    .bind(&end)
    .fetch_all(pool)
    .await?;

    for row in entry_rows {
        let id: String = row.try_get("id")?;
        let kind: String = row.try_get("kind")?;
        let occurred_on: String = row.try_get("occurred_on")?;
        let note: Option<String> = row.try_get("note")?;
        let cat_name: Option<String> = row.try_get("category_name")?;
        let label = match (cat_name, note) {
            (Some(c), Some(n)) => format!("{c} · {n}"),
            (Some(c), None) => c,
            (None, Some(n)) => n,
            (None, None) => kind.clone(),
        };
        items.push(CalendarItemDto {
            id: format!("finance:{id}"),
            date: occurred_on,
            source_type: "finance".to_string(),
            source_id: id,
            title: label,
            status: kind,
            route: "/finance".to_string(),
            meta: None,
        });
    }

    items.sort_by(|a, b| a.date.cmp(&b.date).then(a.source_type.cmp(&b.source_type)));
    Ok(items)
}

pub fn today_ymd_utc() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use crate::modules::tasks::domain::RecurrenceFreq;
    use tempfile::TempDir;

    #[test]
    fn t07_monthly_recurrence_handles_jan31_and_leap_february_without_drift() {
        let rule = RecurrenceRule {
            freq: RecurrenceFreq::Monthly,
            interval: 1,
            anchor_day: Some(31),
        };

        let feb_non_leap = next_recurrence_date("2026-01-31", &rule).unwrap();
        assert_eq!(feb_non_leap, "2026-02-28");
        let mar_non_leap = next_recurrence_date(&feb_non_leap, &rule).unwrap();
        assert_eq!(mar_non_leap, "2026-03-31");

        let feb_leap = next_recurrence_date("2024-01-31", &rule).unwrap();
        assert_eq!(feb_leap, "2024-02-29");
        let mar_leap = next_recurrence_date(&feb_leap, &rule).unwrap();
        assert_eq!(mar_leap, "2024-03-31");
    }

    #[tokio::test]
    async fn t06_due_reminder_compensation_is_idempotent_across_restarts() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        create_task(
            &pool,
            CreateTaskInput {
                title: "缴纳电费".to_string(),
                parent_id: None,
                priority: TaskPriority::High,
                due_on: Some("2026-12-08".to_string()),
                recurrence: None,
            },
        )
        .await
        .unwrap();

        let first = compensate_due_reminders(&pool, "2026-12-08")
            .await
            .expect("first comp");
        assert_eq!(first.len(), 1);

        let second = compensate_due_reminders(&pool, "2026-12-08")
            .await
            .expect("second comp");
        assert_eq!(second.len(), 1);
    }

    #[tokio::test]
    async fn completing_recurring_task_spawns_next_occurrence() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open db");

        let task = create_task(
            &pool,
            CreateTaskInput {
                title: "月度对账".to_string(),
                parent_id: None,
                priority: TaskPriority::Normal,
                due_on: Some("2026-01-31".to_string()),
                recurrence: Some(RecurrenceRule {
                    freq: RecurrenceFreq::Monthly,
                    interval: 1,
                    anchor_day: Some(31),
                }),
            },
        )
        .await
        .unwrap();

        toggle_task_complete(&pool, &task.id, true)
            .await
            .expect("complete");

        let all = list_tasks(&pool, false, None).await.unwrap();
        assert_eq!(all.len(), 2);
        let next = all.iter().find(|t| t.status == "open").unwrap();
        assert_eq!(next.due_on.as_deref(), Some("2026-02-28"));
    }
}
