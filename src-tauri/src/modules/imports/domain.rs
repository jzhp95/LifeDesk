use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportColumnMapping {
    pub date_col: usize,
    pub kind_col: usize,
    pub amount_col: usize,
    pub category_col: Option<usize>,
    pub note_col: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportRowError {
    pub row_number: usize,
    pub field: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedImportRow {
    pub row_number: usize,
    pub occurred_on: String,
    pub kind: String,
    pub amount_minor: i64,
    pub category_name: String,
    pub note: Option<String>,
    pub source_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewDto {
    pub headers: Vec<String>,
    pub total_rows: usize,
    pub valid_rows: Vec<ParsedImportRow>,
    pub error_rows: Vec<ImportRowError>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportCommitResultDto {
    pub inserted_count: usize,
    pub skipped_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResultDto {
    pub file_path: String,
    pub record_count: usize,
}
