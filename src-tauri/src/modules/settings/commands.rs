use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::settings::domain::{AppSettingsDto, UpdateSettingsInput};
use crate::modules::settings::service;

#[tauri::command]
pub async fn get_settings(state: State<'_, AppState>) -> AppResult<AppSettingsDto> {
    let pool = state.pool().await;
    service::get_settings(&pool, &state.paths).await
}

#[tauri::command]
pub async fn update_settings(
    state: State<'_, AppState>,
    input: UpdateSettingsInput,
) -> AppResult<AppSettingsDto> {
    let pool = state.pool().await;
    service::update_settings(&pool, &state.paths, input).await
}
