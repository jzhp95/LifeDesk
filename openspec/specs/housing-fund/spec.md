# housing-fund Specification

## Purpose

提供住房公积金账户的个人/单位缴存、提取转账、年度结息记录与周期缴存计划管理，保证公积金提取按资产间转账处理而不虚增日常收入。

## Requirements

### Requirement: Housing fund deposit, interest, and withdrawal transfer
系统 SHALL 支持记录绑定公积金资产账户的缴存、结息与提取事件；公积金提取至银行卡账户时 MUST 作为资产间内部转账处理，MUST NOT 计入日常消费收入统计。

#### Scenario: Withdraw housing fund to bank card
- **WHEN** 用户从公积金账户提取 10,000.00 至储蓄卡账户
- **THEN** 公积金账户余额减少 10,000.00、储蓄卡账户增加 10,000.00，日常收入统计保持不变

### Requirement: Periodic housing fund contribution tracking
系统 SHALL 支持查看公积金累计缴存、提取与结息汇总，并按月度周期核对缴存记录。

#### Scenario: Summarize housing fund events
- **WHEN** 用户在公积金页面录入个人缴存、单位缴存与年度结息后查看统计
- **THEN** 页面准确展示余额与分类汇总明细
