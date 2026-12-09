use std::str::FromStr;

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::tax::domain::{
    CreateTaxRecordInput, TaxPolicyConfig, TaxRecordDto, TaxSimulationResult,
};

pub async fn create_tax_record(
    pool: &SqlitePool,
    input: CreateTaxRecordInput,
) -> AppResult<TaxRecordDto> {
    if !matches!(
        input.kind.as_str(),
        "salary" | "bonus" | "deduction" | "paid_tax"
    ) {
        return Err(AppError::validation("kind", "无效的个税记录类型"));
    }
    if input.amount_minor < 0 {
        return Err(AppError::validation("amountMinor", "金额不能为负数"));
    }
    if let Some(m) = input.tax_month {
        if !(1..=12).contains(&m) {
            return Err(AppError::validation("taxMonth", "月份必须在 1~12 之间"));
        }
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO tax_records (id, tax_year, tax_month, kind, amount_minor, note) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(input.tax_year)
    .bind(input.tax_month)
    .bind(&input.kind)
    .bind(input.amount_minor)
    .bind(&input.note)
    .execute(pool)
    .await?;

    list_tax_records(pool, input.tax_year)
        .await?
        .into_iter()
        .find(|r| r.id == id)
        .ok_or_else(|| AppError::NotFound("创建个税记录后读取失败".to_string()))
}

pub async fn list_tax_records(pool: &SqlitePool, tax_year: i64) -> AppResult<Vec<TaxRecordDto>> {
    let rows = sqlx::query(
        "SELECT id, tax_year, tax_month, kind, amount_minor, note, created_at FROM tax_records WHERE tax_year = ? ORDER BY tax_month IS NULL ASC, tax_month ASC, created_at ASC",
    )
    .bind(tax_year)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(TaxRecordDto {
            id: row.try_get("id")?,
            tax_year: row.try_get("tax_year")?,
            tax_month: row.try_get("tax_month")?,
            kind: row.try_get("kind")?,
            amount_minor: row.try_get("amount_minor")?,
            note: row.try_get("note")?,
            created_at: row.try_get("created_at")?,
        });
    }
    Ok(out)
}

pub async fn simulate_annual_tax(
    pool: &SqlitePool,
    tax_year: i64,
    region: &str,
    version: Option<&str>,
) -> AppResult<TaxSimulationResult> {
    let policy_row = if let Some(ver) = version {
        sqlx::query(
            "SELECT version, policy_json FROM tax_policies WHERE tax_year = ? AND region = ? AND version = ?",
        )
        .bind(tax_year)
        .bind(region)
        .bind(ver)
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query(
            "SELECT version, policy_json FROM tax_policies WHERE tax_year = ? AND region = ? ORDER BY version DESC LIMIT 1",
        )
        .bind(tax_year)
        .bind(region)
        .fetch_optional(pool)
        .await?
    };

    let Some(policy_row) = policy_row else {
        return Err(AppError::NotFound(format!(
            "未找到 {tax_year} 年 {region} 地区的个税政策参数"
        )));
    };
    let policy_version: String = policy_row.try_get("version")?;
    let policy_json: String = policy_row.try_get("policy_json")?;
    let policy: TaxPolicyConfig = serde_json::from_str(&policy_json)
        .map_err(|e| AppError::Backup(format!("个税政策参数损坏: {e}")))?;

    let records = list_tax_records(pool, tax_year).await?;
    let mut gross_income_minor = 0i64;
    let mut special_deduction_minor = 0i64;
    let mut paid_tax_minor = 0i64;

    for r in records {
        match r.kind.as_str() {
            "salary" | "bonus" => gross_income_minor += r.amount_minor,
            "deduction" => special_deduction_minor += r.amount_minor,
            "paid_tax" => paid_tax_minor += r.amount_minor,
            _ => {}
        }
    }

    let total_deduction_minor = policy.standard_deduction_minor + special_deduction_minor;
    let taxable_income_minor = (gross_income_minor - total_deduction_minor).max(0);

    let mut estimated_tax_minor = 0i64;
    if taxable_income_minor > 0 {
        for b in &policy.brackets {
            let matches = match b.up_to_minor {
                Some(cap) => taxable_income_minor <= cap,
                None => true,
            };
            if matches {
                let rate = Decimal::from_str(&b.rate).unwrap_or(Decimal::ZERO);
                let tax_dec = (Decimal::from(taxable_income_minor) * rate).round()
                    - Decimal::from(b.quick_deduction_minor);
                estimated_tax_minor = tax_dec.to_i64().unwrap_or(0).max(0);
                break;
            }
        }
    }

    Ok(TaxSimulationResult {
        tax_year,
        region: region.to_string(),
        policy_version,
        gross_income_minor,
        total_deduction_minor,
        taxable_income_minor,
        estimated_tax_minor,
        paid_tax_minor,
        balance_due_or_refund_minor: estimated_tax_minor - paid_tax_minor,
        disclaimer: "仅供参考，非正式报税结果".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::db::open_sqlite_pool;
    use tempfile::TempDir;

    #[tokio::test]
    async fn simulates_annual_tax_with_policy_version() {
        let tmp = TempDir::new().expect("tempdir");
        let pool = open_sqlite_pool(&tmp.path().join("personal.db"))
            .await
            .expect("open");

        // 120,000 CNY salary, 24,000 deduction, 60,000 standard -> 36,000 taxable -> 3% = 1,080 CNY
        create_tax_record(
            &pool,
            CreateTaxRecordInput {
                tax_year: 2026,
                tax_month: Some(12),
                kind: "salary".to_string(),
                amount_minor: 12_000_000,
                note: None,
            },
        )
        .await
        .unwrap();
        create_tax_record(
            &pool,
            CreateTaxRecordInput {
                tax_year: 2026,
                tax_month: None,
                kind: "deduction".to_string(),
                amount_minor: 2_400_000,
                note: None,
            },
        )
        .await
        .unwrap();

        let sim = simulate_annual_tax(&pool, 2026, "CN", None).await.unwrap();
        assert_eq!(sim.policy_version, "2026.1");
        assert_eq!(sim.taxable_income_minor, 3_600_000);
        assert_eq!(sim.estimated_tax_minor, 108_000);
    }
}
