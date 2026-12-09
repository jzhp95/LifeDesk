use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::housing::domain::{
    HousingEventDto, HousingSummaryDto, RecordHousingEventInput,
};
use crate::modules::housing::service;

#[tauri::command]
pub async fn list_housing_events(
    state: State<'_, AppState>,
    account_id: Option<String>,
) -> AppResult<Vec<HousingEventDto>> {
    let pool = state.pool().await;
    service::list_housing_events(&pool, account_id.as_deref()).await
}

#[tauri::command]
pub async fn record_housing_event(
    state: State<'_, AppState>,
    input: RecordHousingEventInput,
) -> AppResult<HousingEventDto> {
    let pool = state.pool().await;
    service::record_housing_event(&pool, input).await
}

#[tauri::command]
pub async fn get_housing_summary(
    state: State<'_, AppState>,
    account_id: String,
) -> AppResult<HousingSummaryDto> {
    let pool = state.pool().await;
    service::get_housing_summary(&pool, &account_id).await
}
