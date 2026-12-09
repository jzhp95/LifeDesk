use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::budgets::domain::{BudgetStatusDto, UpsertBudgetInput};
use crate::modules::budgets::service;

#[tauri::command]
pub async fn list_budgets(
    state: State<'_, AppState>,
    period_start: Option<String>,
    period_end: Option<String>,
) -> AppResult<Vec<BudgetStatusDto>> {
    let pool = state.pool().await;
    service::list_budgets(&pool, period_start.as_deref(), period_end.as_deref()).await
}

#[tauri::command]
pub async fn upsert_budget(
    state: State<'_, AppState>,
    input: UpsertBudgetInput,
) -> AppResult<BudgetStatusDto> {
    let pool = state.pool().await;
    service::upsert_budget(&pool, input).await
}

#[tauri::command]
pub async fn delete_budget(state: State<'_, AppState>, id: String) -> AppResult<()> {
    let pool = state.pool().await;
    service::delete_budget(&pool, &id).await
}
