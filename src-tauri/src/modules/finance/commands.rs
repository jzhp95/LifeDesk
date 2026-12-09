use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::finance::domain::{
    CategoryDto, CreateCategoryInput, JournalEntryDto, LedgerFilterInput, MonthlyFinanceSummaryDto,
    RecordRefundInput, RecordTransactionInput, ReverseEntryInput, UpdateCategoryInput,
};
use crate::modules::finance::service;

#[tauri::command]
pub async fn list_categories(
    state: State<'_, AppState>,
    include_archived: bool,
) -> AppResult<Vec<CategoryDto>> {
    let pool = state.pool().await;
    service::list_categories(&pool, include_archived).await
}

#[tauri::command]
pub async fn create_category(
    state: State<'_, AppState>,
    input: CreateCategoryInput,
) -> AppResult<CategoryDto> {
    let pool = state.pool().await;
    service::create_category(&pool, input).await
}

#[tauri::command]
pub async fn update_category(
    state: State<'_, AppState>,
    input: UpdateCategoryInput,
) -> AppResult<CategoryDto> {
    let pool = state.pool().await;
    service::update_category(&pool, input).await
}

#[tauri::command]
pub async fn set_category_archived(
    state: State<'_, AppState>,
    id: String,
    archived: bool,
) -> AppResult<CategoryDto> {
    let pool = state.pool().await;
    service::set_category_archived(&pool, &id, archived).await
}

#[tauri::command]
pub async fn record_transaction(
    state: State<'_, AppState>,
    input: RecordTransactionInput,
) -> AppResult<JournalEntryDto> {
    let pool = state.pool().await;
    service::record_transaction(&pool, input).await
}

#[tauri::command]
pub async fn record_refund(
    state: State<'_, AppState>,
    input: RecordRefundInput,
) -> AppResult<JournalEntryDto> {
    let pool = state.pool().await;
    service::record_refund(&pool, input).await
}

#[tauri::command]
pub async fn reverse_entry(
    state: State<'_, AppState>,
    input: ReverseEntryInput,
) -> AppResult<JournalEntryDto> {
    let pool = state.pool().await;
    service::reverse_entry(&pool, input).await
}

#[tauri::command]
pub async fn list_journal_entries(
    state: State<'_, AppState>,
    filter: LedgerFilterInput,
) -> AppResult<Vec<JournalEntryDto>> {
    let pool = state.pool().await;
    service::list_journal_entries(&pool, filter).await
}

#[tauri::command]
pub async fn get_monthly_finance_summary(
    state: State<'_, AppState>,
    year_month: String,
    currency: String,
) -> AppResult<MonthlyFinanceSummaryDto> {
    let pool = state.pool().await;
    service::get_monthly_summary(&pool, &year_month, &currency).await
}
