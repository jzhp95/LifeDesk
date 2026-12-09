# Proposal

## Why

LifeDesk 已完成 v0.1 基础平台（`001-foundation`），具备桌面壳、SQLite 迁移、账户管理与一致性备份恢复能力，但尚不支持日常收支记账、分类预算、批量导入导出、待办任务与日历提醒。为了交付第二阶段（v0.2 财务与待办），需要建立复式记账内核、预算控制、文件导入导出及周期任务与日历聚合能力，使单机用户能够完整记录日常财务与待办事项。

## What Changes

- 新增数据库向前迁移 `0002_finance_tasks.sql`，扩展 `journal_entries`（关联分类），新增 `categories`、`tags`、`entry_tags`、`budgets`、`tasks`、`reminders` 表与索引。
- 实现简化复式记账内核（收入、支出、内部转账、退款、历史分录冲正），强制按币种借贷平衡，确保内部转账与信用卡还款不重复计入日常收支。
- 实现分类（支持父子层级与归档）及月/年分类预算管理（已用、剩余、超支统计）。
- 实现 CSV/XLSX 导入预检（列映射、错误行定位、基于 `source_key` 去重与整批事务提交）及防公式注入的 CSV 与 JSON 导出。
- 实现待办任务（优先级、子任务、截止日期、完成/归档、搜索、重复规则含月末边界）及启动时到期提醒补偿（幂等不重复）。
- 实现日历月/周视图，聚合待办与到期提醒并支持点击跳转至来源模块；同时在总览页接入真实的“本月结余 / 本月支出 / 最近交易 / 近期事项”（无数据时仍保留空态）。
- 非本阶段范围：信用卡账单、投资持仓、房贷、公积金、订阅、个税、车辆、健康与在线自动同步仍保持占位，不在此变更中实现。

## Capabilities

### New Capabilities

- `finance-ledger`: 复式记账流水（收入、支出、内部转账、退款、冲正）、分类与标签管理以及月度收支统计口径。
- `budgets`: 月度与年度分类预算设置、已用/剩余/超支额度计算与期间筛选。
- `data-import-export`: CSV/XLSX 账单导入预览、列映射、错误行定位、幂等去重与 CSV/JSON 安全导出。
- `tasks-reminders`: 待办任务（优先级、子任务、搜索、归档、跨月重复规则）与启动到期提醒补偿。
- `calendar-view`: 月/周日历视图聚合任务与提醒事项，支持来源跳转与完成状态联动。

### Modified Capabilities

<!-- 无既有 OpenSpec capability 需求变更 -->

## Impact

- **数据库**：新增 `src-tauri/migrations/0002_finance_tasks.sql`（只向前迁移，兼容已有 `0001_foundation.sql` 数据）。
- **Rust 后端**：新增 `src-tauri/src/modules/{finance,budgets,imports,tasks,calendar}/` 及相关 IPC commands、单元测试与 SQLite 集成测试；引入 CSV/XLSX 解析依赖（经许可与稳定性核验）。
- **Vue 前端**：将 `src/features/{finance,tasks,calendar}/` 替换原有占位页，更新 `DashboardPage.vue` 接入真实月度收支与近期事项。
- **待确认决策**：沿用 `ADR-007` 建议基线（月末重复规则取当月最后一天；漏执行补偿只生成提醒不自动交易），在设计文档中明确记录。
