use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::vehicles::domain::{
    CreateVehicleInput, RecordVehicleEventInput, VehicleDto, VehicleEventDto,
};
use crate::modules::vehicles::service;

#[tauri::command]
pub async fn list_vehicles(state: State<'_, AppState>) -> AppResult<Vec<VehicleDto>> {
    let pool = state.pool().await;
    service::list_vehicles(&pool).await
}

#[tauri::command]
pub async fn create_vehicle(
    state: State<'_, AppState>,
    input: CreateVehicleInput,
) -> AppResult<VehicleDto> {
    let pool = state.pool().await;
    service::create_vehicle(&pool, input).await
}

#[tauri::command]
pub async fn list_vehicle_events(
    state: State<'_, AppState>,
    vehicle_id: String,
) -> AppResult<Vec<VehicleEventDto>> {
    let pool = state.pool().await;
    service::list_vehicle_events(&pool, &vehicle_id).await
}

#[tauri::command]
pub async fn record_vehicle_event(
    state: State<'_, AppState>,
    input: RecordVehicleEventInput,
) -> AppResult<VehicleEventDto> {
    let pool = state.pool().await;
    service::record_vehicle_event(&pool, input).await
}
