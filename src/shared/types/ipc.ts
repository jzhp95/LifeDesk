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
