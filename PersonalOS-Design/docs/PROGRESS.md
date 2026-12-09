# 进度
- 设计交付基线：已整理产品、架构、参考模型、交互原型、分阶段规格。
- 生产代码：已完成 v0.1 (`001-foundation`) 技术栈搭建与核心垂直切片。

## 2026-12-09 · 004-life & 005-automation（v0.4 生活管理 & v0.5 可选自动化与只读 AI/MCP）
- **已完成任务**：`004-life`（6/6）与 `005-automation`（5/5）全部完成并归档；所有侧栏模块占位页已全部替换为正式实现，同时优化了信用卡/贷款创建时自动新建并绑定负债账户的体验。
- **主要变更文件**：
  - 数据库迁移：`src-tauri/migrations/0004_life.sql`、`src-tauri/migrations/0005_automation.sql`
  - Rust 后端：`src-tauri/src/modules/{subscriptions,tax,vehicles,health,automation,ai}/`、`src-tauri/src/lib.rs`
  - Vue 前端：`src/features/{subscriptions,tax,vehicles,health}/`、`src/features/settings/SettingsPage.vue`、`src/features/cards/CardsPage.vue`、`src/features/loans/LoansPage.vue`、`src/app/router.ts`
- **验证命令与实际结果（macOS Apple Silicon）**：
  - `pnpm lint`：通过（exit code 0）
  - `pnpm typecheck`：通过（exit code 0）
  - `pnpm test`：通过（3 个测试文件，6 个测试全部通过）
  - `pnpm build`：通过（`vite build` 生成 `dist/`，exit code 0）
  - `cargo fmt --check`：通过（exit code 0）
  - `cargo clippy --all-targets -- -D warnings`：通过（0 warnings，exit code 0）
  - `cargo test`：通过（25 个 Rust 单元与 SQLite 集成测试全部通过，覆盖 `T01`–`T14` 逻辑）
- **未验证项**：
  - Windows x64 安装包（NSIS EXE/MSI）构建与 `T12` 真机安装/升级/托盘/自启动验收（macOS 环境不可替代 Windows 实测）。

## 2026-12-09 · 003-financial-planning（v0.3 金融管理）
- **已完成任务**：`1.1` ~ `6.1`（OpenSpec `openspec/changes/003-financial-planning/` 9/9 任务全部完成）
- **主要变更文件**：
  - 数据库迁移与依赖：`src-tauri/Cargo.toml`（引入 `rust_decimal`、`pdf-extract`）、`src-tauri/migrations/0003_financial_planning.sql`
  - Rust 后端：`src-tauri/src/modules/{cards,investments,assets,loans,housing}/`（含建行龙卡 PDF 对账单解析器）、`src-tauri/src/lib.rs`
  - Vue 前端：`src/features/{cards,investments,assets,loans,housing}/`、`src/features/dashboard/DashboardPage.vue`、`src/app/router.ts`、`src/shared/types/ipc.ts`
- **验证命令与实际结果（macOS Apple Silicon）**：
  - `pnpm lint`：通过（exit code 0）
  - `pnpm typecheck`：通过（exit code 0）
  - `pnpm test`：通过（3 个测试文件，6 个测试全部通过）
  - `pnpm build`：通过（`vite build` 生成 `dist/`，exit code 0）
  - `cargo fmt --check`：通过（exit code 0）
  - `cargo clippy --all-targets -- -D warnings`：通过（0 warnings，exit code 0）
  - `cargo test`：通过（20 个 Rust 单元与 SQLite 集成测试全部通过，覆盖 `T01`–`T11`）
- **未验证项**：
  - 真实建行导出 PDF 二进制文件在实机窗口的端到端解析效果（当前单元测试已覆盖脱敏建行账单文本样本）。
  - Windows x64 安装包构建与真机验收（`T12`）。

## 2026-12-08 · 002-finance-tasks（v0.2 财务与待办）
- **已完成任务**：`1.1` ~ `6.1`（OpenSpec `openspec/changes/002-finance-tasks/` 8/8 任务全部完成）
- **主要变更文件**：
  - 数据库迁移与依赖：`src-tauri/Cargo.toml`（引入 `csv`、`calamine`）、`src-tauri/migrations/0002_finance_tasks.sql`
  - Rust 后端：`src-tauri/src/modules/{finance,budgets,imports,tasks}/`、`src-tauri/src/lib.rs`
  - Vue 前端：`src/features/{finance,tasks,calendar}/`、`src/features/dashboard/DashboardPage.vue`、`src/app/router.ts`、`src/shared/types/ipc.ts`
- **验证命令与实际结果（macOS Apple Silicon）**：
  - `pnpm lint`：通过（exit code 0）
  - `pnpm typecheck`：通过（exit code 0）
  - `pnpm test`：通过（3 个测试文件，6 个测试全部通过）
  - `pnpm build`：通过（`vite build` 生成 `dist/`，exit code 0）
  - `cargo fmt --check`：通过（exit code 0）
  - `cargo clippy --all-targets -- -D warnings`：通过（0 warnings，exit code 0）
  - `cargo test`：通过（14 个 Rust 单元与 SQLite 集成测试全部通过，覆盖 `T01`–`T09`）
- **未验证项**：
  - Windows x64 安装包构建与真机验收（`T12`）。

## 2026-12-08 · 001-foundation（v0.1 基础平台）
- **已完成任务**：`1.1` ~ `6.1`（OpenSpec `openspec/changes/001-foundation/` 11/11 任务全部完成）
- **主要变更文件**：
  - 工程与配置：`package.json`、`pnpm-workspace.yaml`、`tsconfig.json`、`vite.config.ts`、`eslint.config.mjs`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、`src-tauri/capabilities/default.json`
  - Rust 后端：`src-tauri/src/core/{db,error,paths,state}.rs`、`src-tauri/migrations/0001_foundation.sql`、`src-tauri/src/modules/accounts/`、`src-tauri/src/modules/settings/`、`src-tauri/src/infra/backup.rs`、`src-tauri/src/lib.rs`
  - Vue 前端：`src/app/{AppShell.vue,router.ts}`、`src/shared/{theme/tokens.ts,types/ipc.ts,utils/money.ts,components/PlaceholderPage.vue}`、`src/features/{accounts,dashboard,settings}/`
- **验证命令与实际结果（macOS Apple Silicon）**：
  - `pnpm lint`：通过（exit code 0）
  - `pnpm typecheck`：通过（exit code 0）
  - `pnpm test`：通过（3 个测试文件，6 个测试全部通过）
  - `pnpm build`：通过（`vite build` 生成 `dist/`，exit code 0）
  - `cargo fmt --check`：通过（exit code 0）
  - `cargo clippy --all-targets -- -D warnings`：通过（0 warnings，exit code 0）
  - `cargo test`：通过（8 个 Rust 单元与 SQLite 集成测试全部通过）
- **未验证项（需后续/Windows 实机完成）**：
  - Windows x64 安装包（NSIS EXE/MSI）构建与 `T12` 真机安装/升级/托盘/自启动验收（macOS 环境不可等价替代 Windows 实测）。
  - 真实 Tauri 桌面窗口交互与固定尺寸（1440×900 / 1280×800）截图比对。
- **下一步**：
  - 审核 `001-foundation` 实现并归档 OpenSpec 变更（`openspec archive`），或继续推进 `002-finance-tasks`（v0.2 复式记账、预算、导入导出、待办与日历）。
