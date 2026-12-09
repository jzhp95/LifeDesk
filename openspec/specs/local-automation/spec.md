# local-automation Specification

## Purpose

提供受用户开关控制的本地定时任务调度、行情 Provider 超时/失败回退与幂等执行日志，确保断网或外部接口异常不影响本地核心业务与既有有效行情。

## Requirements

### Requirement: User-controlled network switch and offline resilience
系统 SHALL 提供显式的“允许可选联网功能”开关（默认关闭）；当开关关闭或处于无网络环境时，所有核心本地功能 MUST 正常运行，外部行情拉取任务 MUST 明确跳过或提示失败而不阻塞应用。

#### Scenario: Core features work offline with network disabled
- **WHEN** 用户禁用联网开关或断开设备网络并启动应用
- **THEN** 账户、记账、预算、任务、备份恢复等全部核心功能正常运行，行情拉取明确标注已禁用或失败

### Requirement: Provider failure isolation preserves last valid quotes
系统 SHALL 为外部行情/汇率 Provider 设置超时与响应校验；当外部请求超时、返回无效格式或 HTTP 错误时，系统 MUST 保留数据库中上次有效的行情价格，MUST NOT 以 0 或错误数据覆盖有效记录。

#### Scenario: Failed quote fetch preserves previous valid quote
- **WHEN** 某标的已有历史有效行情 4.20，外部行情 Provider 拉取失败或返回非法数值
- **THEN** 数据库中该标的最新有效行情仍保持 4.20，并在任务日志中记录失败错误码

### Requirement: Idempotent job scheduling and execution logs
系统 SHALL 使用 `(job_name, occurrence_key)` 唯一约束记录调度任务执行状态（`job_runs`），保证同一周期任务不重复执行并可追踪重试与错误码。

#### Scenario: Repeated trigger for same occurrence skips execution
- **WHEN** 同一 `job_name` 与 `occurrence_key` 的任务已被记录为成功完成，再次触发调度补偿
- **THEN** 系统识别已执行记录并幂等跳过，不重复调用外部 Provider
