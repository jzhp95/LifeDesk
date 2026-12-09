# loans Specification

## Purpose

提供房贷等额本金/等额本息与提前还款模拟测算（含 0 利率与末期补差）、利率变更记录以及实际还款核对能力，确保模拟测算不篡改实际还款记录。

## Requirements

### Requirement: Equal principal and equal payment simulation
系统 SHALL 使用精确 `Decimal` 计算等额本金与等额本息还款计划（支持年利率为 0 的情形，且最后一期自动补齐舍入尾差使剩余本金精准结清至 0），并将合同日计息与银行舍入差异在界面注明。

#### Scenario: Zero-interest and final-installment settlement
- **WHEN** 用户模拟一笔本金 120,000.00、期限 12 个月、年利率 0% 的等额本息或等额本金贷款
- **THEN** 每期本金合计等于 120,000.00，第 12 期完成后剩余本金精确为 0

### Requirement: Prepayment simulation without mutating actual records
系统 SHALL 支持录入利率变更与提前还款模拟方案，模拟计算 MUST NOT 修改或覆盖已录入的实际还款记录（`loan_payments`）。

#### Scenario: Run prepayment simulation preserves actual payments
- **WHEN** 用户在已录入 3 期实际还款的房贷上运行提前还款 100,000.00 的模拟
- **THEN** 界面展示模拟节省利息与新还款计划，数据库中的实际还款记录保持完全不变
