use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::health::domain::{
    CreateHealthMetricInput, HealthMetricDto, HealthRecordDto, RecordHealthInput,
};
use crate::modules::health::service;
use crate::modules::imports::domain::ExportResultDto;

#[tauri::command]
pub async fn list_health_metrics(state: State<'_, AppState>) -> AppResult<Vec<HealthMetricDto>> {
    let pool = state.pool().await;
    service::list_health_metrics(&pool).await
}

#[tauri::command]
pub async fn create_health_metric(
    state: State<'_, AppState>,
    input: CreateHealthMetricInput,
) -> AppResult<HealthMetricDto> {
    let pool = state.pool().await;
    service::create_health_metric(&pool, input).await
}

#[tauri::command]
pub async fn list_health_records(
    state: State<'_, AppState>,
    metric_id: Option<String>,
) -> AppResult<Vec<HealthRecordDto>> {
    let pool = state.pool().await;
    service::list_health_records(&pool, metric_id.as_deref()).await
}

#[tauri::command]
pub async fn record_health(
    state: State<'_, AppState>,
    input: RecordHealthInput,
) -> AppResult<HealthRecordDto> {
    let pool = state.pool().await;
    service::record_health(&pool, input).await
}

#[tauri::command]
pub async fn export_health_csv(state: State<'_, AppState>) -> AppResult<ExportResultDto> {
    let pool = state.pool().await;
    service::export_health_csv(&pool, &state.paths).await
}

#[tauri::command]
pub async fn export_health_json(state: State<'_, AppState>) -> AppResult<ExportResultDto> {
    let pool = state.pool().await;
    service::export_health_json(&pool, &state.paths).await
}
