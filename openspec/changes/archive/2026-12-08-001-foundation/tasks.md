# Tasks

## 1. 环境核验与项目脚手架

- [x] 1.1 核验并安装缺失的本地工具链（安装 Rust stable toolchain 与 `cargo`），确认 `node -v`、`pnpm -v`、`rustc -V`、`cargo -V` 均可正常输出版本。
- [x] 1.2 在仓库根目录初始化 Tauri 2 + Vue 3 + TypeScript strict + Vite 工程骨架，安装 Pinia、Vue Router、Naive UI、Tailwind CSS、Zod 等基础依赖，配置 `package.json` 中的 `lint`、`typecheck`、`test`、`build` 脚本以及 `src-tauri/` 最小窗口配置（1440×900 默认、960×640 最小、单实例、CSP 禁用远程脚本），验证 `pnpm typecheck` 与 `cargo check` 通过。

## 2. 本地数据目录与数据库迁移

- [x] 2.1 在 `src-tauri/src/core/` 实现跨平台应用数据根目录解析与初始化（创建 `data/`、`attachments/`、`backups/`、`exports/`、`logs/` 子目录）及路径安全校验（防路径穿越），并编写单元测试验证目录初始化与非法路径拦截通过。
- [x] 2.2 编写 `src-tauri/migrations/0001_foundation.sql`（包含 `settings`、`accounts`、`journal_entries`、`postings`、`audit_events` 及外键/索引约束）与 SQLx 连接池初始化（开启 `PRAGMA foreign_keys = ON` 与 WAL 模式），编写临时库集成测试验证迁移幂等性与外键约束生效。

## 3. 账户域用例与强类型 IPC

- [x] 3.1 在 Rust 后端实现账户领域规则与用例（创建、编辑、归档/取消归档、ISO 4217 三位币种校验、有符号整数最小货币单位、非零期初余额及余额调整生成平衡分录）与内置 `equity` 账户管理，编写 Rust 单元与 SQLite 集成测试覆盖 `T01`（期初部分）与异常输入回滚。
- [x] 3.2 暴露账户 CRUD 与余额调整强类型 `#[tauri::command]` IPC 接口及结构化错误返回，在前端实现 `src/features/accounts/` 列表/抽屉表单（含 Zod 校验）与 Pinia 状态管理，验证 `pnpm typecheck`、`cargo test` 与账户创建/重启持久化。

## 4. 桌面壳、主题系统、设置与总览空态

- [x] 4.1 基于 [design-tokens.json](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/design/design-tokens.json) 与 [UI_DESIGN.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/UI_DESIGN.md) 实现可折叠侧栏（224px/64px）、工作空间与日常分组路由、未实现模块占位页及总览页空态（无数据时不伪造 0），验证前端单元测试与 1440×900 / 1280×800 / 960×640 响应式布局正常。
- [x] 4.2 实现 Rust `settings` 读写 IPC 与前端设置页（浅/深色主题切换、基准币种、时区、数据目录展示），验证主题切换实时生效且重启后保持持久化。

## 5. 一致性备份与安全恢复

- [x] 5.1 在 `src-tauri/src/infra/backup.rs` 实现基于 SQLite `VACUUM INTO` / Online Backup API 的一致性备份创建，完成 `PRAGMA integrity_check`、`PRAGMA foreign_key_check`、附件清单与 SHA-256 校验文件生成及原子落盘，编写集成测试覆盖并发写入期间热备一致性（`T08`）。
- [x] 5.2 实现安全恢复流程（校验备份清单与哈希、停止写入并关闭主连接、自动保留当前数据保护备份、临时目录校验与原子替换、失败自动回滚）及设置页二次确认交互，编写集成测试验证损坏备份拒绝恢复与失败不覆盖原库（`T08`、`T09`）。

## 6. 阶段集成验证与进度同步

- [x] 6.1 运行全量质量门禁（`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy`、`cargo test`），记录命令与退出码，并更新 [PROGRESS.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/PROGRESS.md)（明确标注 Windows x64 构建与真机验收 `T12` 尚未在 Windows 环境实测）。
