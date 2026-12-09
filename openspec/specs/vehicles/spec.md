# vehicles Specification

## Purpose

提供车辆档案、加油油耗核算（按有效里程）、维保/保险/年检记录及到期提醒联动，帮助个人掌握真实用车成本。

## Requirements

### Requirement: Vehicle events and valid-odometer fuel consumption
系统 SHALL 支持管理车辆档案（可关联实物资产）及加油、维保、保险、年检事件；计算百公里油耗时 MUST 仅基于相邻有效递增里程与加油量进行核算，对缺失里程或非递增异常里程 MUST 跳过计算而非输出失真或除零结果。

#### Scenario: Compute fuel consumption from valid consecutive odometer readings
- **WHEN** 用户连续录入两次加油记录：里程 10,000 km 与 10,500 km（本次加油 40.0 L）
- **THEN** 系统计算该区间百公里油耗为 8.00 L/100km，并汇总总用车费用

#### Scenario: Skip invalid or non-increasing odometer for fuel economy
- **WHEN** 用户录入一条未填写里程或里程小于前一次加油里程的记录
- **THEN** 系统正常保存费用记录，但在油耗统计中跳过该区间且不产生除零或负油耗

### Requirement: Insurance and inspection due reminders
系统 SHALL 根据车辆保险与年检事件中的下次到期日期生成幂等提醒记录。

#### Scenario: Generate vehicle inspection reminder once
- **WHEN** 某车辆年检事件设置了 `next_due_on` 且触发提醒补偿
- **THEN** 系统生成唯一对应提醒，重复补偿不产生重复记录
