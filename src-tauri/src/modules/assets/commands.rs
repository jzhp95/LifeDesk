use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::assets::domain::{
    AssetDto, CreateAssetInput, ExchangeRateDto, NetWorthSnapshotDto, RecordValuationInput,
    UpsertExchangeRateInput,
};
use crate::modules::assets::service;

#[tauri::command]
pub async fn list_assets(
    state: State<'_, AppState>,
    include_archived: bool,
) -> AppResult<Vec<AssetDto>> {
    let pool = state.pool().await;
    service::list_assets(&pool, include_archived).await
}

#[tauri::command]
pub async fn create_asset(
    state: State<'_, AppState>,
    input: CreateAssetInput,
) -> AppResult<AssetDto> {
    let pool = state.pool().await;
    service::create_asset(&pool, input).await
}

#[tauri::command]
pub async fn record_asset_valuation(
    state: State<'_, AppState>,
    input: RecordValuationInput,
) -> AppResult<()> {
    let pool = state.pool().await;
    service::record_valuation(&pool, input).await
}

#[tauri::command]
pub async fn upsert_exchange_rate(
    state: State<'_, AppState>,
    input: UpsertExchangeRateInput,
) -> AppResult<()> {
    let pool = state.pool().await;
    service::upsert_exchange_rate(&pool, input).await
}

#[tauri::command]
pub async fn list_exchange_rates(state: State<'_, AppState>) -> AppResult<Vec<ExchangeRateDto>> {
    let pool = state.pool().await;
    service::list_exchange_rates(&pool).await
}

#[tauri::command]
pub async fn generate_net_worth_snapshot(
    state: State<'_, AppState>,
    valued_on: String,
    base_currency: String,
) -> AppResult<NetWorthSnapshotDto> {
    let pool = state.pool().await;
    service::generate_net_worth_snapshot(&pool, &valued_on, &base_currency).await
}

#[tauri::command]
pub async fn list_net_worth_snapshots(
    state: State<'_, AppState>,
) -> AppResult<Vec<NetWorthSnapshotDto>> {
    let pool = state.pool().await;
    service::list_net_worth_snapshots(&pool).await
}
