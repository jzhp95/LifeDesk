# Tasks

## 1. 依赖与数据库迁移（0003）

- [x] 1.1 在 `src-tauri/Cargo.toml` 引入并锁定 `rust_decimal`（含 `maths`）与纯 Rust PDF 文本提取依赖，编写 `src-tauri/migrations/0003_financial_planning.sql`（创建信用卡、投资、资产估值、汇率、净资产快照、房贷、公积金表及索引），编写集成测试验证连续迁移无误。

## 2. 信用卡管理与银行 PDF 对账单解析（CC-01）

- [x] 2.1 在 `src-tauri/src/modules/cards/` 实现信用卡档案、账单周期、还款转账关联与到期提醒补偿服务，并实现本地 PDF 对账单解析器（首批支持建行龙卡格式：账单头提取、`YYYYMMDD` 转换、正负金额分类、分期汇总行过滤与 `source_key` 幂等入账），编写单元与集成测试覆盖 `T03`、`T06`。
- [x] 2.2 暴露信用卡与 PDF 账单预览/提交 IPC，并在前端替换 `src/features/cards/CardsPage.vue`（卡片档案、额度/账单状态、还款关联、PDF 对账单上传预览与导入）。

## 3. 投资持仓与定投计划（INV-01, INV-02）

- [x] 3.1 在 `src-tauri/src/modules/investments/` 实现标的、交易、加权平均成本、防超卖校验、分红、手工行情及定投计划/执行服务（行情缺失显式标注），编写集成测试覆盖防超卖（`T05`）与行情缺失（`T11`）。
- [x] 3.2 暴露投资与定投 IPC，并在前端替换 `src/features/investments/InvestmentsPage.vue`（持仓概览、买卖/分红录入、行情更新、定投计划管理）。

## 4. 资产负债与净资产快照（AST-01）

- [x] 4.1 在 `src-tauri/src/modules/assets/` 实现资产档案、估值历史、汇率录入与防重复净资产快照生成（含未折算币种披露），编写集成测试覆盖 `T11`，并在前端替换 `src/features/assets/AssetsPage.vue` 与更新 `DashboardPage.vue` 接入净资产、投资收益、趋势与资产构成。

## 5. 房贷与公积金（LOAN-01, HF-01）

- [x] 5.1 在 `src-tauri/src/modules/loans/` 实现等额本金/本息与提前还款模拟（含 0 利率与末期补差）、利率变更及实际还款核对，编写测试覆盖 `T10`；在前端替换 `src/features/loans/LoansPage.vue`。
- [x] 5.2 在 `src-tauri/src/modules/housing/` 实现公积金缴存、结息与提取（资产间转账不计收入），编写集成测试验证提取不计入日常收入；在前端替换 `src/features/housing/HousingPage.vue`。

## 6. 阶段集成验证与进度同步

- [x] 6.1 运行全量质量门禁（`pnpm lint`、`pnpm typecheck`、`pnpm test`、`pnpm build`、`cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test`），记录结果并更新 [PROGRESS.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/PROGRESS.md)（标注 Windows 实机验收待测）。
