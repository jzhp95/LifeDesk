# 技术选型

| 领域 | 方案 | 决策 |
|---|---|---|
| 桌面 | Tauri 2 | WebView2，轻量，本地 IPC，无独立服务 |
| UI | Vue 3 + TS strict + Vite | Composition API，类型约束 |
| 组件 | Naive UI + Tailwind CSS | 组件统一，Tailwind 仅辅助布局；避免样式冲突 |
| 状态/路由 | Pinia / Vue Router | hash 路由可考虑，视图状态不代替数据库 |
| Rust | stable toolchain | cargo lock、clippy、fmt |
| SQLite | SQLx + migrations | 事务、FK、整数金额、Decimal 规范 |
| 图表/校验 | ECharts / Zod | 图表按需加载；核心再次校验 |
| 工具 | pnpm / Git | 固定版本和 lockfiles |
| 测试 | Vitest / Cargo test / WebdriverIO | Windows 原生测试与 Web 前端测试分开 |
| 发布 | GitHub Actions Windows runner | 生成 x64 NSIS EXE/MSI，私有 repo 可选 |

初始化前核验当前稳定版本、Tauri Windows 安装要求、Mac Rust/Xcode CLT、Node 和 pnpm。不要硬编码未经核验的具体小版本。Windows 构建需要 MSVC 工具链与 WebView2；原型无需这些依赖。实际 Windows 测试须验证 WebView2 安装场景、通知、托盘、自启动、安装升级。Mac 不保证原生 WebDriver 支持，前端浏览器测试与 Windows Tauri E2E 分离。

可选依赖按需求批准：Decimal 库、UUID、chrono/time、系统通知/自启动/单实例插件、CSV/XLSX 解析。禁止默认引入 Spring Boot、Redis、PostgreSQL、K8s、远程 CDN。正式依赖许可与安全审查后锁定。当前文档未在线验证版本兼容性，Codex 初始化时负责确认。
