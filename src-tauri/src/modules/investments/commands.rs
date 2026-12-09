use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::investments::domain::{
    CreateInstrumentInput, CreateInvestmentPlanInput, HoldingDto, InstrumentDto, InvestmentPlanDto,
    RecordTradeInput, TradeDto, UpsertQuoteInput,
};
use crate::modules::investments::service;

#[tauri::command]
pub async fn list_instruments(state: State<'_, AppState>) -> AppResult<Vec<InstrumentDto>> {
    let pool = state.pool().await;
    service::list_instruments(&pool).await
}

#[tauri::command]
pub async fn create_instrument(
    state: State<'_, AppState>,
    input: CreateInstrumentInput,
) -> AppResult<InstrumentDto> {
    let pool = state.pool().await;
    service::create_instrument(&pool, input).await
}

#[tauri::command]
pub async fn record_investment_trade(
    state: State<'_, AppState>,
    input: RecordTradeInput,
) -> AppResult<TradeDto> {
    let pool = state.pool().await;
    service::record_trade(&pool, input).await
}

#[tauri::command]
pub async fn upsert_quote(state: State<'_, AppState>, input: UpsertQuoteInput) -> AppResult<()> {
    let pool = state.pool().await;
    service::upsert_quote(&pool, input).await
}

#[tauri::command]
pub async fn list_holdings(state: State<'_, AppState>) -> AppResult<Vec<HoldingDto>> {
    let pool = state.pool().await;
    service::compute_holdings(&pool).await
}

#[tauri::command]
pub async fn list_investment_plans(
    state: State<'_, AppState>,
) -> AppResult<Vec<InvestmentPlanDto>> {
    let pool = state.pool().await;
    service::list_investment_plans(&pool).await
}

#[tauri::command]
pub async fn create_investment_plan(
    state: State<'_, AppState>,
    input: CreateInvestmentPlanInput,
) -> AppResult<InvestmentPlanDto> {
    let pool = state.pool().await;
    service::create_investment_plan(&pool, input).await
}
