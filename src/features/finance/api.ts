import {
  invokeCommand,
  type BudgetStatusDto,
  type CategoryDto,
  type CategoryKind,
  type ExportResultDto,
  type ImportColumnMapping,
  type ImportCommitResultDto,
  type ImportPreviewDto,
  type JournalEntryDto,
  type MonthlyFinanceSummaryDto,
  type ParsedImportRow,
  type TransactionKind,
} from '@/shared/types/ipc';

export function listCategories(includeArchived: boolean): Promise<CategoryDto[]> {
  return invokeCommand<CategoryDto[]>('list_categories', { includeArchived });
}

export function createCategory(input: {
  name: string;
  kind: CategoryKind;
  parentId?: string;
}): Promise<CategoryDto> {
  return invokeCommand<CategoryDto>('create_category', { input });
}

export function setCategoryArchived(id: string, archived: boolean): Promise<CategoryDto> {
  return invokeCommand<CategoryDto>('set_category_archived', { id, archived });
}

export function recordTransaction(input: {
  kind: TransactionKind;
  accountId: string;
  counterpartyAccountId?: string;
  categoryId?: string;
  amountMinor: number;
  occurredOn: string;
  note?: string;
  tags?: string[];
}): Promise<JournalEntryDto> {
  return invokeCommand<JournalEntryDto>('record_transaction', { input });
}

export function recordRefund(input: {
  originalEntryId: string;
  amountMinor: number;
  occurredOn: string;
  note?: string;
}): Promise<JournalEntryDto> {
  return invokeCommand<JournalEntryDto>('record_refund', { input });
}

export function reverseEntry(input: {
  entryId: string;
  occurredOn: string;
  note?: string;
}): Promise<JournalEntryDto> {
  return invokeCommand<JournalEntryDto>('reverse_entry', { input });
}

export function listJournalEntries(filter: {
  startDate?: string;
  endDate?: string;
  accountId?: string;
  categoryId?: string;
  kind?: string;
  query?: string;
  limit?: number;
}): Promise<JournalEntryDto[]> {
  return invokeCommand<JournalEntryDto[]>('list_journal_entries', { filter });
}

export function getMonthlySummary(
  yearMonth: string,
  currency: string,
): Promise<MonthlyFinanceSummaryDto> {
  return invokeCommand<MonthlyFinanceSummaryDto>('get_monthly_finance_summary', {
    yearMonth,
    currency,
  });
}

export function listBudgets(
  periodStart?: string,
  periodEnd?: string,
): Promise<BudgetStatusDto[]> {
  return invokeCommand<BudgetStatusDto[]>('list_budgets', { periodStart, periodEnd });
}

export function upsertBudget(input: {
  categoryId: string;
  periodStart: string;
  periodEnd: string;
  currency: string;
  limitMinor: number;
}): Promise<BudgetStatusDto> {
  return invokeCommand<BudgetStatusDto>('upsert_budget', { input });
}

export function deleteBudget(id: string): Promise<void> {
  return invokeCommand<void>('delete_budget', { id });
}

export function previewImportBytes(
  fileName: string,
  bytes: number[],
  accountId: string,
  currency: string,
  mapping: ImportColumnMapping,
): Promise<ImportPreviewDto> {
  return invokeCommand<ImportPreviewDto>('preview_import_bytes', {
    fileName,
    bytes,
    accountId,
    currency,
    mapping,
  });
}

export function commitImportRows(
  accountId: string,
  rows: ParsedImportRow[],
): Promise<ImportCommitResultDto> {
  return invokeCommand<ImportCommitResultDto>('commit_import_rows', { accountId, rows });
}

export function exportLedgerCsv(filter: Record<string, unknown>): Promise<ExportResultDto> {
  return invokeCommand<ExportResultDto>('export_ledger_csv', { filter });
}

export function exportLedgerJson(filter: Record<string, unknown>): Promise<ExportResultDto> {
  return invokeCommand<ExportResultDto>('export_ledger_json', { filter });
}
