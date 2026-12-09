# budgets Specification

## Purpose

提供按支出分类与预算周期（月度或年度）设置预算上限的能力，实时计算已用金额、剩余额度与超支状态，帮助用户控制日常消费支出。

## Requirements

### Requirement: Monthly and yearly category budget management
系统 SHALL 支持为指定支出分类、币种与预算期间（月度或年度）创建或更新非负整数金额上限，同一分类、期间与币种组合 MUST 保持唯一。

#### Scenario: Create monthly category budget
- **WHEN** 用户为“餐饮”分类设置 2026-12 月度预算 2,000.00 CNY
- **THEN** 系统保存该预算记录，并在同一分类、期间与币种重复创建时提示冲突或引导更新

### Requirement: Budget utilization and overspend calculation
系统 SHALL 根据预算期间内对应分类及子分类的已过账净支出（扣除退款与已冲正分录，排除内部转账）计算已用金额、剩余金额与超支状态。

#### Scenario: Calculate remaining and overspent budget
- **WHEN** 某分类预算上限为 2,000.00 CNY，期间内净支出为 2,350.00 CNY
- **THEN** 系统展示已用 2,350.00 CNY、超支 350.00 CNY，并给出明确的超支状态标识
