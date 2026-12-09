use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleDto {
    pub id: String,
    pub name: String,
    pub asset_id: Option<String>,
    pub avg_fuel_l_per_100km: Option<String>,
    pub total_cost_minor: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateVehicleInput {
    pub name: String,
    pub asset_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleEventDto {
    pub id: String,
    pub vehicle_id: String,
    pub kind: String,
    pub occurred_on: String,
    pub odometer_km_decimal: Option<String>,
    pub liters_decimal: Option<String>,
    pub cost_minor: Option<i64>,
    pub next_due_on: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordVehicleEventInput {
    pub vehicle_id: String,
    pub kind: String, // fuel | maintenance | insurance | inspection | other
    pub occurred_on: String,
    pub odometer_km_decimal: Option<String>,
    pub liters_decimal: Option<String>,
    pub cost_minor: Option<i64>,
    pub next_due_on: Option<String>,
    pub note: Option<String>,
}
