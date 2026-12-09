# tasks-reminders Specification

## Purpose

提供个人待办任务（优先级、子任务、截止日期、搜索、归档、跨月重复规则）以及基于本地启动补偿的幂等提醒生成能力。

## Requirements

### Requirement: Task CRUD, subtasks, priority, search, and archive
系统 SHALL 支持待办任务的创建、编辑、子任务关联、优先级设置、关键字搜索、完成状态切换（支持撤销完成）以及归档操作。

#### Scenario: Complete and undo task completion
- **WHEN** 用户将一个待办任务标记为完成，随后点击撤销或取消完成
- **THEN** 任务状态恢复为未完成并清除完成时间，子任务与任务内容保持完整

### Requirement: Month-end safe recurrence rules
系统 SHALL 支持配置周期性重复任务（每日/每周/每月/每年）；当每月重复日期（如 31 日）超出目标月份天数时，系统 MUST 钳位至目标月份最后一天且 MUST NOT 使后续月份日期发生永久漂移。

#### Scenario: January 31 monthly recurrence handles February and March
- **WHEN** 一个设定为“每月 31 日”重复的任务在 2026-01-31 完成后生成下一期
- **THEN** 2 月生成在 2026-02-28（闰年为 2 月 29 日），再下一期（3 月）仍恢复为 2026-03-31

### Requirement: Idempotent due reminder compensation on startup
系统 SHALL 在应用启动及任务变更时扫描已到期或即将到期的任务并生成提醒记录，使用唯一来源键保证重启补偿幂等，且漏执行补偿 MUST 只生成提醒而不自动触发任何交易。

#### Scenario: Restart compensation generates reminder once
- **WHEN** 存在到期未处理的任务且应用连续重启两次
- **THEN** 系统仅为该任务当期生成一条提醒记录，不产生重复提醒
