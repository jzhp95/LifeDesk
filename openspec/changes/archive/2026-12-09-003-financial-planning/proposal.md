# Proposal

## Why

LifeDesk 已完成 v0.1 基础平台与 v0.2 财务记账/预算/待办日历，但个人金融管理核心模块仍处于占位状态——尤其是用户每月需要管理的信用卡额度/账单/还款（含建行等银行导出的 PDF 对账单解析）、投资持仓与定投、资产负债估值与净资产历史、房贷还款模拟与实还核对、以及公积金流水。为了交付第三阶段（v0.3 金融管理），需要建立完整的本地金融领域模型、精确 Decimal 计算与可核对的账务联动。

## What Changes

- 新增数据库向前迁移 `0003_financial_planning.sql`，创建 `credit_cards`、`card_statements`、`card_payments`、`instruments`、`investment_trades`、`quotes`、`investment_plans`、`plan_executions`、`assets`、`valuations`、`loans`、`loan_rate_changes`、`loan_payments`、`housing_events`、`exchange_rates`、`net_worth_snapshots` 表及索引。
- **信用卡管理（`CC-01`）与银行对账单解析**：支持信用卡档案（发卡行、后四位、固定/临时额度、账单日/还款日、年费减免规则）、账单周期与应还/实还状态、还款转账关联与到期提醒；并支持本地解析银行信用卡 PDF 对账单（首批覆盖中国建设银行龙卡信用卡对账单格式：提取账单日/到期日/额度/应还总额，解析 `YYYYMMDD` 交易明细、正负金额区分消费与退款/还款、多副卡后四位识别与分期“不计入账单”行过滤，幂等预览入账）。
- **投资与定投（`INV-01`、`INV-02`）**：支持标的、买卖与费用、加权平均成本、防超卖校验、分红、手工行情与定投计划/执行记录，严格分离已实现收益、未实现收益与分红/费用（行情缺失显式标注，不默认 0）。
- **资产负债与净资产（`AST-01`）**：支持房产/车辆/实物资产估值记录、按币种与可用汇率生成历史净资产快照（剔除内部重复账户/持仓），并在总览页接入真实的“净资产”、“投资收益”、“净资产趋势”与“资产构成”。
- **房贷（`LOAN-01`）**：支持等额本金/等额本息模拟（含 0 利率与末期补差）、利率变更、提前还款模拟（模拟不篡改实际）与实际还款核对。
- **公积金（`HF-01`）**：支持个人/单位缴存、提取（作为资产间转账不计入日常收入）、结息与周期计划。

## Capabilities

### New Capabilities

- `credit-cards`: 信用卡档案、账单周期与还款核对、到期提醒，以及银行 PDF 对账单（含建行龙卡格式）本地解析预览与幂等入账。
- `investments`: 投资标的、交易费用与防超卖持仓核算、分红、手工行情记录及定投计划管理。
- `assets-networth`: 资产与估值记录、汇率管理及防重复统计的净资产历史快照。
- `loans`: 房贷等额本金/本息与提前还款模拟（不改实际）、利率变更与实际还款核对。
- `housing-fund`: 住房公积金缴存、提取转账、结息记录与周期缴存计划。

### Modified Capabilities

<!-- 无既有 OpenSpec capability 需求变更 -->

## Impact

- **数据库**：新增 `src-tauri/migrations/0003_financial_planning.sql`。
- **Rust 后端**：新增 `src-tauri/src/modules/{cards,investments,assets,loans,housing}/`，引入纯 Rust 精确 `Decimal` 计算库（`rust_decimal`）与本地 PDF 文本提取依赖（用于信用卡 PDF 对账单解析，不依赖外部云服务或 OCR 上传）。
- **Vue 前端**：替换 `cards`、`investments`、`assets`、`loans`、`housing` 五个占位页，并在总览 `DashboardPage.vue` 接入净资产、投资收益、趋势图表与资产构成。
- **待确认决策**：沿用 `ADR-009` 建议基线（投资初期采用加权平均成本、房贷按日/月精度与末期补差，合同差异在 UI 显式注明）。
