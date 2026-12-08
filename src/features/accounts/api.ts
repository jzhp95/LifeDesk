import {
  invokeCommand,
  type AccountDto,
  type AdjustBalanceInput,
  type CreateAccountInput,
  type UpdateAccountInput,
} from '@/shared/types/ipc';

export function listAccounts(includeArchived: boolean): Promise<AccountDto[]> {
  return invokeCommand<AccountDto[]>('list_accounts', { includeArchived });
}

export function createAccount(input: CreateAccountInput): Promise<AccountDto> {
  return invokeCommand<AccountDto>('create_account', { input });
}

export function updateAccount(input: UpdateAccountInput): Promise<AccountDto> {
  return invokeCommand<AccountDto>('update_account', { input });
}

export function setAccountArchived(id: string, archived: boolean): Promise<AccountDto> {
  return invokeCommand<AccountDto>('set_account_archived', { id, archived });
}

export function adjustAccountBalance(input: AdjustBalanceInput): Promise<AccountDto> {
  return invokeCommand<AccountDto>('adjust_account_balance', { input });
}
