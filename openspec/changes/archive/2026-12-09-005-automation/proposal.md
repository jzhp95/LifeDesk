# Proposal

## Why

在核心离线能力（v0.1–v0.4）全部落地后，用户希望在自主授权与可控联网的前提下，获得可选的行情/汇率自动化拉取调度、重试日志以及通过本地只读 MCP/AI 接口生成个人财务与生活总结报告的能力，同时保证断网环境下核心功能 100% 正常且任何外部异常不污染已有有效数据。

## What Changes

- 新增数据库向前迁移 `0005_automation.sql`，创建 `job_runs`、`provider_configs`（不存明文敏感凭证）等调度审计表。
- **可选自动化调度与行情 Provider（`AUTO-01`）**：
  - 增加联网总开关（默认关闭，用户可随时禁用联网），断网或禁用时核心业务完全不受影响。
  - 定义受超时与错误隔离保护的行情/汇率 Provider 合同，外部请求失败 MUST 保留上次有效行情且不写入脏数据或 0。
  - 实现启动/运行期间的调度任务、退避重试与基于 `occurrence_key` 的幂等执行记录（`job_runs`）。
- **可选只读 AI / MCP 能力（`AI-01`）**：
  - 在设置页提供显式 MCP/AI 启用开关与本地只读摘要报告生成（财务收支、预算、净资产、待办汇总），默认只读；任何写入建议 MUST 经过显式用户确认流程并记录 `audit_events`，未授权写入一律拒绝。

## Capabilities

### New Capabilities

- `local-automation`: 可选联网开关、行情 Provider 合同与超时/失败回退（保留上次有效值）、幂等调度任务与执行日志。
- `readonly-ai-mcp`: 可选只读分析报告与本地 MCP 权限边界、显式写入确认及审计记录。

### Modified Capabilities

<!-- 无既有 OpenSpec capability 需求变更 -->

## Impact

- **数据库**：新增 `src-tauri/migrations/0005_automation.sql`。
- **Rust 后端**：新增 `src-tauri/src/modules/automation/`（Provider 合同、调度器、`job_runs` 审计）与 `src-tauri/src/modules/ai/`（只读摘要与授权边界）。
- **Vue 前端**：在 `SettingsPage.vue` 增加联网开关、调度日志查看与可选只读 AI/MCP 控制面板。
