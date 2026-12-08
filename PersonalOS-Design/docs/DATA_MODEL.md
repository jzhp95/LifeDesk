# 数据模型及业务口径

`reference/schema.sql` 是可执行的参考模型，覆盖主要模块，不是已经批准的生产迁移。Codex 应按阶段拆迁移、增加领域约束及索引并测试。

## 主关系
```
accounts 1--n postings n--1 journal_entries
categories 1--n journal_entries
accounts 1--1 credit_cards 1--n card_statements
accounts 1--n investment_trades n--1 instruments 1--n quotes
assets 1--n valuations; loans 1--n loan_payments
accounts 1--n housing_events
subscriptions / loans / tasks / cards -> reminders
vehicles 1--n vehicle_events; health_metrics 1--n health_records
```

## 记账引擎（简化复式分录）
账户类型 asset/liability/income/expense/equity。借方为正、贷方为负。每个已过账 journal 至少两条 postings，按币种平衡；普通转账只涉及资产/负债，不能产生收入/支出。负债余额显示为账面负数的相反数，收入同理。期初资产用 equity 对应，余额调整使用专门 equity 或经用户确认的收入/费用分类。转账原子性、币种一致、重复导入 idempotency_key 唯一；未过账草稿不计统计。

例：借现金 +100000 分、贷收入 -100000；信用卡消费借费用 +20000、贷信用卡 -20000；还卡借信用卡 +20000、贷银行 -20000。退款冲销原支出；投资买入借投资资产、贷现金、手续费单独入费用（成本资本化策略需确认且一致）。同一币种平衡由应用服务校验并测试，数据库 trigger 不必替代业务规则。跨币种转账使用明确汇率、费用、各币种 FX clearing 分录及报告基准币值，首版可限制同币种转账。

## 金额与历史
amount_minor INTEGER，currency ISO 4217，CNY 2 位、JPY 0 位；展示格式可配置。份额、单位净值、汇率、利率存 canonical decimal TEXT 并由 Rust Decimal 计算，禁止 SQLite REAL 聚合这些字段。对 rounding 选择统一规则（建议四舍五入到分，最后一期校正）；JS 不安全整数以字符串传输。

investment_trades 记录数量、单价、金额、费用、交易日；持仓派生。成本初期加权平均，卖出不得超持仓；分红/费用、拆分单独处理，已实现和未实现分离。行情按日期和来源去重，缺失标注，禁止默认价格0。XIRR 属资金加权收益，没有效正负现金流则不可用。净资产中投资账户现金与证券估值分列，排除投资成本账户的重复金额。

贷款模拟公式：等额本金每期本金=初始本金/期数（末期补差），利息=期初余额×月利率；等额本息 A=P*r*(1+r)^n/((1+r)^n−1)，r=0 时 A=P/n。模拟不覆盖实际还款，提前还款先按日期和实际规则核算；合同日计息/银行舍入差异必须注明。资产估值与负债余额独立；公积金提取是资产间转账不算收入，雇主缴存的统计口径需批准。

## 生命周期
所有重要表 ID、created_at、updated_at 及归档/状态按需；外键删除 RESTRICT 或仅对子表草稿 CASCADE。已过账记录不可直接修改金额，用冲正/更正。唯一来源键保证导入与提醒不重复。日期 `YYYY-MM-DD` 业务日，UTC ISO 时间戳，时区设置。归档不影响历史。导出含 schema_version、currency 和时间。
