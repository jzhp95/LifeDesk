# Design

## Context

本项目为单机桌面应用 LifeDesk（PersonalOS）的阶段 1 基础平台实现（详见 `proposal.md`）。设计基线位于 [PersonalOS-Design/](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design)，包含产品、架构、数据模型、UI 令牌（[design-tokens.json](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/design/design-tokens.json)）、静态原型及参考表结构（[schema.sql](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/reference/schema.sql)）。

当前开发机（Mac Apple Silicon）已安装 Node `v26.13.1`、pnpm `12.23.0` 与 Xcode Command Line Tools，但**尚未安装 Rust toolchain（`rustc` / `cargo`）**。

## Goals / Non-Goals

**Goals:**
- 按 `AGENTS.md` 与 [TECH_STACK.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/TECH_STACK.md) 建立规范的 Tauri 2 + Vue 3 + TypeScript strict + Rust + SQLite (SQLx) 工程结构与质量门禁脚本。
- 落地“领域核心 -> 应用服务 -> 适配器（IPC / 仓储）”分层，确保财务规则与金额计算完全由 Rust 掌控。
- 完成阶段 1 三大核心能力（`app-shell`、`local-storage-backup`、`accounts`）的端到端垂直切片与自动化测试。

**Non-Goals:**
- 不实现阶段 2–5 业务模块（记账流水、预算、导入、待办、日历、信用卡、投资、房贷、订阅、个税、车辆、健康、自动化/MCP），仅保留侧栏路由占位。
- 不引入 HTTP 服务、Docker、远程数据库、遥测或云同步。
- 不在 macOS 上伪造 Windows x64 安装包或真机验收结果。

## Decisions

### 1. 工程与分层结构
- **决策**：采用单体多模块结构：前端 `src/{app,shared,features}`，后端 `src-tauri/src/{core,modules,infra}`，SQLite 迁移置于 `src-tauri/migrations/`。
- **理由**：符合 [ARCHITECTURE.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/ARCHITECTURE.md)，前端仅负责视图与 Zod 表单预校验，Rust 通过强类型 `#[tauri::command]` IPC DTO 与结构化错误类型作为业务与持久化唯一权威，禁止前端直接传 SQL 或任意路径。
- **备选**：使用本地 HTTP server（如 Axum）通信——已拒绝，会增加端口占用、CORS 与本地安全暴露面。

### 2. UI 主题与组件库协同
- **决策**：使用 Naive UI 承载桌面表单/表格/抽屉/弹窗，Tailwind CSS 仅用于间距与 Flex/Grid 布局，并关闭 Tailwind Preflight 或严格隔离以避免覆盖 Naive UI 基础样式；浅/深色配色从 [design-tokens.json](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/design/design-tokens.json) 映射至 Naive UI `themeOverrides` 与 CSS 变量。
- **理由**：兼顾桌面端组件一致性与 [UI_DESIGN.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/UI_DESIGN.md) 的视觉规范，避免把原型静态 HTML/JS 直接搬运成生产代码。

### 3. 阶段 1 数据库迁移范围
- **决策**：从 [schema.sql](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/reference/schema.sql) 中仅抽取阶段 1 所需表创建首个向前迁移 `0001_foundation.sql`：`settings`、`accounts`、`journal_entries`、`postings`、`audit_events`（含必要索引与 `CHECK` 约束）。
- **理由**：避免一次性建入未实现模块的 20 余张表造成后续迁移僵化；后续阶段按需新增 `0002_*`、`0003_*` 迁移。
- **备选**：一次性导入完整 `schema.sql`——已拒绝，不利于分阶段演进与约束评审。

### 4. 期初余额与余额调整模型
- **决策**：`accounts` 不直接存储冗余可变余额列；期初余额与余额调整均通过系统内置的 `equity`（期初/调整权益）账户生成双边平衡 `journal_entries` + `postings`（`amount_minor INTEGER` 有符号整数分），账户当前余额由 `SUM(postings.amount_minor)` 聚合得出。
- **理由**：与阶段 2 复式记账内核完全兼容，避免期初余额与后续流水出现账务断层，且所有历史变动可追溯。

### 5. 一致性备份与安全恢复机制
- **决策**：备份采用 SQLite `VACUUM INTO`（或 Online Backup API）写入临时文件，随后在新连接上执行 `PRAGMA integrity_check` 与 `PRAGMA foreign_key_check`，再计算数据库与 `attachments/` 文件清单的 SHA-256 并打包校验清单后原子重命名落盘。恢复流程先校验清单与 SHA-256，停止后台任务并关闭主连接，将当前数据自动备份至临时保护位置，在隔离目录试跑只读打开与迁移检查，通过后再原子替换并重开连接；任一步骤失败即回滚原目录。
- **理由**：满足 [SECURITY_BACKUP.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/SECURITY_BACKUP.md) 对热备一致性、防路径穿越与零数据覆盖的要求。

## Risks / Trade-offs

- **[本机缺少 Rust 工具链]** → 实施 `tasks.md` 第一步前需先安装 Rust stable toolchain（`rustup`），否则 `src-tauri/` 无法编译或运行 `cargo test`。
- **[macOS 无法等价验证 Windows 特性]** → Tauri 单实例、托盘/原生窗口与 WebView2 行为在 Mac 上仅作基础验证，Windows x64 构建与真机清单（`T12`）明确标记为待 Windows 环境实测。
- **[Naive UI 与 Tailwind 样式冲突]** → 在初始化前端样式入口时显式处理重置样式作用域，并在组件验证阶段覆盖浅/深色与 1440×900 / 1280×800 / 960×640 窗口尺寸。

## Migration Plan

1. 创建 `src-tauri/migrations/0001_foundation.sql`，启动时通过 `sqlx::migrate!()` 自动按序执行。
2. 每次打开连接均强制执行 `PRAGMA foreign_keys = ON;` 与 `PRAGMA journal_mode = WAL;`。
3. 若迁移失败，记录脱敏错误日志并终止启动流程，严禁自动删除或重建现有 `personal.db`。

## Open Questions

- `ADR-008` 默认备份保留数量（7 日 + 4 周 + 12 月）与自定义数据目录路径切换的交互细节，可在阶段 1 基础手动备份可用后再由用户确认。
- `ADR-010` Windows 代码签名与私有 GitHub Actions Runner 配置，留待 Windows 发布阶段确认。
