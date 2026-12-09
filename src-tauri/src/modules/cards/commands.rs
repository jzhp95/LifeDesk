use tauri::State;

use crate::core::error::AppResult;
use crate::core::state::AppState;
use crate::modules::cards::domain::{
    CardStatementDto, CreateCreditCardInput, CreditCardDto, ParsedStatementPreview,
    ParsedStatementTx, RecordCardRepaymentInput, StatementCommitResult, UpsertStatementInput,
};
use crate::modules::cards::{parser, service};

#[tauri::command]
pub async fn list_credit_cards(state: State<'_, AppState>) -> AppResult<Vec<CreditCardDto>> {
    let pool = state.pool().await;
    service::list_credit_cards(&pool).await
}

#[tauri::command]
pub async fn create_credit_card(
    state: State<'_, AppState>,
    input: CreateCreditCardInput,
) -> AppResult<CreditCardDto> {
    let pool = state.pool().await;
    service::create_credit_card(&pool, input).await
}

#[tauri::command]
pub async fn list_card_statements(
    state: State<'_, AppState>,
    card_id: String,
) -> AppResult<Vec<CardStatementDto>> {
    let pool = state.pool().await;
    service::list_statements(&pool, &card_id).await
}

#[tauri::command]
pub async fn upsert_card_statement(
    state: State<'_, AppState>,
    input: UpsertStatementInput,
) -> AppResult<CardStatementDto> {
    let pool = state.pool().await;
    service::upsert_statement(&pool, input).await
}

#[tauri::command]
pub async fn record_card_repayment(
    state: State<'_, AppState>,
    input: RecordCardRepaymentInput,
) -> AppResult<CardStatementDto> {
    let pool = state.pool().await;
    service::record_card_repayment(&pool, input).await
}

#[tauri::command]
pub async fn preview_ccb_pdf_statement(
    card_id: String,
    bytes: Vec<u8>,
) -> AppResult<ParsedStatementPreview> {
    tokio::task::spawn_blocking(move || {
        let text = parser::extract_pdf_text(&bytes)?;
        parser::parse_ccb_statement_text(&text, &card_id)
    })
    .await
    .map_err(|e| crate::core::error::AppError::Backup(format!("PDF 解析任务异常: {e}")))?
}

#[tauri::command]
pub async fn commit_parsed_statement(
    state: State<'_, AppState>,
    card_id: String,
    statement_input: Option<UpsertStatementInput>,
    transactions: Vec<ParsedStatementTx>,
) -> AppResult<StatementCommitResult> {
    let pool = state.pool().await;
    service::commit_parsed_statement(&pool, &card_id, statement_input, transactions).await
}
