use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::automation::domain::{AutomationStatusDto, JobRunDto};
use crate::modules::automation::service::{self, OfflineNoopProvider};

#[tauri::command]
pub async fn get_automation_status(state: State<'_, AppState>) -> AppResult<AutomationStatusDto> {
    let pool = state.pool().await;
    service::get_automation_status(&pool).await
}

#[tauri::command]
pub async fn set_network_enabled(state: State<'_, AppState>, enabled: bool) -> AppResult<bool> {
    let pool = state.pool().await;
    service::set_network_enabled(&pool, enabled).await
}

#[tauri::command]
pub async fn trigger_quote_sync(
    state: State<'_, AppState>,
    occurrence_key: String,
    quoted_on: String,
) -> AppResult<JobRunDto> {
    let pool = state.pool().await;
    service::sync_quotes_with_provider(&pool, &OfflineNoopProvider, &occurrence_key, &quoted_on)
        .await
}
