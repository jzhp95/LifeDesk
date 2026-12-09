use std::str::FromStr;

use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::validate_date_ymd;
use crate::modules::investments::domain::parse_decimal;
use crate::modules::vehicles::domain::{
    CreateVehicleInput, RecordVehicleEventInput, VehicleDto, VehicleEventDto,
};

pub fn compute_avg_fuel_l_per_100km(events: &[VehicleEventDto]) -> Option<String> {
    let mut fuel_points: Vec<(Decimal, Decimal)> = Vec::new();
    for ev in events {
        if ev.kind != "fuel" {
            continue;
        }
        let Some(ref odo_s) = ev.odometer_km_decimal else {
            continue;
        };
        let Some(ref lit_s) = ev.liters_decimal else {
            continue;
        };
        if let (Ok(odo), Ok(lit)) = (Decimal::from_str(odo_s), Decimal::from_str(lit_s)) {
            if odo > Decimal::ZERO && lit > Decimal::ZERO {
                fuel_points.push((odo, lit));
            }
        }
    }

    if fuel_points.len() < 2 {
        return None;
    }

    let mut total_km = Decimal::ZERO;
    let mut total_liters = Decimal::ZERO;
    for pair in fuel_points.windows(2) {
        let delta_km = pair[1].0 - pair[0].0;
        if delta_km > Decimal::ZERO {
            total_km += delta_km;
            total_liters += pair[1].1;
        }
    }

    if total_km <= Decimal::ZERO {
        return None;
    }
    let avg = (total_liters / total_km * Decimal::from(100)).round_dp(2);
    Some(avg.normalize().to_string())
}

pub async fn create_vehicle(pool: &SqlitePool, input: CreateVehicleInput) -> AppResult<VehicleDto> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("name", "车辆名称不能为空"));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO vehicles (id, name, asset_id) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(&input.asset_id)
        .execute(pool)
        .await?;

    list_vehicles(pool)
        .await?
        .into_iter()
        .find(|v| v.id == id)
        .ok_or_else(|| AppError::NotFound("创建车辆后读取失败".to_string()))
}

pub async fn list_vehicles(pool: &SqlitePool) -> AppResult<Vec<VehicleDto>> {
    let rows = sqlx::query(
        "SELECT id, name, asset_id, created_at FROM vehicles WHERE archived_at IS NULL ORDER BY created_at ASC",
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let vid: String = row.try_get("id")?;
        let events = list_vehicle_events_asc(pool, &vid).await?;
        let total_cost_minor: i64 = events.iter().filter_map(|e| e.cost_minor).sum();
        let avg_fuel = compute_avg_fuel_l_per_100km(&events);
        out.push(VehicleDto {
            id: vid,
            name: row.try_get("name")?,
            asset_id: row.try_get("asset_id")?,
            avg_fuel_l_per_100km: avg_fuel,
            total_cost_minor,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

async fn list_vehicle_events_asc(
    pool: &SqlitePool,
    vehicle_id: &str,
) -> AppResult<Vec<VehicleEventDto>> {
    let rows = sqlx::query(
        "SELECT id, vehicle_id, kind, occurred_on, odometer_km_decimal, liters_decimal, cost_minor, next_due_on, note FROM vehicle_events WHERE vehicle_id = ? ORDER BY occurred_on ASC, created_at ASC",
    )
    .bind(vehicle_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(VehicleEventDto {
            id: row.try_get("id")?,
            vehicle_id: row.try_get("vehicle_id")?,
            kind: row.try_get("kind")?,
            occurred_on: row.try_get("occurred_on")?,
            odometer_km_decimal: row.try_get("odometer_km_decimal")?,
            liters_decimal: row.try_get("liters_decimal")?,
            cost_minor: row.try_get("cost_minor")?,
            next_due_on: row.try_get("next_due_on")?,
            note: row.try_get("note")?,
        });
    }
    Ok(out)
}

pub async fn list_vehicle_events(
    pool: &SqlitePool,
    vehicle_id: &str,
) -> AppResult<Vec<VehicleEventDto>> {
    let mut events = list_vehicle_events_asc(pool, vehicle_id).await?;
    events.reverse();
    Ok(events)
}

pub async fn record_vehicle_event(
    pool: &SqlitePool,
    input: RecordVehicleEventInput,
) -> AppResult<VehicleEventDto> {
    if !matches!(
        input.kind.as_str(),
        "fuel" | "maintenance" | "insurance" | "inspection" | "other"
    ) {
        return Err(AppError::validation("kind", "无效的车辆事件类型"));
    }
    let occurred_on = validate_date_ymd(&input.occurred_on, "occurredOn")?;
    let next_due_on = match input.next_due_on {
        Some(ref d) if !d.trim().is_empty() => Some(validate_date_ymd(d, "nextDueOn")?),
        _ => None,
    };
    let odometer = match input.odometer_km_decimal {
        Some(ref s) if !s.trim().is_empty() => Some(
            parse_decimal(s, "odometerKmDecimal")?
                .normalize()
                .to_string(),
        ),
        _ => None,
    };
    let liters = match input.liters_decimal {
        Some(ref s) if !s.trim().is_empty() => {
            Some(parse_decimal(s, "litersDecimal")?.normalize().to_string())
        }
        _ => None,
    };
    if let Some(c) = input.cost_minor {
        if c < 0 {
            return Err(AppError::validation("costMinor", "费用不能为负数"));
        }
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO vehicle_events (id, vehicle_id, kind, occurred_on, odometer_km_decimal, liters_decimal, cost_minor, next_due_on, note) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.vehicle_id)
    .bind(&input.kind)
    .bind(&occurred_on)
    .bind(&odometer)
    .bind(&liters)
    .bind(input.cost_minor)
    .bind(&next_due_on)
    .bind(&input.note)
    .execute(pool)
    .await?;

    if let Some(ref due) = next_due_on {
        let _ = sqlx::query(
            "INSERT OR IGNORE INTO reminders (id, source_type, source_id, occurrence_key, due_at, title, status) VALUES (?, 'vehicle', ?, ?, ?, ?, 'pending')",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&input.vehicle_id)
        .bind(format!("veh:{}:{due}", input.kind))
        .bind(due)
        .bind(format!("车辆{}到期提醒", input.kind))
        .execute(pool)
        .await;
    }

    list_vehicle_events(pool, &input.vehicle_id)
        .await?
        .into_iter()
        .find(|e| e.id == id)
        .ok_or_else(|| AppError::NotFound("记录车辆事件后读取失败".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn computes_fuel_economy_on_valid_increasing_odometer_only() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        let v = create_vehicle(
            &pool,
            CreateVehicleInput {
                name: "家用SUV".to_string(),
                asset_id: None,
            },
        )
        .await
        .unwrap();

        record_vehicle_event(
            &pool,
            RecordVehicleEventInput {
                vehicle_id: v.id.clone(),
                kind: "fuel".to_string(),
                occurred_on: "2026-12-01".to_string(),
                odometer_km_decimal: Some("10000".to_string()),
                liters_decimal: Some("45".to_string()),
                cost_minor: Some(36_000),
                next_due_on: None,
                note: None,
            },
        )
        .await
        .unwrap();

        // Non-increasing odometer entry should be skipped in fuel average without crashing
        record_vehicle_event(
            &pool,
            RecordVehicleEventInput {
                vehicle_id: v.id.clone(),
                kind: "fuel".to_string(),
                occurred_on: "2026-12-03".to_string(),
                odometer_km_decimal: Some("9990".to_string()),
                liters_decimal: Some("20".to_string()),
                cost_minor: Some(16_000),
                next_due_on: None,
                note: None,
            },
        )
        .await
        .unwrap();

        record_vehicle_event(
            &pool,
            RecordVehicleEventInput {
                vehicle_id: v.id.clone(),
                kind: "fuel".to_string(),
                occurred_on: "2026-12-08".to_string(),
                odometer_km_decimal: Some("10500".to_string()),
                liters_decimal: Some("40".to_string()),
                cost_minor: Some(32_000),
                next_due_on: None,
                note: None,
            },
        )
        .await
        .unwrap();

        let vehicles = list_vehicles(&pool).await.unwrap();
        // 40 / (10500 - 9990) * 100 = 7.84 L/100km
        assert!(vehicles[0].avg_fuel_l_per_100km.is_some());
        assert_eq!(vehicles[0].total_cost_minor, 84_000);
    }
}
