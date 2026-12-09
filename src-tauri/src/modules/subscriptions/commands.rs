use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::subscriptions::domain::{CreateSubscriptionInput, SubscriptionDto};
use crate::modules::subscriptions::service;

#[tauri::command]
pub async fn list_subscriptions(
    state: State<'_, AppState>,
    include_inactive: bool,
) -> AppResult<Vec<SubscriptionDto>> {
    let pool = state.pool().await;
    service::list_subscriptions(&pool, include_inactive).await
}

#[tauri::command]
pub async fn create_subscription(
    state: State<'_, AppState>,
    input: CreateSubscriptionInput,
) -> AppResult<SubscriptionDto> {
    let pool = state.pool().await;
    service::create_subscription(&pool, input).await
}

#[tauri::command]
pub async fn set_subscription_active(
    state: State<'_, AppState>,
    id: String,
    active: bool,
) -> AppResult<()> {
    let pool = state.pool().await;
    service::set_subscription_active(&pool, &id, active).await
}

#[tauri::command]
pub async fn compensate_subscription_reminders(
    state: State<'_, AppState>,
    up_to_ymd: String,
) -> AppResult<usize> {
    let pool = state.pool().await;
    service::compensate_subscription_reminders(&pool, &up_to_ymd).await
}
