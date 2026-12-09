# income-tax Specification

## Purpose

提供个人所得税收入、专项扣除与已缴税额记录，以及基于版本化年度政策参数的汇算模拟能力，明确标注参数版本且不替代正式报税。

## Requirements

### Requirement: Versioned tax policy parameters and simulation
系统 SHALL 支持维护按年度、地区与版本号存储的个税政策参数（起征点、累计预扣税率表、速算扣除数），在运行个税试算与年度汇算模拟时 MUST 显式展示所引用的政策版本与“仅供参考，非正式报税”提示。

#### Scenario: Run annual tax simulation with policy version disclosure
- **WHEN** 用户录入全年工资、年终奖、专项附加扣除与已缴税额后执行年度汇算模拟
- **THEN** 系统使用精确整数与 Decimal 税率计算应纳税额与补/退税估算，并在结果中明确标注所使用的政策年份与版本号

### Requirement: Tax record tracking across months
系统 SHALL 支持按税务年度与月份录入及查询工资、奖金、专项扣除与已缴税额记录。

#### Scenario: Filter tax records by tax year
- **WHEN** 用户选择指定税务年度查询明细
- **THEN** 系统返回该年度按月度排序的收入、扣除与已缴汇总
