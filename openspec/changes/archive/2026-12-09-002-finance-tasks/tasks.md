# Tasks

## 1. 数据库迁移与基础依赖

- [x] 1.1 在 `src-tauri/Cargo.toml` 引入并锁定纯 Rust `csv` 与 `calamine` 依赖，编写 `src-tauri/migrations/0002_finance_tasks.sql`（重建扩展 `journal_entries`，新增 `categories`、`tags`、`entry_tags`、`budgets`、`tasks`、`reminders` 及索引），编写集成测试验证从 `0001` 升级迁移幂等且保留历史数据。

## 2. 复式记账内核、分类标签与流水（FIN-01）

- [x] 2.1 在 `src-tauri/src/modules/finance/` 实现分类与标签管理（CRUD、父子层级、归档）以及复式分录服务（收入、支出、同币种内部转账、退款、冲正），强制同币种借贷平衡与整数溢出校验，编写 Rust 单元与 SQLite 集成测试覆盖 `T01`、`T02`、`T03`、`T04`、`T05`。
- [x] 2.2 暴露财务分类、标签、分录查询/筛选/录入/退款/冲正 IPC 命令，并在前端实现 `src/features/finance/` 页面（收支/转账录入抽屉、流水筛选表格、冲正与退款操作），验证 `pnpm typecheck`、`pnpm test` 与 `cargo test`。

## 3. 分类预算（FIN-02）

- [x] 3.1 在 `src-tauri/src/modules/budgets/` 实现月/年分类预算设置与已用/剩余/超支计算服务（扣除退款与冲正、排除转账），暴露 IPC 并在前端财务/预算视图展示进度与超支提示，编写集成测试验证预算计算准确性。

## 4. 数据导入预览与安全导出（IMP-01）

- [x] 4.1 在 `src-tauri/src/modules/imports/` 实现 CSV/XLSX 解析预览、列映射校验、错误行定位、基于 `source_key` 的幂等去重与整批事务提交，以及防公式注入的 CSV 与带版本元数据的 JSON 导出，编写集成测试覆盖 `T06`（重复导入幂等与错误回滚）及公式注入防护。
- [x] 4.2 在前端财务页面接入导入预览向导（映射、错误行展示、确认提交）与导出操作（CSV/JSON），验证前端校验与端到端交互。

## 5. 待办任务与日历提醒（TASK-01, CAL-01）

- [x] 5.1 在 `src-tauri/src/modules/tasks/` 与 `calendar/` 实现待办任务（优先级、子任务、搜索、归档、完成/撤销）、`anchorDay` 月末安全重复规则及启动到期提醒幂等补偿服务，编写单元与集成测试覆盖 `T06`（重启提醒幂等）与 `T07`（1 月 31 日及闰年 2 月边界）。
- [x] 5.2 实现前端 `src/features/tasks/` 与 `src/features/calendar/` 页面（月/周视图切换、当天高亮、任务完成撤销、来源跳转）并更新 `DashboardPage.vue` 接入真实月度结余/支出/近期事项，验证前端测试与 `pnpm build`。

## 6. 阶段集成验证与进度同步

- [x] 6.1 运行全量质量门禁（`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`），记录结果并更新 [PROGRESS.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/PROGRESS.md)（标注 Windows 实机验收待测）。
