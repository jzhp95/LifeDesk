use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::finance::domain::LedgerFilterInput;
use crate::modules::imports::domain::{
    ExportResultDto, ImportColumnMapping, ImportCommitResultDto, ImportPreviewDto, ParsedImportRow,
};
use crate::modules::imports::service;

#[tauri::command]
pub async fn preview_import_bytes(
    file_name: String,
    bytes: Vec<u8>,
    account_id: String,
    currency: String,
    mapping: ImportColumnMapping,
) -> AppResult<ImportPreviewDto> {
    tokio::task::spawn_blocking(move || {
        service::preview_import(&file_name, &bytes, &account_id, &currency, &mapping)
    })
    .await
    .map_err(|e| crate::core::error::AppError::Backup(format!("导入解析任务异常: {e}")))?
}

#[tauri::command]
pub async fn commit_import_rows(
    state: State<'_, AppState>,
    account_id: String,
    rows: Vec<ParsedImportRow>,
) -> AppResult<ImportCommitResultDto> {
    let pool = state.pool().await;
    service::commit_import_rows(&pool, &account_id, rows).await
}

#[tauri::command]
pub async fn export_ledger_csv(
    state: State<'_, AppState>,
    filter: LedgerFilterInput,
) -> AppResult<ExportResultDto> {
    let pool = state.pool().await;
    service::export_ledger_csv(&pool, &state.paths, filter).await
}

#[tauri::command]
pub async fn export_ledger_json(
    state: State<'_, AppState>,
    filter: LedgerFilterInput,
) -> AppResult<ExportResultDto> {
    let pool = state.pool().await;
    service::export_ledger_json(&pool, &state.paths, filter).await
}
