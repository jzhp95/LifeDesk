# finance-ledger Specification

## Purpose

提供基于简化复式分录的个人收支记账、内部转账、退款与历史冲正能力，同时管理收支分类与标签，确保内部资金流转不虚增收支且历史账务可追溯。

## Requirements

### Requirement: Balanced income, expense, and transfer entries
系统 SHALL 支持录入收入、支出与内部转账分录，并在同一事务中校验每笔已过账分录按币种借贷合计为零；内部转账 MUST 仅涉及资产或负债账户，MUST NOT 计入日常收入或支出统计。

#### Scenario: Record income and expense updates account balance
- **WHEN** 某账户期初余额为 1000.00，用户先后录入收入 200.00 与支出 100.00
- **THEN** 账户当前余额更新为 1100.00，统计收入为 200.00、支出为 100.00

#### Scenario: Internal transfer preserves total net balance
- **WHEN** 用户从银行账户 A 向银行账户 B 转账 300.00
- **THEN** 账户 A 减少 300.00、账户 B 增加 300.00，两账户合计余额不变，且日常收入与支出统计均为 0

#### Scenario: Reject unbalanced or overflow entry atomically
- **WHEN** 提交非平衡分录、零金额分录或超出有符号整数范围的金额
- **THEN** 系统拒绝写入并回滚整个事务，数据库中不产生任何部分分录

### Requirement: Refund and immutable reversal of posted entries
系统 SHALL 支持对已有支出录入退款（冲减原支出分类统计）或对已过账分录发起冲正，MUST NOT 直接修改或硬删除已过账分录的金额。

#### Scenario: Record refund against expense
- **WHEN** 用户对一笔 200.00 的支出关联录入 50.00 退款
- **THEN** 系统生成可追溯的退款/冲销分录，该期间净支出统计减少 50.00，且原始分录保持完整可查

#### Scenario: Reverse a posted journal entry
- **WHEN** 用户对某笔已过账分录执行冲正
- **THEN** 系统生成一笔等额反向的冲正分录并标记关联关系，原分录与冲正记录均保留在流水中

### Requirement: Categories, tags, and ledger filtering
系统 SHALL 支持创建、编辑与归档收支分类（含父子层级）及标签，并支持按日期范围、账户、分类、类型与关键字筛选账务流水。

#### Scenario: Filter journal entries by category and date range
- **WHEN** 用户在财务流水页选择指定日期区间与支出分类进行筛选
- **THEN** 系统仅返回匹配条件的分录列表并保持分页与金额格式一致
