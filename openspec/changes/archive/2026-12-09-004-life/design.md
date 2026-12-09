# Design

## Context

`001-foundation` ~ `003-financial-planning` 已规划并落地核心财务与资产体系。本设计覆盖第四阶段（v0.4 生活管理：`SUB-01`、`TAX-01`、`CAR-01`、`HEALTH-01`），全部数据与计算均本地离线执行。

## Goals / Non-Goals

**Goals:**
- 通过 `0004_life.sql` 引入订阅、个税、车辆、健康相关 7 张表。
- 复用既有 `reminders` 幂等补偿机制、`sanitize_csv_text` 导出防注入工具与 `rust_decimal` 精确计算。
- 替换前端 `subscriptions`、`tax`、`vehicles`、`health` 四个占位页。

**Non-Goals:**
- 不接入手表/手环蓝牙同步或在线医疗平台。
- 不提供自动扣款或税务局在线申报接口。

## Decisions

### 1. 订阅年度成本折算口径
- **决策**：`subscriptions.rule_json` 支持 `monthly`（×12）、`yearly`（×1）、`quarterly`（×4）、`weekly`（×52）及 `custom_days`（`365 / days`），使用 `rust_decimal` 计算年度等效成本后四舍五入到分，且按币种分别汇总。

### 2. 个税政策参数内置与版本化（`TAX-01`）
- **决策**：`0004_life.sql` 内置中国大陆现行综合所得年度 7 级超额累进税率参数作为默认政策种子（`tax_year = 2026`, `region = 'CN'`, `version = '2026.1'`），同时支持用户新增或切换不同年度/版本参数；模拟结果返回使用的 `policy_version` 并展示免责声明。

### 3. 油耗计算防异常口径（`CAR-01`）
- **决策**：按 `occurred_on` 与 `odometer_km_decimal` 排序加油记录；仅当相邻两条加油记录均包含有效 `odometer_km_decimal` 且后一条里程严格大于前一条（`delta_km > 0`），且后一条包含 `liters_decimal > 0` 时，才计入平均百公里油耗 `liters / delta_km * 100`。

## Risks / Trade-offs

- **[税法政策随年份调整]** → 通过 `tax_policies` 表按 `(tax_year, region, version)` 存储 JSON 参数，政策变化时只需新增版本记录而不修改历史模拟代码。

## Migration Plan

1. 新增 `src-tauri/migrations/0004_life.sql`，按序追加在 `0003_financial_planning.sql` 之后。
