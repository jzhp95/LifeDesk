# Design

## Context

`001-foundation` 与 `002-finance-tasks` 已完成并归档，目前数据库已具备 `settings`、`accounts`、`journal_entries`、`postings`、`categories`、`tags`、`entry_tags`、`budgets`、`tasks`、`reminders` 与 `audit_events`。本设计规划第三阶段（v0.3 金融管理），覆盖 `CC-01`（含建行等银行 PDF 对账单解析）、`INV-01`/`INV-02`、`AST-01`、`LOAN-01`、`HF-01`。

## Goals / Non-Goals

**Goals:**
- 通过向前迁移 `0003_financial_planning.sql` 引入信用卡、投资、资产估值、汇率、净资产快照、房贷与公积金表。
- 引入 `rust_decimal` 承担全部份额、净值、利率、汇率与分期摊还计算，严禁 `f64` 参与金额与金融计算。
- 为信用卡模块提供本地离线 PDF 账单解析能力（首批实现中国建设银行龙卡信用卡格式），并在界面支持预览、纠错与幂等入账。

**Non-Goals:**
- 不接入联网自动行情抓取（`AUTO-01` 留待 v0.5），本阶段行情与汇率以手工录入为主。
- 不上传文件至云端 OCR；纯扫描图片型 PDF（无文字层）将在界面明确提示不支持，仅解析原生电子 PDF 对账单。

## Decisions

### 1. 精确数值与 `rust_decimal`
- **决策**：在 `src-tauri/Cargo.toml` 引入 `rust_decimal`（启用 `maths` 特性用于 `powi` 复利计算），数据库继续以 `TEXT` 存储 canonical decimal（如 `"0.042"`、`"123.4567"`），金额继续使用 `i64` 最小货币单位。
- **理由**：符合 `AGENTS.md` 与 [DATA_MODEL.md](file:///Users/xusong/WorkSpace/LifeDesk/PersonalOS-Design/docs/DATA_MODEL.md)，避免 `f64` 精度误差。

### 2. 银行信用卡 PDF 对账单解析架构（首批支持建行龙卡）
- **决策**：在 `src-tauri/src/modules/cards/parser/` 定义可扩展的 `BankStatementParser` 抽象，使用纯 Rust PDF 文本提取库解析电子 PDF 文本行（限制最大 20 MB）：
  - 头部元数据提取：匹配 `本期账单日`、`本期到期还款日`、`授信额度`、`本期全部应还款额`、`最低还款额`、`账单周期`。
  - 交易明细行状态机：匹配 `YYYYMMDD YYYYMMDD <4位卡号> <交易描述> <币种> <交易金额> <币种> <结算金额>`（含前导 `*` 标记行）。
  - 特殊行分类规则：
    - 含 `分期金额(不计入账单)` 的汇总行标记为 `ignored_summary`（预览可见但不入账，防止与每期实际入账的 `商户分期X/Y` 重复统计）。
    - 负金额且含 `银联入账` / `还款` 的行归类为 `repayment`（引导关联还款转账，不计入消费）。
    - 其他负金额行归类为 `refund`（冲减消费）。
    - 正金额行归类为 `expense`（刷卡消费）。
  - 幂等性：每条解析记录基于 `(card_id, t_date, p_date, last4, amount_minor, description, occ_index)` 生成 `source_key`，重复导入自动跳过。

### 3. 净资产去重口径（`AST-01`）
- **决策**：`net_worth_snapshots` 汇总时，若 `assets.linked_account_id` 已关联账务账户，则仅计入二者之一（或以最新估值替代账户账面余额，不重复叠加）；投资账户的现金余额与证券持仓市值分开统计，排除 `sys_*` 清算账户与已归档项目。

### 4. 房贷等额本息/本金精度（`LOAN-01`）
- **决策**：月利率 `r = annual_rate / 12`；等额本息 `r == 0` 时直接 `P / n`；每期本金/利息四舍五入到分，最后一期将剩余本金全额归入末期本金以保证结清为 `0`。模拟结果仅返回给前端展示，不写入 `loan_payments`。

## Risks / Trade-offs

- **[PDF 文本提取顺序因银行模板差异而变化]** → 使用基于正则与列锚点的宽松行解析器，并在单元测试中纳入真实脱敏建行对账单样本结构；解析失败或无文本层时返回明确提示，不静默丢行。
- **[跨币种净资产缺少汇率]** → 缺少汇率时排除未折算币种并在 `coverage_json` 中显式列出，绝不以 1:1 或 0 伪造折算。

## Migration Plan

1. 新增 `src-tauri/migrations/0003_financial_planning.sql`，创建 `0003` 全部表与索引。
2. 编写迁移测试验证从 `0001 -> 0002 -> 0003` 连续升级成功且保留既有数据。
