use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthMetricDto {
    pub id: String,
    pub name: String,
    pub unit: String,
    pub latest_value_decimal: Option<String>,
    pub latest_recorded_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHealthMetricInput {
    pub name: String,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthRecordDto {
    pub id: String,
    pub metric_id: String,
    pub metric_name: String,
    pub unit: String,
    pub recorded_at: String,
    pub value_decimal: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordHealthInput {
    pub metric_id: String,
    pub recorded_at: String,
    pub value_decimal: String,
    pub note: Option<String>,
}
