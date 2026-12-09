use std::collections::HashMap;

use sha2::{Digest, Sha256};

use crate::core::error::{AppError, AppResult};
use crate::modules::cards::domain::{
    ParsedStatementHeader, ParsedStatementPreview, ParsedStatementTx,
};
use crate::modules::imports::service::parse_decimal_to_minor_str;

const MAX_PDF_BYTES: usize = 20 * 1024 * 1024;

pub fn extract_pdf_text(bytes: &[u8]) -> AppResult<String> {
    if bytes.len() > MAX_PDF_BYTES {
        return Err(AppError::validation("file", "PDF 文件大小不能超过 20 MB"));
    }
    let text = pdf_extract::extract_text_from_mem(bytes)
        .map_err(|e| AppError::validation("file", format!("解析 PDF 失败: {e}")))?;
    if text.trim().is_empty() {
        return Err(AppError::validation(
            "file",
            "未检测到 PDF 文字层（可能是纯扫描图片），请上传原生电子 PDF 或 CSV/XLSX 对账单",
        ));
    }
    Ok(text)
}

fn yyyymmdd_to_ymd(raw: &str) -> Option<String> {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() != 8 {
        return None;
    }
    let y = &digits[0..4];
    let m = &digits[4..6];
    let d = &digits[6..8];
    let formatted = format!("{y}-{m}-{d}");
    if chrono::NaiveDate::parse_from_str(&formatted, "%Y-%m-%d").is_ok() {
        Some(formatted)
    } else {
        None
    }
}

fn extract_cycle(text: &str) -> (Option<String>, Option<String>) {
    for token in text.split_whitespace() {
        if token.len() == 17 && token.as_bytes()[8] == b'-' {
            let parts: Vec<&str> = token.split('-').collect();
            if parts.len() == 2 {
                if let (Some(s), Some(e)) = (yyyymmdd_to_ymd(parts[0]), yyyymmdd_to_ymd(parts[1])) {
                    return (Some(s), Some(e));
                }
            }
        }
    }
    (None, None)
}

fn find_first_ymd_near(lines: &[&str], keywords: &[&str]) -> Option<String> {
    for (idx, line) in lines.iter().enumerate() {
        if keywords.iter().any(|k| line.contains(k)) {
            for offset in 0..=2 {
                if let Some(target) = lines.get(idx + offset) {
                    for tok in target.split_whitespace() {
                        if tok.len() == 8 && tok.bytes().all(|b| b.is_ascii_digit()) {
                            if let Some(ymd) = yyyymmdd_to_ymd(tok) {
                                return Some(ymd);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

fn find_amount_near(lines: &[&str], keywords: &[&str], currency: &str) -> Option<i64> {
    for (idx, line) in lines.iter().enumerate() {
        if keywords.iter().any(|k| line.contains(k)) {
            for offset in 0..=2 {
                if let Some(target) = lines.get(idx + offset) {
                    let tokens: Vec<&str> = target.split_whitespace().collect();
                    for tok in tokens.iter().rev() {
                        if let Ok(minor) = parse_decimal_to_minor_str(tok, currency) {
                            return Some(minor);
                        }
                    }
                }
            }
        }
    }
    None
}

fn parse_tx_line(raw_line: &str) -> Option<(String, String, String, String, String, i64)> {
    let trimmed = raw_line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let has_star = trimmed.starts_with('*');
    let clean = trimmed.trim_start_matches('*').trim();
    let tokens: Vec<&str> = clean.split_whitespace().collect();
    if tokens.len() < 8 {
        return None;
    }

    let t_date = yyyymmdd_to_ymd(tokens[0])?;
    let p_date = yyyymmdd_to_ymd(tokens[1])?;
    let last4 = tokens[2];
    if last4.len() != 4 || !last4.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }

    // Tail format: ... <trans_curr> <trans_amt> <sett_curr> <sett_amt>
    let n = tokens.len();
    let sett_amt_str = tokens[n - 1];
    let sett_curr = tokens[n - 2];
    let _trans_amt_str = tokens[n - 3];
    let trans_curr = tokens[n - 4];

    if sett_curr.len() != 3
        || !sett_curr.bytes().all(|b| b.is_ascii_uppercase())
        || trans_curr.len() != 3
        || !trans_curr.bytes().all(|b| b.is_ascii_uppercase())
    {
        return None;
    }

    let sett_minor = parse_decimal_to_minor_str(sett_amt_str, sett_curr).ok()?;
    let mut desc = tokens[3..(n - 4)].join(" ");
    if has_star && !desc.starts_with('*') {
        desc = format!("*{desc}");
    }

    Some((
        t_date,
        p_date,
        last4.to_string(),
        desc,
        sett_curr.to_string(),
        sett_minor,
    ))
}

pub fn parse_ccb_statement_text(text: &str, card_id: &str) -> AppResult<ParsedStatementPreview> {
    let lines: Vec<&str> = text.lines().collect();
    let (period_start, period_end) = extract_cycle(text);
    let statement_date = find_first_ymd_near(&lines, &["本期账单日", "Statement Date"])
        .or_else(|| period_end.clone());
    let due_on = find_first_ymd_near(&lines, &["本期到期还款日", "Payment Due Date"]);
    let credit_limit_minor = find_amount_near(&lines, &["授信额度", "Credit Limit"], "CNY");
    let new_balance_minor = find_amount_near(&lines, &["本期全部应还款额", "New Balance"], "CNY");
    let min_payment_minor = find_amount_near(&lines, &["最低还款额", "Min. Payment"], "CNY");

    let mut transactions = Vec::new();
    let mut occ_map: HashMap<String, usize> = HashMap::new();
    let mut expense_count = 0usize;
    let mut refund_count = 0usize;
    let mut repayment_count = 0usize;
    let mut ignored_count = 0usize;

    for (idx, line) in lines.iter().enumerate() {
        let Some((t_date, p_date, last4, desc, curr, sett_minor)) = parse_tx_line(line) else {
            continue;
        };

        let classified_kind = if desc.starts_with('*') || desc.contains("不计入账单") {
            ignored_count += 1;
            "ignored_summary".to_string()
        } else if sett_minor < 0 && (desc.contains("银联入账") || desc.contains("还款")) {
            repayment_count += 1;
            "repayment".to_string()
        } else if sett_minor < 0 {
            refund_count += 1;
            "refund".to_string()
        } else {
            expense_count += 1;
            "expense".to_string()
        };

        let sig = format!("{card_id}|{t_date}|{p_date}|{last4}|{sett_minor}|{desc}");
        let occ = occ_map.entry(sig.clone()).or_insert(0);
        *occ += 1;

        let mut hasher = Sha256::new();
        hasher.update(format!("ccb|{sig}|{occ}"));
        let source_key = format!("ccb_{}", hex::encode(hasher.finalize()));

        transactions.push(ParsedStatementTx {
            line_number: idx + 1,
            trade_date: t_date,
            post_date: p_date,
            card_last4: last4,
            description: desc,
            currency: curr,
            amount_minor: sett_minor.abs(),
            classified_kind,
            source_key,
        });
    }

    Ok(ParsedStatementPreview {
        header: ParsedStatementHeader {
            issuer: "中国建设银行".to_string(),
            statement_date,
            period_start,
            period_end,
            due_on,
            credit_limit_minor,
            new_balance_minor,
            min_payment_minor,
        },
        transactions,
        expense_count,
        refund_count,
        repayment_count,
        ignored_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ccb_statement_header_and_classifies_lines() {
        let sample = r#"
龙卡信用卡对账单 (Credit Card Statement)
本期账单日 Statement Date 20261127
授信额度 Credit Limit CNY 50000.00
账单周期 Statement Cycle 20261028-20261127
本期到期还款日 Payment Due Date 20261216
最低还款额 Min. Payment 1019.71
本期全部应还款额 New Balance 10624.15
20261029 20261029 4961 支付宝-瑞幸咖啡科技(海南)有限公司 CNY 0.01 CNY 0.01
20261106 20261107 4961 支付宝-支付宝-消费 CNY -253.80 CNY -253.80
*20261111 20261111 4961 分期金额(不计入账单)银联-京东 CNY 973.00 CNY 973.00
20261113 20261113 4961 银联入账 徐松 3706 CNY -2622.15 CNY -2622.15
20261127 20261127 4961 商户分期10/12:银联-北京京东世纪 CNY 308.25 CNY 308.25
"#;

        let preview = parse_ccb_statement_text(sample, "card-1").expect("parse ccb");
        assert_eq!(preview.header.statement_date.as_deref(), Some("2026-11-27"));
        assert_eq!(preview.header.period_start.as_deref(), Some("2026-10-28"));
        assert_eq!(preview.header.period_end.as_deref(), Some("2026-11-27"));
        assert_eq!(preview.header.due_on.as_deref(), Some("2026-12-16"));
        assert_eq!(preview.header.credit_limit_minor, Some(5_000_000));
        assert_eq!(preview.header.new_balance_minor, Some(1_062_415));
        assert_eq!(preview.header.min_payment_minor, Some(101_971));

        assert_eq!(preview.transactions.len(), 5);
        assert_eq!(preview.expense_count, 2);
        assert_eq!(preview.refund_count, 1);
        assert_eq!(preview.ignored_count, 1);
        assert_eq!(preview.repayment_count, 1);
    }
}
