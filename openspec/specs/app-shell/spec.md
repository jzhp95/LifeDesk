# app-shell Specification

## Purpose

提供桌面应用基础窗口壳、单实例保护、导航骨架、浅/深色主题切换以及总览空态展示，确保用户可在离线环境中稳定打开并浏览应用。

## Requirements

### Requirement: Single instance desktop window
系统 SHALL 限制同一用户会话中仅运行一个应用实例，并在启动时呈现默认尺寸为 1440×900、最小尺寸为 960×640 的原生桌面窗口。

#### Scenario: Second launch focuses existing window
- **WHEN** 应用已在一个窗口中运行且用户再次启动应用
- **THEN** 系统不创建第二个独立实例，并将已运行的窗口置于前台聚焦

### Requirement: Sidebar navigation and unimplemented placeholders
系统 SHALL 在左侧提供可折叠导航栏（展开宽度 224px、折叠宽度 64px），包含工作空间（总览、财务、账户、信用卡、投资、资产、房贷、公积金）、日常（待办、日历、订阅、个税、车辆、健康）与设置入口，并对当前阶段未实现的模块展示明确的未实现占位状态。

#### Scenario: Navigate to unimplemented module
- **WHEN** 用户点击第一阶段尚未实现的模块导航项（例如“财务”或“待办”）
- **THEN** 主内容区显示该模块为后续阶段规划的占位说明，且不展示虚假业务数据或完成状态

### Requirement: Light and dark theme switching
系统 SHALL 支持浅色（默认）与深色两套完整主题，并在切换后立即更新界面配色并持久化保存。

#### Scenario: Switch and persist theme
- **WHEN** 用户在设置或快捷入口将主题从浅色切换为深色并重启应用
- **THEN** 界面即时切换为深色主题，重启后仍保持深色主题

### Requirement: Dashboard empty state without fabricated metrics
总览页面 SHALL 在用户尚未录入账户或交易数据时显式展示空态提示，MUST NOT 以 0 伪造统计趋势或历史净资产。

#### Scenario: First launch empty dashboard
- **WHEN** 用户首次打开应用且数据库中不存在任何账户或交易记录
- **THEN** 总览页展示“未录入”空态指引并引导创建首个账户，图表区域不显示伪造的历史趋势线
