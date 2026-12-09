use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::tasks::domain::{
    CalendarItemDto, CreateTaskInput, ReminderDto, TaskDto, UpdateTaskInput,
};
use crate::modules::tasks::service;

#[tauri::command]
pub async fn list_tasks(
    state: State<'_, AppState>,
    include_archived: bool,
    query: Option<String>,
) -> AppResult<Vec<TaskDto>> {
    let pool = state.pool().await;
    service::list_tasks(&pool, include_archived, query.as_deref()).await
}

#[tauri::command]
pub async fn create_task(state: State<'_, AppState>, input: CreateTaskInput) -> AppResult<TaskDto> {
    let pool = state.pool().await;
    service::create_task(&pool, input).await
}

#[tauri::command]
pub async fn update_task(state: State<'_, AppState>, input: UpdateTaskInput) -> AppResult<TaskDto> {
    let pool = state.pool().await;
    service::update_task(&pool, input).await
}

#[tauri::command]
pub async fn toggle_task_complete(
    state: State<'_, AppState>,
    id: String,
    completed: bool,
) -> AppResult<TaskDto> {
    let pool = state.pool().await;
    service::toggle_task_complete(&pool, &id, completed).await
}

#[tauri::command]
pub async fn set_task_archived(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> AppResult<TaskDto> {
    let pool = state.pool().await;
    service::set_task_archived(&pool, &id, archived).await
}

#[tauri::command]
pub async fn compensate_due_reminders(
    state: State<'_, AppState>,
    today_ymd: Option<String>,
) -> AppResult<Vec<ReminderDto>> {
    let pool = state.pool().await;
    let date = today_ymd.unwrap_or_else(service::today_ymd_utc);
    service::compensate_due_reminders(&pool, &date).await
}

#[tauri::command]
pub async fn dismiss_reminder(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let pool = state.pool().await;
    service::dismiss_reminder(&pool, &id).await
}

#[tauri::command]
pub async fn list_calendar_items(
    state: State<'_, AppState>,
    start_date: String,
    end_date: String,
) -> AppResult<Vec<CalendarItemDto>> {
    let pool = state.pool().await;
    service::list_calendar_items(&pool, &start_date, &end_date).await
}
