use std::fs;

use chrono::Utc;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::core::paths::DataPaths;
use crate::modules::accounts::domain::validate_date_ymd;
use crate::modules::health::domain::{
    CreateHealthMetricInput, HealthMetricDto, HealthRecordDto, RecordHealthInput,
};
use crate::modules::imports::domain::ExportResultDto;
use crate::modules::imports::service::sanitize_csv_text;
use crate::modules::investments::domain::parse_decimal;

pub async fn create_health_metric(
    pool: &SqlitePool,
    input: CreateHealthMetricInput,
) -> AppResult<HealthMetricDto> {
    let name = input.name.trim().to_string();
    let unit = input.unit.trim().to_string();
    if name.is_empty() || unit.is_empty() {
        return Err(AppError::validation("name", "指标名称与单位不能为空"));
    }
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO health_metrics (id, name, unit) VALUES (?, ?, ?)")
        .bind(&id)
        .bind(&name)
        .bind(&unit)
        .execute(pool)
        .await?;

    list_health_metrics(pool)
        .await?
        .into_iter()
        .find(|m| m.id == id)
        .ok_or_else(|| AppError::NotFound("创建健康指标后读取失败".to_string()))
}

pub async fn list_health_metrics(pool: &SqlitePool) -> AppResult<Vec<HealthMetricDto>> {
    let rows = sqlx::query(
        r#"
        SELECT m.id, m.name, m.unit, r.value_decimal AS latest_val, r.recorded_at AS latest_at
        FROM health_metrics m
        LEFT JOIN health_records r ON r.metric_id = m.id
          AND r.recorded_at = (SELECT MAX(r2.recorded_at) FROM health_records r2 WHERE r2.metric_id = m.id)
        GROUP BY m.id
        ORDER BY m.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(HealthMetricDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            unit: row.try_get("unit")?,
            latest_value_decimal: row.try_get("latest_val")?,
            latest_recorded_at: row.try_get("latest_at")?,
        });
    }
    Ok(out)
}

pub async fn record_health(
    pool: &SqlitePool,
    input: RecordHealthInput,
) -> AppResult<HealthRecordDto> {
    let recorded_at = validate_date_ymd(&input.recorded_at, "recordedAt")?;
    let val = parse_decimal(&input.value_decimal, "valueDecimal")?;

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO health_records (id, metric_id, recorded_at, value_decimal, note) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.metric_id)
    .bind(&recorded_at)
    .bind(val.normalize().to_string())
    .bind(&input.note)
    .execute(pool)
    .await?;

    list_health_records(pool, Some(&input.metric_id))
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::NotFound("记录健康数据后读取失败".to_string()))
}

pub async fn list_health_records(
    pool: &SqlitePool,
    metric_id: Option<&str>,
) -> AppResult<Vec<HealthRecordDto>> {
    let rows = sqlx::query(
        r#"
        SELECT r.id, r.metric_id, m.name AS metric_name, m.unit, r.recorded_at, r.value_decimal, r.note
        FROM health_records r
        JOIN health_metrics m ON m.id = r.metric_id
        WHERE (?1 IS NULL OR r.metric_id = ?1)
        ORDER BY r.recorded_at DESC, r.created_at DESC
        "#,
    )
    .bind(metric_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(HealthRecordDto {
            id: row.try_get("id")?,
            metric_id: row.try_get("metric_id")?,
            metric_name: row.try_get("metric_name")?,
            unit: row.try_get("unit")?,
            recorded_at: row.try_get("recorded_at")?,
            value_decimal: row.try_get("value_decimal")?,
            note: row.try_get("note")?,
        });
    }
    Ok(out)
}

pub async fn export_health_csv(pool: &SqlitePool, paths: &DataPaths) -> AppResult<ExportResultDto> {
    let records = list_health_records(pool, None).await?;
    let file_name = format!("health-{}.csv", Utc::now().format("%Y%m%d-%H%M%S"));
    let out_path = DataPaths::resolve_safe_child(&paths.exports_dir, &file_name)?;

    let mut wtr = csv::Writer::from_path(&out_path)
        .map_err(|e| AppError::Backup(format!("创建健康导出文件失败: {e}")))?;
    wtr.write_record(["id", "recorded_at", "metric_name", "value", "unit", "note"])
        .map_err(|e| AppError::Backup(format!("写入健康 CSV 表头失败: {e}")))?;

    for r in &records {
        wtr.write_record([
            r.id.as_str(),
            r.recorded_at.as_str(),
            &sanitize_csv_text(&r.metric_name),
            r.value_decimal.as_str(),
            &sanitize_csv_text(&r.unit),
            &sanitize_csv_text(r.note.as_deref().unwrap_or("")),
        ])
        .map_err(|e| AppError::Backup(format!("写入健康 CSV 行失败: {e}")))?;
    }
    wtr.flush()
        .map_err(|e| AppError::Backup(format!("刷新健康 CSV 失败: {e}")))?;

    Ok(ExportResultDto {
        file_path: out_path.to_string_lossy().to_string(),
        record_count: records.len(),
    })
}

pub async fn export_health_json(
    pool: &SqlitePool,
    paths: &DataPaths,
) -> AppResult<ExportResultDto> {
    let records = list_health_records(pool, None).await?;
    let file_name = format!("health-{}.json", Utc::now().format("%Y%m%d-%H%M%S"));
    let out_path = DataPaths::resolve_safe_child(&paths.exports_dir, &file_name)?;

    let payload = serde_json::json!({
        "schemaVersion": 1,
        "exportedAt": Utc::now().to_rfc3339(),
        "recordCount": records.len(),
        "records": records,
    });
    fs::write(&out_path, serde_json::to_string_pretty(&payload).unwrap())?;

    Ok(ExportResultDto {
        file_path: out_path.to_string_lossy().to_string(),
        record_count: records.len(),
    })
}
