use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, MathematicalOps};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::core::error::{AppError, AppResult};
use crate::modules::accounts::domain::{validate_date_ymd, AccountKind};
use crate::modules::accounts::service::get_account;
use crate::modules::investments::domain::parse_decimal;
use crate::modules::loans::domain::{
    CreateLoanInput, LoanDto, LoanPaymentDto, LoanScheduleRow, LoanSimulationResult,
    RecordLoanPaymentInput, SimulateLoanInput,
};

fn simulate_core(
    principal_minor: i64,
    annual_rate: Decimal,
    months: i64,
    method: &str,
    prepay_after_month: Option<i64>,
    prepay_amount_minor: Option<i64>,
) -> AppResult<(i64, Vec<LoanScheduleRow>)> {
    if principal_minor <= 0 || months <= 0 {
        return Err(AppError::validation(
            "principalMinor",
            "本金与期数必须大于 0",
        ));
    }
    if annual_rate < Decimal::ZERO {
        return Err(AppError::validation(
            "annualRateDecimal",
            "年利率不能为负数",
        ));
    }

    let monthly_rate = annual_rate / Decimal::from(12);
    let mut remaining = Decimal::from(principal_minor);
    let mut schedule = Vec::new();
    let mut total_interest: i64 = 0;

    let fixed_ep_principal = (Decimal::from(principal_minor) / Decimal::from(months)).round();

    let compute_equal_payment = |rem: Decimal, rem_months: i64| -> Decimal {
        if monthly_rate == Decimal::ZERO {
            (rem / Decimal::from(rem_months)).round()
        } else {
            let factor = (Decimal::ONE + monthly_rate).powi(rem_months);
            let denom = factor - Decimal::ONE;
            if denom == Decimal::ZERO {
                (rem / Decimal::from(rem_months)).round()
            } else {
                (rem * monthly_rate * factor / denom).round()
            }
        }
    };

    let mut current_annuity = if method == "equal_payment" {
        compute_equal_payment(remaining, months)
    } else {
        Decimal::ZERO
    };

    for m in 1..=months {
        if remaining <= Decimal::ZERO {
            break;
        }
        let interest = (remaining * monthly_rate).round();
        let interest_i64 = interest.to_i64().unwrap_or(0);

        let is_last = m == months;
        let principal_this = if is_last {
            remaining
        } else if method == "equal_principal" {
            fixed_ep_principal.min(remaining)
        } else {
            (current_annuity - interest)
                .max(Decimal::ZERO)
                .min(remaining)
        };

        let principal_i64 = principal_this.round().to_i64().unwrap_or(0);
        remaining -= Decimal::from(principal_i64);

        if let (Some(after_m), Some(prepay_amt)) = (prepay_after_month, prepay_amount_minor) {
            if m == after_m && prepay_amt > 0 && remaining > Decimal::ZERO {
                let applied_prepay = Decimal::from(prepay_amt).min(remaining);
                remaining -= applied_prepay;
                let rem_months = months - m;
                if method == "equal_payment" && rem_months > 0 && remaining > Decimal::ZERO {
                    current_annuity = compute_equal_payment(remaining, rem_months);
                }
            }
        }

        total_interest += interest_i64;
        schedule.push(LoanScheduleRow {
            month_index: m,
            principal_minor: principal_i64,
            interest_minor: interest_i64,
            total_payment_minor: principal_i64 + interest_i64,
            remaining_principal_minor: remaining.round().to_i64().unwrap_or(0),
        });
    }

    Ok((total_interest, schedule))
}

pub fn simulate_loan_schedule(input: SimulateLoanInput) -> AppResult<LoanSimulationResult> {
    if !matches!(input.method.as_str(), "equal_principal" | "equal_payment") {
        return Err(AppError::validation(
            "method",
            "还款方式必须为 equal_principal 或 equal_payment",
        ));
    }
    let annual_rate = parse_decimal(&input.annual_rate_decimal, "annualRateDecimal")?;
    let (baseline_interest, _) = simulate_core(
        input.principal_minor,
        annual_rate,
        input.months,
        &input.method,
        None,
        None,
    )?;

    let (total_interest, schedule) = simulate_core(
        input.principal_minor,
        annual_rate,
        input.months,
        &input.method,
        input.prepay_after_month,
        input.prepay_amount_minor,
    )?;

    Ok(LoanSimulationResult {
        total_interest_minor: total_interest,
        baseline_interest_minor: baseline_interest,
        saved_interest_minor: (baseline_interest - total_interest).max(0),
        schedule,
    })
}

pub async fn create_loan(pool: &SqlitePool, input: CreateLoanInput) -> AppResult<LoanDto> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::validation("name", "贷款名称不能为空"));
    }
    if input.principal_minor <= 0 || input.months <= 0 {
        return Err(AppError::validation(
            "principalMinor",
            "贷款本金与期数必须大于 0",
        ));
    }
    if !matches!(input.method.as_str(), "equal_principal" | "equal_payment") {
        return Err(AppError::validation("method", "无效的还款方式"));
    }
    let rate = parse_decimal(&input.annual_rate_decimal, "annualRateDecimal")?;
    if rate < Decimal::ZERO {
        return Err(AppError::validation(
            "annualRateDecimal",
            "年利率不能为负数",
        ));
    }
    let start_on = validate_date_ymd(&input.start_on, "startOn")?;

    let acc = get_account(pool, &input.account_id).await?;
    if acc.kind != AccountKind::Liability {
        return Err(AppError::validation("accountId", "贷款必须绑定负债类账户"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO loans (id, name, account_id, asset_id, principal_minor, annual_rate_decimal, months, method, start_on) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&input.account_id)
    .bind(&input.asset_id)
    .bind(input.principal_minor)
    .bind(rate.normalize().to_string())
    .bind(input.months)
    .bind(&input.method)
    .bind(&start_on)
    .execute(pool)
    .await?;

    list_loans(pool)
        .await?
        .into_iter()
        .find(|l| l.id == id)
        .ok_or_else(|| AppError::NotFound("创建贷款后读取失败".to_string()))
}

pub async fn list_loans(pool: &SqlitePool) -> AppResult<Vec<LoanDto>> {
    let rows = sqlx::query(
        r#"
        SELECT l.id, l.name, l.account_id, a.currency, l.principal_minor, l.annual_rate_decimal,
               l.months, l.method, l.start_on,
               COALESCE(SUM(lp.principal_minor), 0) AS paid_principal,
               COALESCE(SUM(lp.interest_minor), 0) AS paid_interest
        FROM loans l
        JOIN accounts a ON a.id = l.account_id
        LEFT JOIN loan_payments lp ON lp.loan_id = l.id
        GROUP BY l.id
        ORDER BY l.created_at ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let principal_minor: i64 = row.try_get("principal_minor")?;
        let paid_principal_minor: i64 = row.try_get("paid_principal")?;
        out.push(LoanDto {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            account_id: row.try_get("account_id")?,
            currency: row.try_get("currency")?,
            principal_minor,
            annual_rate_decimal: row.try_get("annual_rate_decimal")?,
            months: row.try_get("months")?,
            method: row.try_get("method")?,
            start_on: row.try_get("start_on")?,
            remaining_principal_minor: (principal_minor - paid_principal_minor).max(0),
            paid_principal_minor,
            paid_interest_minor: row.try_get("paid_interest")?,
        });
    }
    Ok(out)
}

pub async fn record_loan_payment(
    pool: &SqlitePool,
    input: RecordLoanPaymentInput,
) -> AppResult<LoanPaymentDto> {
    let paid_on = validate_date_ymd(&input.paid_on, "paidOn")?;
    if input.principal_minor < 0 || input.interest_minor < 0 || input.fee_minor < 0 {
        return Err(AppError::validation("principalMinor", "还款金额不能为负数"));
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO loan_payments (id, loan_id, paid_on, principal_minor, interest_minor, fee_minor) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&input.loan_id)
    .bind(&paid_on)
    .bind(input.principal_minor)
    .bind(input.interest_minor)
    .bind(input.fee_minor)
    .execute(pool)
    .await?;

    Ok(LoanPaymentDto {
        id,
        loan_id: input.loan_id,
        paid_on,
        principal_minor: input.principal_minor,
        interest_minor: input.interest_minor,
        fee_minor: input.fee_minor,
    })
}

pub async fn list_loan_payments(
    pool: &SqlitePool,
    loan_id: &str,
) -> AppResult<Vec<LoanPaymentDto>> {
    let rows = sqlx::query(
        "SELECT id, loan_id, paid_on, principal_minor, interest_minor, fee_minor FROM loan_payments WHERE loan_id = ? ORDER BY paid_on DESC",
    )
    .bind(loan_id)
    .fetch_all(pool)
    .await?;

    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(LoanPaymentDto {
            id: row.try_get("id")?,
            loan_id: row.try_get("loan_id")?,
            paid_on: row.try_get("paid_on")?,
            principal_minor: row.try_get("principal_minor")?,
            interest_minor: row.try_get("interest_minor")?,
            fee_minor: row.try_get("fee_minor")?,
        });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t10_zero_rate_and_prepayment_settle_exact_zero() {
        let zero_rate = simulate_loan_schedule(SimulateLoanInput {
            principal_minor: 12_000_000, // 120,000.00
            annual_rate_decimal: "0".to_string(),
            months: 12,
            method: "equal_payment".to_string(),
            prepay_after_month: None,
            prepay_amount_minor: None,
        })
        .unwrap();

        assert_eq!(zero_rate.total_interest_minor, 0);
        let sum_principal: i64 = zero_rate.schedule.iter().map(|r| r.principal_minor).sum();
        assert_eq!(sum_principal, 12_000_000);
        assert_eq!(
            zero_rate.schedule.last().unwrap().remaining_principal_minor,
            0
        );

        let prepay = simulate_loan_schedule(SimulateLoanInput {
            principal_minor: 100_000_000, // 1,000,000.00
            annual_rate_decimal: "0.036".to_string(),
            months: 120,
            method: "equal_payment".to_string(),
            prepay_after_month: Some(12),
            prepay_amount_minor: Some(20_000_000),
        })
        .unwrap();

        assert!(prepay.saved_interest_minor > 0);
        assert_eq!(prepay.schedule.last().unwrap().remaining_principal_minor, 0);
    }
}
