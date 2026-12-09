# readonly-ai-mcp Specification

## Purpose

提供可选的本地只读财务与生活统计报告生成能力以及严格的 AI/MCP 授权边界，任何写入操作必须经过显式用户确认，防止未授权写入并保留完整审计轨迹。

## Requirements

### Requirement: Read-only query and report generation boundary
系统 SHALL 默认以只读模式向本地摘要报告或可选 MCP 接口暴露脱敏汇总视图（不暴露系统路径遍历、支付凭证或任意 SQL 执行能力）。

#### Scenario: Generate local summary report without mutating state
- **WHEN** 用户触发生成月度财务与待办总结报告
- **THEN** 系统基于本地已过账数据生成只读报告，不修改任何账务、账户或任务记录

### Requirement: Reject unauthorized writes and audit explicit confirmations
任何外部或 AI 发起的写入请求在未获得用户显式授权确认前 MUST 被系统拒绝；获得用户明确确认并执行后 MUST 在 `audit_events` 中记录审计事件。

#### Scenario: Reject unconfirmed AI write attempt
- **WHEN** 未经用户显式确认的写入指令尝试调用变更接口
- **THEN** 系统拒绝执行并返回未授权错误，同时记录拒绝审计日志
