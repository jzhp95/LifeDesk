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
