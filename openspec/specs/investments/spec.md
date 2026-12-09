# investments Specification

## Purpose

提供投资标的、买卖与费用记录、加权平均成本与防超卖校验、分红、手工行情更新及定投计划管理，严格区分已实现与未实现收益并显式标注行情缺失。

## Requirements

### Requirement: Instrument trades, weighted average cost, and oversell guard
系统 SHALL 支持录入投资标的与买卖/分红/费用交易，使用精确 `Decimal` 计算持仓份额与加权平均成本，MUST 拒绝卖出份额超过当前持仓的交易，且 MUST 分离统计已实现收益、未实现收益与分红/费用（禁止将账户充值当作投资收益）。

#### Scenario: Reject oversell trade atomically
- **WHEN** 用户当前持有某标的 100 份，尝试提交卖出 120 份的交易
- **THEN** 系统拒绝提交并返回明确校验错误，不写入任何交易或账务分录

### Requirement: Manual quotes and explicit missing-quote handling
系统 SHALL 支持按标的、日期与来源录入并去重行情价格；当某持仓标的缺少最新行情时，系统 MUST 显式标注“行情缺失/未估值”，MUST NOT 默认以 0 替代市值或伪造收益。

#### Scenario: Display unknown market value when quote is missing
- **WHEN** 用户持有某标的但尚未录入任何行情价格
- **THEN** 持仓页面展示成本与份额，市值与未实现收益明确标注为“未录入行情”而非显示 0

### Requirement: Investment plans and execution tracking
系统 SHALL 支持创建定投计划（关联投资账户、标的、定投金额与周期频率），记录每次执行结果与提醒，且 MUST NOT 自动发起任何在线下单。

#### Scenario: Record scheduled investment plan execution
- **WHEN** 用户确认执行一期定投计划并生成对应买入记录
- **THEN** 系统按 `occurrence_key` 幂等记录执行状态并关联生成投资交易
