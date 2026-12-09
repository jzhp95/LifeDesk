use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::ai::domain::ReadonlyReportDto;
use crate::modules::ai::service;

#[tauri::command]
pub async fn generate_readonly_report(
    state: State<'_, AppState>,
    year_month: String,
    currency: String,
) -> AppResult<ReadonlyReportDto> {
    let pool = state.pool().await;
    service::generate_readonly_report(&pool, &year_month, &currency).await
}

#[tauri::command]
pub async fn authorize_ai_write(
    state: State<'_, AppState>,
    action_name: String,
    confirmed_by_user: bool,
) -> AppResult<()> {
    let pool = state.pool().await;
    service::authorize_ai_write_gate(&pool, &action_name, confirmed_by_user).await
}
