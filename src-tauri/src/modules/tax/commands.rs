use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::tax::domain::{CreateTaxRecordInput, TaxRecordDto, TaxSimulationResult};
use crate::modules::tax::service;

#[tauri::command]
pub async fn list_tax_records(
    state: State<'_, AppState>,
    tax_year: i64,
) -> AppResult<Vec<TaxRecordDto>> {
    let pool = state.pool().await;
    service::list_tax_records(&pool, tax_year).await
}

#[tauri::command]
pub async fn create_tax_record(
    state: State<'_, AppState>,
    input: CreateTaxRecordInput,
) -> AppResult<TaxRecordDto> {
    let pool = state.pool().await;
    service::create_tax_record(&pool, input).await
}

#[tauri::command]
pub async fn simulate_annual_tax(
    state: State<'_, AppState>,
    tax_year: i64,
    region: String,
    version: Option<String>,
) -> AppResult<TaxSimulationResult> {
    let pool = state.pool().await;
    service::simulate_annual_tax(&pool, tax_year, &region, version.as_deref()).await
}
