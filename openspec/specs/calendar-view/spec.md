# calendar-view Specification

## Purpose

提供月视图与周视图日历，按业务时区聚合待办任务、到期提醒与账务日期事项，支持查看详情与跳转至对应来源模块。

## Requirements

### Requirement: Month and week calendar aggregation
系统 SHALL 在日历模块提供月视图与周视图切换，高亮标记当天日期，并按来源类型区分展示待办任务、提醒与已记录的账务日期事项。

#### Scenario: Switch between month and week views
- **WHEN** 用户在日历页面从月视图切换至周视图或切换上下月份
- **THEN** 视图按业务时区展示对应日期范围内的聚合事项与当天标记

### Requirement: Source navigation and task state sync
系统 SHALL 支持在日历事项详情中直接切换关联任务的完成状态（可撤销），或点击跳转至对应的来源模块页面。

#### Scenario: Navigate to source module from calendar item
- **WHEN** 用户点击日历中某条待办事项的“查看来源”操作
- **THEN** 应用跳转至待办页面并定位或展示对应事项上下文
