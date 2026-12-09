# data-import-export Specification

## Purpose

提供本地 CSV/XLSX 账单文件的导入预览、列映射、错误行定位、幂等去重与整批事务提交能力，以及防公式注入的 CSV 与可重建 JSON 导出能力。

## Requirements

### Requirement: Import preview, column mapping, and row error localization
系统 SHALL 在正式写入前解析 CSV/XLSX 文件并展示前瞻预览、用户列映射配置及逐行校验结果，对存在格式或金额错误的行 MUST 精确定位行号与错误原因。

#### Scenario: Locate invalid rows during import preview
- **WHEN** 用户上传包含无效日期或非数字金额行的 CSV/XLSX 文件
- **THEN** 预览结果标出具体出错行号与字段原因，并阻止包含未处理错误的行直接入账

### Requirement: Idempotent import commit and atomic rollback
系统 SHALL 为每条导入记录生成稳定来源去重键，同一批次采用单事务原子提交；若任意写入校验失败，MUST 整体回滚且不产生部分导入数据。

#### Scenario: Repeated import skips duplicates idempotently
- **WHEN** 用户对包含相同交易记录的文件执行第二次导入
- **THEN** 系统识别已存在的来源键并跳过重复记录，不重复生成账务分录

#### Scenario: Transaction rollback on import failure
- **WHEN** 导入批次在提交阶段发生约束错误或金额校验失败
- **THEN** 整个导入事务回滚，数据库中不保留该批次的任何部分记录

### Requirement: Safe CSV and JSON data export
系统 SHALL 支持将账户与账务流水导出至本地导出目录，CSV 导出 MUST 对以 `=`、`+`、`-`、`@` 开头的文本单元格执行防公式注入转义（不得误改数值金额列），JSON 导出 MUST 包含 `schema_version`、币种与导出时间。

#### Scenario: Export CSV with formula injection protection
- **WHEN** 导出包含备注为 `=CMD()` 的支出记录到 CSV 文件
- **THEN** 备注文本列被安全转义，而数值金额列仍保持准确格式
