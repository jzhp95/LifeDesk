# subscriptions Specification

## Purpose

提供个人周期订阅服务的全生命周期管理、按月/年折算的年度成本统计、下次续费周期计算与幂等提醒联动，确保续费提醒不自动扣款或擅自记账。

## Requirements

### Requirement: Subscription lifecycle and annualized cost calculation
系统 SHALL 支持创建、编辑、停用周期订阅（名称、币种、整数金额、周期规则、下次续费日期、自动续费标记），并按月/年折算展示周期订阅成本汇总。

#### Scenario: Calculate annualized cost for active subscriptions
- **WHEN** 用户启用一项 30.00 CNY/月与一项 240.00 CNY/年的订阅，并停用另一项订阅
- **THEN** 年度成本汇总仅统计活跃订阅（600.00 CNY/年），停用订阅不计入汇总

### Requirement: Idempotent renewal reminder without auto-deduction
系统 SHALL 根据订阅的下次续费日期生成幂等提醒记录，且 MUST NOT 在未获用户确认时自动发起扣款或生成已过账支出分录。

#### Scenario: Renewal reminder does not auto-post transaction
- **WHEN** 某自动续费订阅到达续费日期并触发提醒补偿
- **THEN** 系统仅生成一条待处理续费提醒，不自动修改账户余额或写入支出流水
