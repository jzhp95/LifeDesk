# Tasks

## 1. 数据库迁移（0005）

- [x] 1.1 编写 `src-tauri/migrations/0005_automation.sql`（创建 `job_runs` 表及唯一索引 `(job_name, occurrence_key)`），编写迁移测试验证连续迁移 `0001 -> 0005` 成功。

## 2. 可选自动化调度与行情 Provider（AUTO-01）

- [x] 2.1 在 `src-tauri/src/modules/automation/` 实现联网总开关（默认关闭）、`QuoteProvider` 超时与校验合同、失败保留上次有效行情逻辑以及基于 `job_runs` 的幂等调度与重试日志，编写 mock Provider 集成测试覆盖 `T06`、`T11`、`T14`。

## 3. 只读报告与 AI/MCP 授权边界（AI-01）

- [x] 3.1 在 `src-tauri/src/modules/ai/` 实现本地只读财务/生活摘要报告生成与显式写入确认闸门（拒绝未授权写入并记录 `audit_events`），编写权限与隐私测试验证 `T14`。
- [x] 3.2 在 `SettingsPage.vue` 增加“可选联网开关”、“调度任务日志”与“只读报告/AI 授权边界”管理面板，验证 `pnpm typecheck` 与 `pnpm test`。

## 4. 阶段集成验证与进度同步

- [x] 4.1 运行全量质量门禁（`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`），记录结果并更新 [PROGRESS.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/PROGRESS.md)。
