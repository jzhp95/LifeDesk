# Design

## Context

v0.1–v0.4 提供了完整离线个人管理功能。本设计为 v0.5（`AUTO-01`、`AI-01`）引入可选的外部行情 Provider 调度、断网回退与只读 AI/MCP 边界。

## Goals / Non-Goals

**Goals:**
- 通过 `0005_automation.sql` 引入 `job_runs` 与调度配置持久化。
- 严格遵守 `AGENTS.md`：核心业务离线可用、用户可一键禁用联网、拒绝任意 SQL 与未授权写入。

**Non-Goals:**
- 不在桌面端内置常驻后台 HTTP 监听服务暴露给局域网或公网（MCP 如启用仅限本地 stdio/显式受控本地通道）。
- 不上传用户私有账本明文至第三方云端大模型。

## Decisions

### 1. Provider 合同与超时隔离
- **决策**：定义异步 `QuoteProvider` trait，所有外部调用强制设置请求超时（如 10 秒）并在返回 `Decimal` 校验通过且 `> 0` 时才写入 `quotes`；任何网络或解析错误仅写入 `job_runs.error_code`，绝不覆盖已有 `quotes` 行。

### 2. 幂等调度与退避
- **决策**：复用应用启动与定时检查机制，基于 `(job_name, occurrence_key)` 唯一索引防重；仅当 `settings` 中 `automation.network_enabled == true` 时才执行联网 Provider。

### 3. 只读报告与显式写入闸门
- **决策**：内置结构化本地报告生成器（输出月度收支、预算达成、净资产变化与到期事项），MCP/AI 写入入口强制校验一次性用户确认令牌，拒绝任何绕过确认的直接写入并在 `audit_events` 留痕。

## Risks / Trade-offs

- **[外部免费行情源稳定性差]** → 失败时保留上次有效行情并显式标注行情时间，用户随时可手工录入或禁用联网。

## Migration Plan

1. 新增 `src-tauri/migrations/0005_automation.sql`，创建 `job_runs`（若尚未创建）及索引。
