import { defineStore } from 'pinia';
import { ref } from 'vue';
import type {
  BudgetStatusDto,
  CategoryDto,
  JournalEntryDto,
  MonthlyFinanceSummaryDto,
} from '@/shared/types/ipc';
import {
  getMonthlySummary,
  listBudgets,
  listCategories,
  listJournalEntries,
} from './api';

export const useFinanceStore = defineStore('finance', () => {
  const categories = ref<CategoryDto[]>([]);
  const entries = ref<JournalEntryDto[]>([]);
  const budgets = ref<BudgetStatusDto[]>([]);
  const monthlySummary = ref<MonthlyFinanceSummaryDto | null>(null);
  const loading = ref(false);
  const errorMessage = ref<string | null>(null);

  async function loadAll(yearMonth: string, currency: string): Promise<void> {
    loading.value = true;
    errorMessage.value = null;
    try {
      const [cats, list, bgs, summary] = await Promise.all([
        listCategories(true),
        listJournalEntries({ limit: 200 }),
        listBudgets(),
        getMonthlySummary(yearMonth, currency),
      ]);
      categories.value = cats;
      entries.value = list;
      budgets.value = bgs;
      monthlySummary.value = summary;
    } catch (err) {
      errorMessage.value = err instanceof Error ? err.message : '加载财务数据失败';
    } finally {
      loading.value = false;
    }
  }

  async function refreshFiltered(filter: {
    startDate?: string;
    endDate?: string;
    accountId?: string;
    categoryId?: string;
    kind?: string;
    query?: string;
  }): Promise<void> {
    loading.value = true;
    try {
      entries.value = await listJournalEntries({ ...filter, limit: 200 });
    } finally {
      loading.value = false;
    }
  }

  return {
    categories,
    entries,
    budgets,
    monthlySummary,
    loading,
    errorMessage,
    loadAll,
    refreshFiltered,
  };
});
