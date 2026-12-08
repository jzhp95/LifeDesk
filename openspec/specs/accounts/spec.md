# accounts Specification

## Purpose

提供单用户账户体系（资产、负债、收入、支出、权益）的创建、编辑、归档、期初余额设置与余额调整能力，以精确整数最小货币单位保障账务基础数据可靠。

## Requirements

### Requirement: Create account with opening balance
系统 SHALL 支持创建指定名称、类型（`asset` / `liability` / `income` / `expense` / `equity`）、子类型、ISO 4217 三位币种及可选期初余额的账户，并以有符号整数最小货币单位存储金额；若设置了非零期初余额，系统 MUST 在同一事务中生成对应的平衡分录。

#### Scenario: Create asset account with opening balance
- **WHEN** 用户创建一个币种为 CNY、期初余额为 1000.00 元的银行卡账户
- **THEN** 系统原子写入该账户及对应的期初平衡分录，账户当前余额显示为 1000.00，且重启应用后数据保持不变

#### Scenario: Reject invalid currency or empty name
- **WHEN** 用户提交空账户名称或非三位 ISO 4217 币种代码
- **THEN** 系统拒绝创建并返回对应字段的校验错误，不写入任何数据

### Requirement: Edit and archive account without deleting history
系统 SHALL 支持编辑账户名称与子类型，并支持归档与取消归档操作；归档账户 MUST NOT 删除其关联的历史分录，且已存在分录的账户币种不可被直接篡改。

#### Scenario: Archive an existing account
- **WHEN** 用户将某账户标记为归档
- **THEN** 该账户在默认活跃列表中隐藏或标记为已归档，但其历史分录与历史统计保持完整

### Requirement: Account balance adjustment via balanced entry
系统 SHALL 支持对资产或负债账户发起余额调整，并通过生成新的平衡调整分录更新余额，MUST NOT 直接覆盖或篡改已过账历史分录的金额。

#### Scenario: Adjust account balance
- **WHEN** 用户对当前余额为 1000.00 的账户提交调整至 1150.00
- **THEN** 系统生成一笔差额为 +150.00 的平衡调整分录，账户余额更新为 1150.00 且调整记录可追溯
