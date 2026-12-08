import { defineStore } from 'pinia';
import { ref } from 'vue';
import type {
  AccountDto,
  AdjustBalanceInput,
  CreateAccountInput,
  UpdateAccountInput,
} from '@/shared/types/ipc';
import {
  adjustAccountBalance,
  createAccount,
  listAccounts,
  setAccountArchived,
  updateAccount,
} from './api';

export const useAccountsStore = defineStore('accounts', () => {
  const items = ref<AccountDto[]>([]);
  const includeArchived = ref(false);
  const loading = ref(false);
  const errorMessage = ref<string | null>(null);

  async function load(): Promise<void> {
    loading.value = true;
    errorMessage.value = null;
    try {
      items.value = await listAccounts(includeArchived.value);
    } catch (err) {
      errorMessage.value = err instanceof Error ? err.message : '加载账户失败';
    } finally {
      loading.value = false;
    }
  }

  async function create(input: CreateAccountInput): Promise<AccountDto> {
    const created = await createAccount(input);
    await load();
    return created;
  }

  async function update(input: UpdateAccountInput): Promise<AccountDto> {
    const updated = await updateAccount(input);
    await load();
    return updated;
  }

  async function toggleArchive(id: string, archived: boolean): Promise<void> {
    await setAccountArchived(id, archived);
    await load();
  }

  async function adjustBalance(input: AdjustBalanceInput): Promise<void> {
    await adjustAccountBalance(input);
    await load();
  }

  return {
    items,
    includeArchived,
    loading,
    errorMessage,
    load,
    create,
    update,
    toggleArchive,
    adjustBalance,
  };
});
