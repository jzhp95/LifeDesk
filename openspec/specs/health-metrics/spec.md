# health-metrics Specification

## Purpose

提供个人体重、运动及自定义健康指标的本地时序记录、趋势变化查看与防公式注入离线导出能力，明确仅用于个人健康数据管理而不提供任何医疗诊断结论。

## Requirements

### Requirement: Custom health metrics and time-series records
系统 SHALL 支持创建自定义健康指标（名称、单位）并录入带时间戳的 `Decimal` 数值记录，支持按时间范围查看趋势变化。

#### Scenario: Record and query health metric trend
- **WHEN** 用户创建指标“体重 (kg)”并连续录入多天数值
- **THEN** 系统按时间顺序返回趋势序列与最新值变化，不生成任何医疗诊断建议

### Requirement: Offline CSV and JSON export with formula protection
系统 SHALL 支持将健康指标与记录导出至本地导出目录（CSV 与 JSON），CSV 导出 MUST 对文本备注执行防公式注入转义。

#### Scenario: Export health records offline
- **WHEN** 用户在健康页面点击导出 CSV 或 JSON
- **THEN** 系统在本地导出目录生成完整文件并返回导出路径与记录数，无任何网络请求
