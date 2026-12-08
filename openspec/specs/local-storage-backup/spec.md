# local-storage-backup Specification

## Purpose

提供本地应用数据目录管理、只向前推进的本地数据库迁移、应用设置持久化以及基于一致性快照的备份与安全恢复能力，保障单机数据生命周期可靠且可回退。

## Requirements

### Requirement: Local data root directory isolation
系统 SHALL 使用独立于安装目录的本地应用数据根目录（包含 `data/`、`attachments/`、`backups/`、`exports/`、`logs/` 子目录），且 MUST NOT 在未授权情况下访问数据根目录之外的任意文件路径。

#### Scenario: Initialize local data directories on startup
- **WHEN** 应用首次在空白数据目录启动
- **THEN** 系统自动创建 `data/`、`attachments/`、`backups/`、`exports/`、`logs/` 目录并初始化本地数据库文件

### Requirement: Forward-only database migrations
系统 SHALL 在启动阶段按顺序执行只向前推进的数据库迁移并开启外键约束，MUST NOT 通过删除现有数据库来绕过迁移失败。

#### Scenario: Migration failure preserves existing database
- **WHEN** 数据库迁移执行过程中发生错误或版本不兼容
- **THEN** 系统中止启动写入并向用户返回明确错误提示，同时完整保留原有数据库文件

### Requirement: Application settings persistence
系统 SHALL 支持读取与更新基础应用设置（主题、基准币种、业务时区、数据目录信息），并在应用重启后保持生效。

#### Scenario: Persist settings across restart
- **WHEN** 用户在设置页修改设置项并确认保存，随后关闭并重新启动应用
- **THEN** 重新启动后读取到的设置值与保存前一致

### Requirement: Consistent backup creation and verification
系统 SHALL 通过数据库一致性快照机制生成备份文件，并在备份完成后执行完整性校验、外键校验与校验和记录，MUST NOT 直接复制处于活跃写入状态的数据库文件。

#### Scenario: Create verified backup during active session
- **WHEN** 用户在设置页触发手动备份
- **THEN** 系统在临时目录生成一致性备份并通过完整性与外键校验后原子落盘，同时生成包含校验信息的备份清单

### Requirement: Safe backup restore with automatic rollback
系统 SHALL 在恢复备份前校验目标备份的格式、版本与校验和，在停止写入后自动备份当前数据，并在校验或迁移失败时自动回滚至恢复前状态。

#### Scenario: Reject corrupted backup without overwriting current data
- **WHEN** 用户选择一个已损坏或校验和不匹配的备份文件执行恢复
- **THEN** 系统拒绝恢复操作并给出明确错误提示，当前数据库与附件数据保持完好无损

#### Scenario: Successful restore replaces active data
- **WHEN** 用户选择一个有效的历史备份并二次确认恢复
- **THEN** 系统先保留当前数据保护备份，再完成替换并重新加载数据，重启后展示恢复后的状态
