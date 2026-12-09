<script setup lang="ts">
import { computed, h, onMounted, reactive, ref } from 'vue';
import {
  NAlert,
  NButton,
  NCard,
  NDataTable,
  NDrawer,
  NDrawerContent,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NPopconfirm,
  NProgress,
  NRadioButton,
  NRadioGroup,
  NSelect,
  NSpace,
  NTabPane,
  NTabs,
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useAccountsStore } from '@/features/accounts/store';
import { useSettingsStore } from '@/features/settings/store';
import type {
  CategoryKind,
  ImportPreviewDto,
  JournalEntryDto,
  TransactionKind,
} from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';
import {
  commitImportRows,
  createCategory,
  deleteBudget,
  exportLedgerCsv,
  exportLedgerJson,
  previewImportBytes,
  recordRefund,
  recordTransaction,
  reverseEntry,
  setCategoryArchived,
  upsertBudget,
} from './api';
import { useFinanceStore } from './store';

const message = useMessage();
const financeStore = useFinanceStore();
const accountsStore = useAccountsStore();
const settingsStore = useSettingsStore();

const todayYmd = (): string => new Date().toISOString().slice(0, 10);
const currentYm = (): string => new Date().toISOString().slice(0, 7);

const activeTab = ref('ledger');
const filterState = reactive({
  query: '',
  kind: null as string | null,
  accountId: null as string | null,
  categoryId: null as string | null,
});

// Record transaction drawer
const txDrawerOpen = ref(false);
const txSubmitting = ref(false);
const txForm = reactive({
  kind: 'expense' as TransactionKind,
  accountId: '',
  counterpartyAccountId: '',
  categoryId: '',
  amountText: '',
  occurredOn: todayYmd(),
  note: '',
  tagsText: '',
});

// Refund modal
const refundModalOpen = ref(false);
const refundTarget = ref<JournalEntryDto | null>(null);
const refundForm = reactive({
  amountText: '',
  occurredOn: todayYmd(),
  note: '',
});

// Category form
const catForm = reactive({
  name: '',
  kind: 'expense' as CategoryKind,
});

// Budget form
const budgetForm = reactive({
  categoryId: '',
  periodStart: `${currentYm()}-01`,
  periodEnd: new Date(new Date().getFullYear(), new Date().getMonth() + 1, 0)
    .toISOString()
    .slice(0, 10),
  limitText: '',
});

// Import state
const importAccountId = ref('');
const importFileName = ref('');
const importBytes = ref<number[]>([]);
const importMapping = reactive({
  dateCol: 0,
  kindCol: 1,
  amountCol: 2,
  categoryCol: 3 as number | undefined,
  noteCol: 4 as number | undefined,
});
const importPreview = ref<ImportPreviewDto | null>(null);
const importing = ref(false);

const activeAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && (a.kind === 'asset' || a.kind === 'liability')),
);

const activeCategories = computed(() =>
  financeStore.categories.filter((c) => !c.archivedAt),
);

const txCategoryOptions = computed(() =>
  activeCategories.value
    .filter((c) => c.kind === txForm.kind)
    .map((c) => ({ label: c.name, value: c.id })),
);

const expenseCategoryOptions = computed(() =>
  activeCategories.value
    .filter((c) => c.kind === 'expense')
    .map((c) => ({ label: c.name, value: c.id })),
);

const accountOptions = computed(() =>
  activeAccounts.value.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id })),
);

async function reloadAll(): Promise<void> {
  await accountsStore.load();
  await financeStore.loadAll(currentYm(), settingsStore.settings.baseCurrency || 'CNY');
}

onMounted(async () => {
  await settingsStore.load();
  await reloadAll();
});

function openRecordDrawer(): void {
  txForm.kind = 'expense';
  txForm.accountId = activeAccounts.value[0]?.id ?? '';
  txForm.counterpartyAccountId = activeAccounts.value[1]?.id ?? '';
  txForm.categoryId = '';
  txForm.amountText = '';
  txForm.occurredOn = todayYmd();
  txForm.note = '';
  txForm.tagsText = '';
  txDrawerOpen.value = true;
}

async function handleRecordTx(): Promise<void> {
  const acc = activeAccounts.value.find((a) => a.id === txForm.accountId);
  if (!acc) {
    message.warning('请先创建并选择账户');
    return;
  }

  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(txForm.amountText, acc.currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额格式错误');
    return;
  }

  const tags = txForm.tagsText
    .split(/[,，]/)
    .map((s) => s.trim())
    .filter(Boolean);

  txSubmitting.value = true;
  try {
    await recordTransaction({
      kind: txForm.kind,
      accountId: txForm.accountId,
      counterpartyAccountId: txForm.kind === 'transfer' ? txForm.counterpartyAccountId : undefined,
      categoryId: txForm.kind === 'transfer' ? undefined : txForm.categoryId || undefined,
      amountMinor,
      occurredOn: txForm.occurredOn,
      note: txForm.note || undefined,
      tags: tags.length > 0 ? tags : undefined,
    });
    message.success('记账成功');
    txDrawerOpen.value = false;
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '记账失败');
  } finally {
    txSubmitting.value = false;
  }
}

function openRefundModal(row: JournalEntryDto): void {
  refundTarget.value = row;
  refundForm.amountText = '';
  refundForm.occurredOn = todayYmd();
  refundForm.note = '';
  refundModalOpen.value = true;
}

async function handleRefundSubmit(): Promise<void> {
  if (!refundTarget.value) return;
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(refundForm.amountText, refundTarget.value.currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '退款金额无效');
    return;
  }

  try {
    await recordRefund({
      originalEntryId: refundTarget.value.id,
      amountMinor,
      occurredOn: refundForm.occurredOn,
      note: refundForm.note || undefined,
    });
    message.success('退款已录入');
    refundModalOpen.value = false;
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '退款失败');
  }
}

async function handleReverse(row: JournalEntryDto): Promise<void> {
  try {
    await reverseEntry({
      entryId: row.id,
      occurredOn: todayYmd(),
      note: `冲正：${row.note ?? row.categoryName ?? row.kind}`,
    });
    message.success('已生成冲正分录');
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '冲正失败');
  }
}

async function handleCreateCategory(): Promise<void> {
  try {
    await createCategory({ name: catForm.name, kind: catForm.kind });
    catForm.name = '';
    message.success('分类已添加');
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加分类失败');
  }
}

async function handleSaveBudget(): Promise<void> {
  if (!budgetForm.categoryId) {
    message.warning('请选择支出分类');
    return;
  }
  const currency = settingsStore.settings.baseCurrency || 'CNY';
  let limitMinor: number;
  try {
    limitMinor = parseDecimalToMinor(budgetForm.limitText, currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '预算金额无效');
    return;
  }

  try {
    await upsertBudget({
      categoryId: budgetForm.categoryId,
      periodStart: budgetForm.periodStart,
      periodEnd: budgetForm.periodEnd,
      currency,
      limitMinor,
    });
    budgetForm.limitText = '';
    message.success('预算已保存');
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存预算失败');
  }
}

async function handleFileSelected(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  importFileName.value = file.name;
  const buf = await file.arrayBuffer();
  importBytes.value = Array.from(new Uint8Array(buf));
  importPreview.value = null;
}

async function handlePreviewImport(): Promise<void> {
  const acc = activeAccounts.value.find((a) => a.id === importAccountId.value);
  if (!acc) {
    message.warning('请选择导入目标账户');
    return;
  }
  if (importBytes.value.length === 0) {
    message.warning('请先选择 CSV 或 XLSX 文件');
    return;
  }

  importing.value = true;
  try {
    importPreview.value = await previewImportBytes(
      importFileName.value,
      importBytes.value,
      acc.id,
      acc.currency,
      importMapping,
    );
  } catch (err) {
    message.error(err instanceof Error ? err.message : '解析文件失败');
  } finally {
    importing.value = false;
  }
}

async function handleCommitImport(): Promise<void> {
  if (!importPreview.value || !importAccountId.value) return;
  importing.value = true;
  try {
    const res = await commitImportRows(importAccountId.value, importPreview.value.validRows);
    message.success(`导入完成：新增 ${res.insertedCount} 条，去重跳过 ${res.skippedCount} 条`);
    importPreview.value = null;
    await reloadAll();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '导入提交失败');
  } finally {
    importing.value = false;
  }
}

async function handleExport(type: 'csv' | 'json'): Promise<void> {
  try {
    const res =
      type === 'csv' ? await exportLedgerCsv({}) : await exportLedgerJson({});
    message.success(`已导出 ${res.recordCount} 条记录至：${res.filePath}`);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '导出失败');
  }
}

const kindTagMap: Record<string, { label: string; type: 'success' | 'error' | 'info' | 'warning' | 'default' }> = {
  income: { label: '收入', type: 'success' },
  expense: { label: '支出', type: 'error' },
  transfer: { label: '转账', type: 'info' },
  refund: { label: '退款', type: 'warning' },
  reversal: { label: '冲正', type: 'default' },
  opening: { label: '期初', type: 'default' },
  adjustment: { label: '调账', type: 'default' },
};

const ledgerColumns = computed<DataTableColumns<JournalEntryDto>>(() => [
  { title: '日期', key: 'occurredOn', width: 110 },
  {
    title: '类型',
    key: 'kind',
    width: 84,
    render: (row) => {
      const cfg = kindTagMap[row.kind] ?? { label: row.kind, type: 'default' as const };
      return h(NTag, { size: 'small', type: cfg.type, bordered: false }, { default: () => cfg.label });
    },
  },
  {
    title: '账户 / 流向',
    key: 'accountName',
    render: (row) =>
      row.counterpartyAccountName
        ? `${row.accountName} → ${row.counterpartyAccountName}`
        : row.accountName,
  },
  {
    title: '分类 / 备注',
    key: 'categoryName',
    render: (row) => {
      const main = row.categoryName ? `${row.categoryName}` : '-';
      return row.note ? `${main} · ${row.note}` : main;
    },
  },
  {
    title: '金额',
    key: 'amountMinor',
    align: 'right',
    width: 140,
    render: (row) =>
      h(
        'span',
        { class: 'font-mono tabular-nums font-medium' },
        formatMinorToDisplay(row.amountMinor, row.currency),
      ),
  },
  {
    title: '操作',
    key: 'actions',
    width: 160,
    render: (row) =>
      h(NSpace, { size: 'small' }, () => [
        row.kind === 'expense'
          ? h(
              NButton,
              { size: 'small', secondary: true, onClick: () => openRefundModal(row) },
              { default: () => '退款' },
            )
          : null,
        row.kind !== 'reversal' && row.kind !== 'opening' && row.kind !== 'adjustment'
          ? h(
              NPopconfirm,
              { onPositiveClick: () => handleReverse(row) },
              {
                trigger: () =>
                  h(NButton, { size: 'small', secondary: true, type: 'warning' }, { default: () => '冲正' }),
                default: () => '冲正将生成等额反向分录并保留原记录，确认冲正？',
              },
            )
          : null,
      ]),
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          财务与预算
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          复式记账流水、分类预算控制及本地 CSV/XLSX 导入导出
        </p>
      </div>
      <NSpace>
        <NButton @click="handleExport('csv')">导出 CSV</NButton>
        <NButton @click="handleExport('json')">导出 JSON</NButton>
        <NButton type="primary" @click="openRecordDrawer">记一笔</NButton>
      </NSpace>
    </div>

    <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">本月收入 ({{ financeStore.monthlySummary?.currency ?? 'CNY' }})</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums" style="color: var(--pos-positive)">
          {{
            financeStore.monthlySummary && financeStore.monthlySummary.entryCount > 0
              ? formatMinorToDisplay(financeStore.monthlySummary.incomeMinor, financeStore.monthlySummary.currency)
              : '未录入'
          }}
        </div>
      </NCard>
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">本月净支出</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums" style="color: var(--pos-negative)">
          {{
            financeStore.monthlySummary && financeStore.monthlySummary.entryCount > 0
              ? formatMinorToDisplay(financeStore.monthlySummary.expenseMinor, financeStore.monthlySummary.currency)
              : '未录入'
          }}
        </div>
      </NCard>
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">本月结余</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums" style="color: var(--pos-text)">
          {{
            financeStore.monthlySummary && financeStore.monthlySummary.entryCount > 0
              ? formatMinorToDisplay(financeStore.monthlySummary.surplusMinor, financeStore.monthlySummary.currency)
              : '未录入'
          }}
        </div>
      </NCard>
    </div>

    <NCard size="medium">
      <NTabs v-model:value="activeTab" type="line">
        <NTabPane name="ledger" tab="记账流水">
          <div class="mb-4 flex flex-wrap items-center gap-2">
            <NInput
              v-model:value="filterState.query"
              placeholder="搜索备注或分类"
              clearable
              style="width: 220px"
            />
            <NSelect
              v-model:value="filterState.kind"
              placeholder="全部类型"
              clearable
              style="width: 130px"
              :options="[
                { label: '收入', value: 'income' },
                { label: '支出', value: 'expense' },
                { label: '转账', value: 'transfer' },
                { label: '退款', value: 'refund' },
                { label: '冲正', value: 'reversal' },
              ]"
            />
            <NSelect
              v-model:value="filterState.accountId"
              placeholder="全部账户"
              clearable
              style="width: 180px"
              :options="accountOptions"
            />
            <NButton
              @click="
                financeStore.refreshFiltered({
                  query: filterState.query || undefined,
                  kind: filterState.kind || undefined,
                  accountId: filterState.accountId || undefined,
                })
              "
            >
              筛选
            </NButton>
          </div>

          <NEmpty
            v-if="!financeStore.loading && financeStore.entries.length === 0"
            description="暂无财务流水，点击右上角“记一笔”或通过导入功能添加"
          />
          <NDataTable
            v-else
            :columns="ledgerColumns"
            :data="financeStore.entries"
            :loading="financeStore.loading"
            :bordered="false"
            :scroll-x="820"
          />
        </NTabPane>

        <NTabPane name="budgets" tab="分类与预算">
          <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
            <div class="space-y-4">
              <div class="text-sm font-semibold">新增收支分类</div>
              <div class="flex flex-wrap gap-2">
                <NSelect
                  v-model:value="catForm.kind"
                  style="width: 110px"
                  :options="[
                    { label: '支出', value: 'expense' },
                    { label: '收入', value: 'income' },
                  ]"
                />
                <NInput v-model:value="catForm.name" placeholder="分类名称（如 餐饮）" style="width: 200px" />
                <NButton type="primary" @click="handleCreateCategory">添加</NButton>
              </div>

              <div class="space-y-2">
                <div
                  v-for="cat in financeStore.categories"
                  :key="cat.id"
                  class="flex items-center justify-between rounded-lg px-3 py-2 text-sm"
                  style="border: 1px solid var(--pos-line)"
                >
                  <div class="flex items-center gap-2">
                    <NTag size="small" :type="cat.kind === 'income' ? 'success' : 'error'" :bordered="false">
                      {{ cat.kind === 'income' ? '收入' : '支出' }}
                    </NTag>
                    <span>{{ cat.name }}</span>
                    <NTag v-if="cat.archivedAt" size="small" :bordered="false">已归档</NTag>
                  </div>
                  <NButton
                    size="tiny"
                    secondary
                    @click="setCategoryArchived(cat.id, !cat.archivedAt).then(() => reloadAll())"
                  >
                    {{ cat.archivedAt ? '恢复' : '归档' }}
                  </NButton>
                </div>
              </div>
            </div>

            <div class="space-y-4">
              <div class="text-sm font-semibold">设置分类预算</div>
              <div class="grid grid-cols-2 gap-2">
                <NSelect
                  v-model:value="budgetForm.categoryId"
                  placeholder="选择支出分类"
                  :options="expenseCategoryOptions"
                />
                <NInput v-model:value="budgetForm.limitText" placeholder="预算上限（如 2000）" />
                <NInput v-model:value="budgetForm.periodStart" placeholder="开始 YYYY-MM-DD" />
                <NInput v-model:value="budgetForm.periodEnd" placeholder="结束 YYYY-MM-DD" />
              </div>
              <NButton type="primary" @click="handleSaveBudget">保存预算</NButton>

              <NEmpty v-if="financeStore.budgets.length === 0" description="尚未设置分类预算" />
              <div v-else class="space-y-3">
                <div
                  v-for="b in financeStore.budgets"
                  :key="b.id"
                  class="rounded-lg p-3"
                  style="border: 1px solid var(--pos-line)"
                >
                  <div class="flex items-center justify-between text-sm">
                    <span class="font-medium">{{ b.categoryName }} ({{ b.periodStart }} ~ {{ b.periodEnd }})</span>
                    <NSpace size="small">
                      <NTag v-if="b.overspentMinor > 0" type="error" size="small" :bordered="false">
                        超支 {{ formatMinorToDisplay(b.overspentMinor, b.currency) }}
                      </NTag>
                      <NButton size="tiny" quaternary type="error" @click="deleteBudget(b.id).then(() => reloadAll())">
                        删除
                      </NButton>
                    </NSpace>
                  </div>
                  <div class="mt-2">
                    <NProgress
                      type="line"
                      :percentage="b.limitMinor > 0 ? Math.min(100, Math.round((b.spentMinor / b.limitMinor) * 100)) : 100"
                      :status="b.overspentMinor > 0 ? 'error' : 'success'"
                      :show-indicator="false"
                    />
                  </div>
                  <div class="mt-1 flex justify-between font-mono text-xs tabular-nums" style="color: var(--pos-muted)">
                    <span>已用 {{ formatMinorToDisplay(b.spentMinor, b.currency) }}</span>
                    <span>上限 {{ formatMinorToDisplay(b.limitMinor, b.currency) }}</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </NTabPane>

        <NTabPane name="import" tab="批量导入">
          <div class="space-y-4">
            <NAlert type="info" :bordered="false">
              支持 CSV 与 XLSX/XLS 文件（最大 20 MB）；系统按来源去重键幂等提交，重复导入不会产生重复流水。
            </NAlert>

            <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
              <div>
                <div class="mb-1 text-xs" style="color: var(--pos-muted)">目标账户</div>
                <NSelect v-model:value="importAccountId" placeholder="选择导入账户" :options="accountOptions" />
              </div>
              <div>
                <div class="mb-1 text-xs" style="color: var(--pos-muted)">选择账单文件</div>
                <input type="file" accept=".csv,.xlsx,.xls" @change="handleFileSelected" />
              </div>
              <div>
                <div class="mb-1 text-xs" style="color: var(--pos-muted)">日期 / 类型 / 金额列索引 (0起)</div>
                <div class="flex gap-1">
                  <NInputNumber v-model:value="importMapping.dateCol" :min="0" size="small" />
                  <NInputNumber v-model:value="importMapping.kindCol" :min="0" size="small" />
                  <NInputNumber v-model:value="importMapping.amountCol" :min="0" size="small" />
                </div>
              </div>
              <div class="flex items-end gap-2">
                <NButton :loading="importing" @click="handlePreviewImport">预览校验</NButton>
                <NButton
                  v-if="importPreview && importPreview.validRows.length > 0"
                  type="primary"
                  :loading="importing"
                  @click="handleCommitImport"
                >
                  提交有效行 ({{ importPreview.validRows.length }})
                </NButton>
              </div>
            </div>

            <div v-if="importPreview" class="space-y-3">
              <div class="text-sm">
                总行数：<strong>{{ importPreview.totalRows }}</strong>，
                有效：<strong style="color: var(--pos-positive)">{{ importPreview.validRows.length }}</strong>，
                错误：<strong style="color: var(--pos-negative)">{{ importPreview.errorRows.length }}</strong>
              </div>
              <NAlert v-if="importPreview.errorRows.length > 0" type="warning" :bordered="false">
                <div v-for="err in importPreview.errorRows.slice(0, 10)" :key="`${err.rowNumber}-${err.field}`">
                  第 {{ err.rowNumber }} 行 [{{ err.field }}]：{{ err.message }}
                </div>
              </NAlert>
            </div>
          </div>
        </NTabPane>
      </NTabs>
    </NCard>

    <NDrawer v-model:show="txDrawerOpen" :width="420" :mask-closable="true">
      <NDrawerContent title="记一笔" closable>
        <NForm label-placement="top">
          <NFormItem label="交易类型">
            <NRadioGroup v-model:value="txForm.kind">
              <NRadioButton value="expense">支出</NRadioButton>
              <NRadioButton value="income">收入</NRadioButton>
              <NRadioButton value="transfer">内部转账</NRadioButton>
            </NRadioGroup>
          </NFormItem>
          <NFormItem :label="txForm.kind === 'transfer' ? '转出账户' : '账户'">
            <NSelect v-model:value="txForm.accountId" :options="accountOptions" />
          </NFormItem>
          <NFormItem v-if="txForm.kind === 'transfer'" label="转入账户">
            <NSelect v-model:value="txForm.counterpartyAccountId" :options="accountOptions" />
          </NFormItem>
          <NFormItem v-else label="分类">
            <NSelect v-model:value="txForm.categoryId" :options="txCategoryOptions" placeholder="请选择分类" />
          </NFormItem>
          <NFormItem label="金额">
            <NInput v-model:value="txForm.amountText" placeholder="例如 128.50" />
          </NFormItem>
          <NFormItem label="日期">
            <NInput v-model:value="txForm.occurredOn" placeholder="YYYY-MM-DD" />
          </NFormItem>
          <NFormItem label="标签（逗号分隔）">
            <NInput v-model:value="txForm.tagsText" placeholder="例如：日常,报销" />
          </NFormItem>
          <NFormItem label="备注">
            <NInput v-model:value="txForm.note" placeholder="可选" />
          </NFormItem>
        </NForm>
        <template #footer>
          <div class="flex justify-end gap-2">
            <NButton @click="txDrawerOpen = false">取消</NButton>
            <NButton type="primary" :loading="txSubmitting" @click="handleRecordTx">保存</NButton>
          </div>
        </template>
      </NDrawerContent>
    </NDrawer>

    <NModal v-model:show="refundModalOpen" preset="card" title="录入支出退款" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="退款金额">
          <NInput v-model:value="refundForm.amountText" placeholder="不能超过原支出" />
        </NFormItem>
        <NFormItem label="退款日期">
          <NInput v-model:value="refundForm.occurredOn" />
        </NFormItem>
        <NFormItem label="备注">
          <NInput v-model:value="refundForm.note" />
        </NFormItem>
      </NForm>
      <template #footer>
        <div class="flex justify-end gap-2">
          <NButton @click="refundModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRefundSubmit">确认退款</NButton>
        </div>
      </template>
    </NModal>
  </div>
</template>
