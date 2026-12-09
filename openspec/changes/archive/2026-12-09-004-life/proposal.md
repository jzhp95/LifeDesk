# Proposal

## Why

LifeDesk 已完成基础平台（v0.1）、财务记账与待办（v0.2）及金融管理（v0.3），日常导航栏中的“订阅”、“个税”、“车辆”、“健康”模块仍处于占位状态。为了交付第四阶段（v0.4 生活管理），需要提供周期订阅成本核算、个税年度政策参数模拟、车辆油耗/维保记录与健康指标离线跟踪能力。

## What Changes

- 新增数据库向前迁移 `0004_life.sql`，创建 `subscriptions`、`tax_records`、`tax_policies`、`vehicles`、`vehicle_events`、`health_metrics`、`health_records` 表及索引。
- **订阅（`SUB-01`）**：支持周期订阅（月/年/自定义天）、金额与币种、续费日期、自动续费状态、年度折算成本与到期提醒补偿（提醒不自动扣款）。
- **个税（`TAX-01`）**：支持工资、奖金、专项附加扣除与已缴税额记录，基于版本化年度政策参数（`tax_policies`）运行个税试算与汇算模拟，显式标注政策版本号与“非正式报税”声明。
- **车辆（`CAR-01`）**：支持车辆档案（可关联实物资产）、加油（里程/升数/金额）、维保、保险与年检记录，按相邻有效里程计算百公里油耗与养护成本，支持关联记账并生成保险/年检提醒。
- **健康（`HEALTH-01`）**：支持体重、运动及自定义健康指标与时序记录、趋势查看及离线 CSV/JSON 导出（明确标注非医疗诊断）。

## Capabilities

### New Capabilities

- `subscriptions`: 周期订阅管理、年度成本统计与幂等续费提醒（不自动扣款）。
- `income-tax`: 个税收入/扣除/已缴记录与基于版本化年度政策参数的汇算模拟。
- `vehicles`: 车辆档案、加油油耗（按有效里程）、维保保险年检与到期提醒联动。
- `health-metrics`: 自定义健康指标、时序记录、趋势统计与离线安全导出。

### Modified Capabilities

<!-- 无既有 OpenSpec capability 需求变更 -->

## Impact

- **数据库**：新增 `src-tauri/migrations/0004_life.sql`。
- **Rust 后端**：新增 `src-tauri/src/modules/{subscriptions,tax,vehicles,health}/`，联动既有 `reminders` 与 `finance` 记账能力。
- **Vue 前端**：替换 `subscriptions`、`tax`、`vehicles`、`health` 四个占位页。
