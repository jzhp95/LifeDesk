# Design

## Context

`001-foundation` 已完成并归档，当前数据库迁移停留在 `0001_foundation.sql`（含 `settings`、`accounts`、`journal_entries`、`postings`、`audit_events`）。本设计为阶段 2（v0.2 财务与待办）提供数据库演进、Rust 领域服务、导入导出与前端交互方案。

## Goals / Non-Goals

**Goals:**
- 在不破坏已有 `0001_foundation` 账户与期初分录的前提下，通过向前迁移 `0002_finance_tasks.sql` 引入分类、标签、预算、待办与提醒表。
- 用 Rust 事务保障复式记账借贷平衡、冲正不可变性、批量导入幂等性与跨月重复任务无漂移。
- 替换前端 `finance`、`tasks`、`calendar` 占位页，并在 `DashboardPage.vue` 接入真实的月度收支与近期事项。

**Non-Goals:**
- 不实现信用卡账单周期、投资持仓、房贷、公积金或跨币种自动汇率换算（留待 v0.3）。
- 不做后台守护进程轮询，提醒补偿仅在应用启动与任务/调度触发时执行。

## Decisions

### 1. `0002_finance_tasks.sql` 迁移与 `journal_entries` 约束扩展
- **决策**：由于 SQLite 不支持直接修改列级 `CHECK` 约束，且 `0001_foundation.sql` 中 `journal_entries.kind` 仅允许 `('opening', 'adjustment', 'general')`，`0002_finance_tasks.sql` 将在迁移事务内采用 SQLite 标准表重建步骤为 `journal_entries` 增加 `category_id` 列并扩展 `kind` 为 `('opening', 'adjustment', 'income', 'expense', 'transfer', 'refund', 'reversal', 'general')`，同时创建 `categories`、`tags`、`entry_tags`、`budgets`、`tasks`、`reminders` 及索引。
- **理由**：保证已有 `0001` 数据零丢失且严格受数据库约束保护。

### 2. 简化复式记账与系统收支清算账户
- **决策**：普通支出/收入分录绑定 `journal_entries.category_id`，资金腿记入用户选择的资产/负债账户，另一腿自动记入同币种系统收支清算账户（`sys_income_<CUR>` / `sys_expense_<CUR>`，`is_system = 1`）；内部转账仅在两个用户资产/负债账户之间生成双边 `postings`，`category_id` 为空。
- **理由**：前端只需选择“账户 + 分类”，而底层每笔分录严格满足同币种 `SUM(postings.amount_minor) = 0`，内部转账与后续还卡天然不计入日常收支统计。

### 3. 退款与冲正模型
- **决策**：已过账分录禁止直接修改金额或物理删除。冲正生成 `kind = 'reversal'`、`reversal_of = <原分录ID>` 的等额反向分录；退款生成 `kind = 'refund'`、`reversal_of = <原支出分录ID>` 的分录并沿用原支出分类，使预算与月度支出净额准确扣减。

### 4. CSV/XLSX 导入与安全导出
- **决策**：Rust 后端使用纯 Rust 库（`csv` 与 `calamine`）解析文件，限制单文件最大体积（如 20 MB）防止内存耗尽；通过前端选择文件或安全导入路径传入预览。导出文件写入 `DataPaths.exports_dir`，CSV 文本列对 `=`、`+`、`-`、`@`、`\t`、`\r` 前缀加单引号转义，数值金额列单独格式化不触发公式转义。

### 5. 月末重复规则（`ADR-007` 基线）
- **决策**：`tasks.recurrence_json` 显式保存 `anchorDay`（例如 `31`）与周期类型（`daily`/`weekly`/`monthly`/`yearly`）。计算下一期日期时基于 `anchorDay` 与目标年月最大天数取 `min(anchorDay, days_in_month)`，避免 `1月31日 -> 2月28日 -> 3月28日` 的日期漂移。

## Risks / Trade-offs

- **[SQLite 重建 `journal_entries` 期间外键关联]** → 迁移前确保关闭并发写入，按 SQLite 官方流程在迁移内临时关闭 `foreign_keys`、重建并校验 `PRAGMA foreign_key_check` 后恢复开启。
- **[导入大文件阻塞 UI]** → 解析与校验放在 Rust `tokio::task::spawn_blocking` 异步执行，并按批次事务提交。
- **[跨币种月度汇总]** → 本阶段仅按 `base_currency`（默认 `CNY`）汇总月度收支与预算，其他币种分录在界面显式标注分币种统计或未折算提示。

## Migration Plan

1. 新增 `src-tauri/migrations/0002_finance_tasks.sql`，按序追加在 `0001_foundation.sql` 之后。
2. 编写集成测试：先在临时库写入 `0001` 账户与期初分录，再执行 `0002` 迁移，验证历史分录完整保留且新约束生效。
