# credit-cards Specification

## Purpose

提供信用卡档案管理、账单周期与还款核对、到期提醒联动，以及银行信用卡 PDF 对账单（首批支持中国建设银行龙卡格式）本地解析预览与幂等入账能力。

## Requirements

### Requirement: Credit card profile, limits, and statement tracking
系统 SHALL 支持绑定负债类信用卡账户创建信用卡档案（发卡行、卡号后四位、固定额度、临时额度及有效期、账单日、还款日、年费减免规则），支持生成与核对每期账单（周期起止、到期日、应还总额、已还状态），并允许关联还款转账分录而 MUST NOT 重复计入日常消费支出。

#### Scenario: Associate repayment transfer with card statement
- **WHEN** 用户对某张信用卡的一期 200.00 元账单关联一笔 200.00 元的银行还款转账
- **THEN** 该账单状态更新为已还清，信用卡负债余额归零，且日常消费支出仍仅统计原始消费 200.00 元一次

### Requirement: Credit card due reminder generation
系统 SHALL 根据信用卡还款日与未结清账单在提醒列表中生成到期还款提醒，使用唯一来源键保证重启补偿幂等。

#### Scenario: Generate idempotent repayment reminder
- **WHEN** 存在未还清的信用卡账单且应用启动或触发提醒补偿
- **THEN** 系统仅为当期账单生成一条待还提醒记录，重复补偿不产生重复提醒

### Requirement: Local PDF bank credit card statement parser
系统 SHALL 支持在本地离线解析银行导出的信用卡 PDF 对账单（首批覆盖中国建设银行龙卡信用卡对账单格式），提取账单头信息（账单日、到期还款日、授信额度、本期应还与最低还款）与交易明细（将 `YYYYMMDD` 转为 `YYYY-MM-DD`、识别卡号后四位、区分正数消费与负数退款/还款、过滤仅作展示的“分期金额(不计入账单)”汇总行），并支持预览校验后按来源去重键幂等入账。

#### Scenario: Parse CCB PDF statement and preview transactions
- **WHEN** 用户上传一份包含账单头信息、消费、退款、银联入账还款及“分期金额(不计入账单)”行的建行信用卡 PDF 对账单
- **THEN** 解析预览准确展示账单日/到期日/应还总额，将正数行识别为消费、负数行识别为退款或还款、自动标记/排除不计入账单的分期汇总行，且重复提交同一账单不会产生重复分录
