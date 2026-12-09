import { invoke } from '@tauri-apps/api/core';

export interface IpcError {
  code: string;
  message: string;
  field?: string | null;
}

export class IpcRequestError extends Error {
  public readonly code: string;
  public readonly field: string | null;

  constructor(err: IpcError) {
    super(err.message);
    this.name = 'IpcRequestError';
    this.code = err.code;
    this.field = err.field ?? null;
  }
}

export type AccountKind = 'asset' | 'liability' | 'income' | 'expense' | 'equity';

export interface AccountDto {
  id: string;
  name: string;
  kind: AccountKind;
  subtype: string;
  currency: string;
  isSystem: boolean;
  archivedAt: string | null;
  balanceMinor: number;
  createdAt: string;
  updatedAt: string;
}

export interface CreateAccountInput {
  name: string;
  kind: AccountKind;
  subtype: string;
  currency: string;
  openingBalanceMinor: number;
  occurredOn?: string;
}

export interface UpdateAccountInput {
  id: string;
  name: string;
  subtype: string;
}

export interface AdjustBalanceInput {
  accountId: string;
  targetBalanceMinor: number;
  occurredOn: string;
  note?: string;
}

export type ThemeMode = 'light' | 'dark';

export interface AppSettingsDto {
  theme: ThemeMode;
  baseCurrency: string;
  timezone: string;
  dataRoot: string;
  appVersion: string;
}

export interface UpdateSettingsInput {
  theme: ThemeMode;
  baseCurrency: string;
  timezone: string;
}

export interface BackupSummaryDto {
  name: string;
  createdAt: string;
  dbSha256: string;
  totalSizeBytes: number;
  attachmentsCount: number;
}

export type CategoryKind = 'income' | 'expense';

export interface CategoryDto {
  id: string;
  name: string;
  kind: CategoryKind;
  parentId: string | null;
  archivedAt: string | null;
  createdAt: string;
}

export type TransactionKind = 'income' | 'expense' | 'transfer';

export interface JournalEntryDto {
  id: string;
  kind: string;
  occurredOn: string;
  note: string | null;
  categoryId: string | null;
  categoryName: string | null;
  status: string;
  sourceKey: string | null;
  reversalOf: string | null;
  currency: string;
  amountMinor: number;
  accountId: string;
  accountName: string;
  counterpartyAccountId: string | null;
  counterpartyAccountName: string | null;
  tags: string[];
  createdAt: string;
}

export interface MonthlyFinanceSummaryDto {
  yearMonth: string;
  currency: string;
  incomeMinor: number;
  expenseMinor: number;
  surplusMinor: number;
  entryCount: number;
}

export interface BudgetStatusDto {
  id: string;
  categoryId: string;
  categoryName: string;
  periodStart: string;
  periodEnd: string;
  currency: string;
  limitMinor: number;
  spentMinor: number;
  remainingMinor: number;
  overspentMinor: number;
}

export interface ImportColumnMapping {
  dateCol: number;
  kindCol: number;
  amountCol: number;
  categoryCol?: number;
  noteCol?: number;
}

export interface ImportRowError {
  rowNumber: number;
  field: string;
  message: string;
}

export interface ParsedImportRow {
  rowNumber: number;
  occurredOn: string;
  kind: string;
  amountMinor: number;
  categoryName: string;
  note: string | null;
  sourceKey: string;
}

export interface ImportPreviewDto {
  headers: string[];
  totalRows: number;
  validRows: ParsedImportRow[];
  errorRows: ImportRowError[];
}

export interface ImportCommitResultDto {
  insertedCount: number;
  skippedCount: number;
}

export interface ExportResultDto {
  filePath: string;
  recordCount: number;
}

export type TaskPriority = 'low' | 'normal' | 'high' | 'urgent';
export type RecurrenceFreq = 'daily' | 'weekly' | 'monthly' | 'yearly';

export interface RecurrenceRule {
  freq: RecurrenceFreq;
  interval: number;
  anchorDay?: number;
}

export interface TaskDto {
  id: string;
  title: string;
  parentId: string | null;
  priority: TaskPriority;
  dueOn: string | null;
  status: 'open' | 'done';
  recurrence: RecurrenceRule | null;
  completedAt: string | null;
  archivedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface ReminderDto {
  id: string;
  sourceType: string;
  sourceId: string;
  occurrenceKey: string;
  dueAt: string;
  title: string;
  status: string;
  createdAt: string;
}

export interface CalendarItemDto {
  id: string;
  date: string;
  sourceType: 'task' | 'finance';
  sourceId: string;
  title: string;
  status: string;
  route: string;
  meta: string | null;
}

export interface CreditCardDto {
  id: string;
  accountId: string;
  accountName: string;
  currency: string;
  issuer: string;
  last4: string | null;
  limitMinor: number;
  temporaryLimitMinor: number | null;
  temporaryUntil: string | null;
  effectiveLimitMinor: number;
  billingDay: number;
  dueDay: number;
  annualFeeMinor: number | null;
  waiverRule: string | null;
  debtMinor: number;
  availableLimitMinor: number;
  createdAt: string;
}

export interface CardStatementDto {
  id: string;
  cardId: string;
  periodStart: string;
  periodEnd: string;
  dueOn: string;
  totalMinor: number;
  minPaymentMinor: number | null;
  paidMinor: number;
  status: 'open' | 'partial' | 'paid';
  createdAt: string;
}

export interface ParsedStatementHeader {
  issuer: string;
  statementDate: string | null;
  periodStart: string | null;
  periodEnd: string | null;
  dueOn: string | null;
  creditLimitMinor: number | null;
  newBalanceMinor: number | null;
  minPaymentMinor: number | null;
}

export interface ParsedStatementTx {
  lineNumber: number;
  tradeDate: string;
  postDate: string;
  cardLast4: string;
  description: string;
  currency: string;
  amountMinor: number;
  classifiedKind: 'expense' | 'refund' | 'repayment' | 'ignored_summary';
  sourceKey: string;
}

export interface ParsedStatementPreview {
  header: ParsedStatementHeader;
  transactions: ParsedStatementTx[];
  expenseCount: number;
  refundCount: number;
  repaymentCount: number;
  ignoredCount: number;
}

export interface StatementCommitResult {
  statementId: string | null;
  insertedCount: number;
  skippedCount: number;
}

export interface InstrumentDto {
  id: string;
  code: string | null;
  name: string;
  kind: string;
  currency: string;
  latestPriceDecimal: string | null;
  latestQuotedOn: string | null;
}

export interface HoldingDto {
  accountId: string;
  accountName: string;
  instrumentId: string;
  instrumentName: string;
  code: string | null;
  currency: string;
  quantityDecimal: string;
  avgCostDecimal: string;
  costBasisMinor: number;
  latestPriceDecimal: string | null;
  quoteMissing: boolean;
  marketValueMinor: number | null;
  unrealizedPnlMinor: number | null;
  realizedPnlMinor: number;
  dividendMinor: number;
  feeMinor: number;
}

export interface InvestmentPlanDto {
  id: string;
  accountId: string;
  instrumentId: string;
  instrumentName: string;
  amountMinor: number;
  ruleJson: string;
  active: boolean;
}

export interface AssetDto {
  id: string;
  name: string;
  kind: string;
  currency: string;
  linkedAccountId: string | null;
  archivedAt: string | null;
  latestValuationMinor: number | null;
  latestValuedOn: string | null;
  createdAt: string;
}

export interface ExchangeRateDto {
  baseCurrency: string;
  quoteCurrency: string;
  quotedOn: string;
  rateDecimal: string;
  source: string | null;
}

export interface NetWorthSnapshotDto {
  id: string;
  valuedOn: string;
  baseCurrency: string;
  assetsMinor: number;
  liabilitiesMinor: number;
  netWorthMinor: number;
  coverageJson: string;
  createdAt: string;
}

export interface LoanDto {
  id: string;
  name: string;
  accountId: string;
  currency: string;
  principalMinor: number;
  annualRateDecimal: string;
  months: number;
  method: string;
  startOn: string;
  remainingPrincipalMinor: number;
  paidPrincipalMinor: number;
  paidInterestMinor: number;
}

export interface LoanScheduleRow {
  monthIndex: number;
  principalMinor: number;
  interestMinor: number;
  totalPaymentMinor: number;
  remainingPrincipalMinor: number;
}

export interface LoanSimulationResult {
  totalInterestMinor: number;
  baselineInterestMinor: number;
  savedInterestMinor: number;
  schedule: LoanScheduleRow[];
}

export interface HousingEventDto {
  id: string;
  accountId: string;
  accountName: string;
  currency: string;
  kind: string;
  occurredOn: string;
  amountMinor: number;
  note: string | null;
  entryId: string | null;
  createdAt: string;
}

export interface HousingSummaryDto {
  personalDepositMinor: number;
  employerDepositMinor: number;
  interestMinor: number;
  withdrawalMinor: number;
  currentBalanceMinor: number;
}

export interface SubscriptionRule {
  cycle: 'monthly' | 'yearly' | 'quarterly' | 'weekly' | 'custom_days';
  days?: number;
}

export interface SubscriptionDto {
  id: string;
  name: string;
  currency: string;
  amountMinor: number;
  rule: SubscriptionRule;
  nextOn: string;
  autoRenew: boolean;
  active: boolean;
  annualizedMinor: number;
  createdAt: string;
}

export interface TaxRecordDto {
  id: string;
  taxYear: number;
  taxMonth: number | null;
  kind: 'salary' | 'bonus' | 'deduction' | 'paid_tax';
  amountMinor: number;
  note: string | null;
  createdAt: string;
}

export interface TaxSimulationResult {
  taxYear: number;
  region: string;
  policyVersion: string;
  grossIncomeMinor: number;
  totalDeductionMinor: number;
  taxableIncomeMinor: number;
  estimatedTaxMinor: number;
  paidTaxMinor: number;
  balanceDueOrRefundMinor: number;
  disclaimer: string;
}

export interface VehicleDto {
  id: string;
  name: string;
  assetId: string | null;
  avgFuelLPer100km: string | null;
  totalCostMinor: number;
  createdAt: string;
}

export interface VehicleEventDto {
  id: string;
  vehicleId: string;
  kind: string;
  occurredOn: string;
  odometerKmDecimal: string | null;
  litersDecimal: string | null;
  costMinor: number | null;
  nextDueOn: string | null;
  note: string | null;
}

export interface HealthMetricDto {
  id: string;
  name: string;
  unit: string;
  latestValueDecimal: string | null;
  latestRecordedAt: string | null;
}

export interface HealthRecordDto {
  id: string;
  metricId: string;
  metricName: string;
  unit: string;
  recordedAt: string;
  valueDecimal: string;
  note: string | null;
}

export interface JobRunDto {
  id: string;
  jobName: string;
  occurrenceKey: string;
  status: string;
  startedAt: string;
  finishedAt: string | null;
  errorCode: string | null;
}

export interface AutomationStatusDto {
  networkEnabled: boolean;
  recentJobs: JobRunDto[];
}

export interface ReadonlyReportDto {
  yearMonth: string;
  currency: string;
  activeAccountsCount: number;
  incomeMinor: number;
  expenseMinor: number;
  surplusMinor: number;
  openTasksCount: number;
  latestNetWorthMinor: number | null;
  markdown: string;
}

function normalizeError(err: unknown): IpcRequestError {
  if (typeof err === 'object' && err !== null && 'code' in err && 'message' in err) {
    const e = err as IpcError;
    return new IpcRequestError(e);
  }
  if (typeof err === 'string') {
    return new IpcRequestError({ code: 'IPC_ERROR', message: err });
  }
  return new IpcRequestError({
    code: 'UNKNOWN_ERROR',
    message: err instanceof Error ? err.message : '未知错误',
  });
}

export async function invokeCommand<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  try {
    return await invoke<T>(cmd, args);
  } catch (err) {
    throw normalizeError(err);
  }
}
