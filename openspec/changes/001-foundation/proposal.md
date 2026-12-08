# Proposal

## Why

LifeDesk（PersonalOS）目前仅完成了设计交付基线（位于 `PersonalOS-Design/`），尚未建立可运行的技术栈工程、数据库迁移与核心基础设施。为了在不引入外部依赖的前提下启动本地单机桌面应用开发，需要先按照既定技术栈（Tauri 2 + Vue 3 + TypeScript strict + Rust + SQLite SQLx）搭建基础平台（v0.1 `001-foundation`），打通桌面壳、本地持久化、账户管理与一致性备份恢复闭环。

## What Changes

- 初始化 Tauri 2 + Vue 3 + TypeScript strict + Vite + Pinia + Vue Router + Naive UI + Tailwind CSS + Rust (SQLx SQLite) 工程骨架与开发/测试脚本。
- 实现本地应用数据目录管理（`data/personal.db`、`attachments/`、`backups/`、`exports/`、`logs/`）与只向前推进的 SQLite 迁移机制。
- 实现系统基础能力（单实例控制、浅/深色主题切换与持久化、设置页、总览页空态展示、未实现模块导航占位）。
- 实现账户管理能力（创建、编辑、归档、币种校验、期初余额与余额调整），通过强类型 Rust IPC 命令持久化到 SQLite。
- 实现基于 SQLite 一致性备份机制的备份与恢复流程（含完整性校验、SHA-256 清单、恢复前自动保护备份与失败回滚）。
- 明确当前环境限制：本机已具备 Node v26.13.1、pnpm 12.23.0 与 Xcode CLT，但尚未安装 Rust/Cargo；Windows x64 安装包构建与真机验收需在后续阶段或 Windows 环境完成。

## Capabilities

### New Capabilities

- `app-shell`: 桌面应用壳、单实例、窗口与侧栏布局、浅/深色主题切换、设置页、未实现模块占位及总览空态。
- `local-storage-backup`: 本地数据根目录管理、SQLite SQLx 连接池与向前迁移、应用设置持久化、一致性备份与安全恢复。
- `accounts`: 账户（`asset` / `liability` / `income` / `expense` / `equity`）的创建、编辑、归档、期初余额与余额调整用例及 IPC 契约。

### Modified Capabilities

<!-- 无既有 OpenSpec capability 需要修改 -->

## Impact

- **新增目录与文件**：根目录将引入前端工程（`src/`、`package.json`、`tsconfig.json`、`vite.config.ts` 等）与 Rust/Tauri 后端工程（`src-tauri/`、`migrations/`）。
- **设计基线引用**：复用 [design-tokens.json](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/design/design-tokens.json)、[schema.sql](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/reference/schema.sql)（仅抽取基础表 `settings`、`accounts`、`journal_entries`、`postings`、`audit_events` 等阶段 1 所需结构）与 [UI_DESIGN.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/UI_DESIGN.md)。
- **环境前置依赖**：实施阶段需先在开发机安装 Rust stable toolchain（`rustc` / `cargo`）以编译 `src-tauri/`。
