use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::accounts::domain::{
    AccountDto, AdjustBalanceInput, CreateAccountInput, UpdateAccountInput,
};
use crate::modules::accounts::service;

#[tauri::command]
pub async fn list_accounts(
    state: State<'_, AppState>,
    include_archived: bool,
) -> AppResult<Vec<AccountDto>> {
    let pool = state.pool().await;
    service::list_accounts(&pool, include_archived, false).await
}

#[tauri::command]
pub async fn create_account(
    state: State<'_, AppState>,
    input: CreateAccountInput,
) -> AppResult<AccountDto> {
    let pool = state.pool().await;
    service::create_account(&pool, input).await
}

#[tauri::command]
pub async fn update_account(
    state: State<'_, AppState>,
    input: UpdateAccountInput,
) -> AppResult<AccountDto> {
    let pool = state.pool().await;
    service::update_account(&pool, input).await
}

#[tauri::command]
pub async fn set_account_archived(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> AppResult<AccountDto> {
    let pool = state.pool().await;
    service::set_account_archived(&pool, &id, archived).await
}

#[tauri::command]
pub async fn adjust_account_balance(
    state: State<'_, AppState>,
    input: AdjustBalanceInput,
) -> AppResult<AccountDto> {
    let pool = state.pool().await;
    service::adjust_account_balance(&pool, input).await
}
