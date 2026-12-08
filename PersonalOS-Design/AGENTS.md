# PersonalOS — Agent 指令

## 必须遵守
- 单用户 Windows 11 x64 本地应用，Mac Apple Silicon 为主要开发机；核心业务无需互联网。禁止引入云服务、HTTP 服务、Docker、独立数据库、多租户及微服务作为必需依赖。
- 采用 Tauri 2 / Vue 3 / TypeScript strict / Rust / SQLite SQLx。选择相容稳定版本，锁定依赖；变更记录 ADR。不得假定当前工具已安装。
- 用户数据不得提交 Git、不得默认上传或遥测；不要读取实际私人文件作为测试数据。仅使用虚构 fixture。
- UI 必须参考 design/prototype 与 screenshots、tokens；不能换成通用后台模板。截图验收在固定窗口尺寸、字体、数据和主题下进行。
- Rust 是财务业务规则和权限的最终权威；前端负责交互。IPC DTO 显式定义、输入校验、错误结构化；不得让前端执行任意 SQL 或任意文件访问。
- 金额采用有符号整数最小货币单位；比例/份额/汇率采用明确精度 Decimal；禁止用浮点计算钱。每笔业务事务原子提交。
- 数据库迁移只向前；不得删除生产库解决迁移失败。备份使用 SQLite 一致性机制，恢复前保留原库。关闭窗口与退出区别明确。
- 未验证就标注未验证。macOS build 不能证明 Windows 可用。禁止通过删除测试/放宽断言伪造通过。

## 工作方式
1. 阅读 README、docs/PROGRESS.md、DECISIONS、当前 spec；查看 git status，不覆盖用户变更。
2. 先列目标、范围、验收和风险。每轮只处理当前批准阶段或任务。
3. 修改实现及相关测试，运行 lint/typecheck/test/build（按实际可用环境），保留命令与结果。
4. 更新进度、需求追踪、设计决策；汇报未完成项及 Windows 实测限制。
5. 不自动推送远程仓库、不部署、不删除个人文件；提交须遵守用户授权。

## 推荐命令（项目初始化后由 Codex 确定）
`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy`、`cargo test`、`pnpm tauri build`。不得声称尚未配置的脚本已运行。
