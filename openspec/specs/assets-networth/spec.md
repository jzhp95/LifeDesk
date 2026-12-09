# assets-networth Specification

## Purpose

提供房产、车辆、实物资产与负债的估值记录、本地汇率管理以及防重复统计的净资产历史快照能力，支撑总览页的净资产与趋势展示。

## Requirements

### Requirement: Asset registry and valuation history
系统 SHALL 支持创建、编辑与归档资产项目（房产、车辆、实物等）并按估值日期记录估值历史，且 MUST 支持关联账务账户以避免净资产重复计算。

#### Scenario: Record periodic asset valuation
- **WHEN** 用户为已登记房产录入一条新的估值记录
- **THEN** 系统保存该估值历史并更新最新资产参考价值，原有估值记录保留可追溯

### Requirement: Deduplicated net worth snapshot and coverage disclosure
系统 SHALL 基于纳入统计的资产总额减去负债总额生成净资产快照（剔除已关联账户的重复金额与投资成本重复计入），仅汇总具备可用换算率的币种，并 MUST 在快照中显式披露未纳入统计的币种或缺失估值项目。

#### Scenario: Missing exchange rate excludes foreign currency with disclosure
- **WHEN** 用户持有 USD 账户但未录入 USD 对基准币种 CNY 的汇率
- **THEN** 生成 CNY 净资产快照时不以默认汇率强行折算 USD，并在覆盖说明中显式标注未折算币种
