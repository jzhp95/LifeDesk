use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::loans::domain::{
    CreateLoanInput, LoanDto, LoanPaymentDto, LoanSimulationResult, RecordLoanPaymentInput,
    SimulateLoanInput,
};
use crate::modules::loans::service;

#[tauri::command]
pub async fn list_loans(state: State<'_, AppState>) -> AppResult<Vec<LoanDto>> {
    let pool = state.pool().await;
    service::list_loans(&pool).await
}

#[tauri::command]
pub async fn create_loan(state: State<'_, AppState>, input: CreateLoanInput) -> AppResult<LoanDto> {
    let pool = state.pool().await;
    service::create_loan(&pool, input).await
}

#[tauri::command]
pub async fn record_loan_payment(
    state: State<'_, AppState>,
    input: RecordLoanPaymentInput,
) -> AppResult<LoanPaymentDto> {
    let pool = state.pool().await;
    service::record_loan_payment(&pool, input).await
}

#[tauri::command]
pub async fn list_loan_payments(
    state: State<'_, AppState>,
    loan_id: String,
) -> AppResult<Vec<LoanPaymentDto>> {
    let pool = state.pool().await;
    service::list_loan_payments(&pool, &loan_id).await
}

#[tauri::command]
pub fn simulate_loan(input: SimulateLoanInput) -> AppResult<LoanSimulationResult> {
    service::simulate_loan_schedule(input)
}
