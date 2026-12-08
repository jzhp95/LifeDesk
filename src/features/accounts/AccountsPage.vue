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
  NModal,
  NPopconfirm,
  NSelect,
  NSpace,
  NSwitch,
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { IpcRequestError, type AccountDto, type AccountKind } from '@/shared/types/ipc';
import { formatMinorToDisplay, getCurrencyFractionDigits, parseDecimalToMinor } from '@/shared/utils/money';
import { adjustBalanceSchema, createAccountSchema, updateAccountSchema } from './schema';
import { useAccountsStore } from './store';

const message = useMessage();
const store = useAccountsStore();

const searchQuery = ref('');
const drawerOpen = ref(false);
const editingAccount = ref<AccountDto | null>(null);
const submitting = ref(false);
const fieldErrors = ref<Record<string, string>>({});
const formBannerError = ref<string | null>(null);

const todayYmd = (): string => new Date().toISOString().slice(0, 10);

const form = reactive<{
  name: string;
  kind: AccountKind;
  subtype: string;
  currency: string;
  openingBalanceText: string;
  occurredOn: string;
}>({
  name: '',
  kind: 'asset',
  subtype: 'bank',
  currency: 'CNY',
  openingBalanceText: '0',
  occurredOn: todayYmd(),
});

const adjustModalOpen = ref(false);
const adjustTarget = ref<AccountDto | null>(null);
const adjustForm = reactive({
  targetBalanceText: '0',
  occurredOn: todayYmd(),
  note: '',
});
const adjustErrors = ref<Record<string, string>>({});

const kindLabels: Record<AccountKind, string> = {
  asset: '资产',
  liability: '负债',
  income: '收入',
  expense: '支出',
  equity: '权益',
};

const kindOptions = [
  { label: '资产（银行卡/现金/证券账户）', value: 'asset' },
  { label: '负债（信用卡/贷款账户）', value: 'liability' },
  { label: '收入', value: 'income' },
  { label: '支出', value: 'expense' },
  { label: '权益', value: 'equity' },
];

const subtypeOptions = [
  { label: '银行储蓄 (bank)', value: 'bank' },
  { label: '现金 (cash)', value: 'cash' },
  { label: '电子钱包 (wallet)', value: 'wallet' },
  { label: '信用卡 (credit_card)', value: 'credit_card' },
  { label: '证券/基金 (brokerage)', value: 'brokerage' },
  { label: '住房公积金 (housing_fund)', value: 'housing_fund' },
  { label: '贷款 (loan)', value: 'loan' },
  { label: '其他 (other)', value: 'other' },
];

onMounted(() => {
  void store.load();
});

const filteredAccounts = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return store.items;
  return store.items.filter(
    (a) =>
      a.name.toLowerCase().includes(q) ||
      a.currency.toLowerCase().includes(q) ||
      a.subtype.toLowerCase().includes(q),
  );
});

const activeCount = computed(() => store.items.filter((a) => !a.archivedAt).length);

function openCreateDrawer(): void {
  editingAccount.value = null;
  fieldErrors.value = {};
  formBannerError.value = null;
  form.name = '';
  form.kind = 'asset';
  form.subtype = 'bank';
  form.currency = 'CNY';
  form.openingBalanceText = '0';
  form.occurredOn = todayYmd();
  drawerOpen.value = true;
}

function openEditDrawer(row: AccountDto): void {
  editingAccount.value = row;
  fieldErrors.value = {};
  formBannerError.value = null;
  form.name = row.name;
  form.kind = row.kind;
  form.subtype = row.subtype;
  form.currency = row.currency;
  drawerOpen.value = true;
}

async function handleSubmitAccount(): Promise<void> {
  fieldErrors.value = {};
  formBannerError.value = null;
  submitting.value = true;

  try {
    if (editingAccount.value) {
      const parsed = updateAccountSchema.safeParse({
        name: form.name,
        subtype: form.subtype,
      });
      if (!parsed.success) {
        for (const issue of parsed.error.issues) {
          const key = String(issue.path[0] ?? 'form');
          fieldErrors.value[key] = issue.message;
        }
        return;
      }
      await store.update({
        id: editingAccount.value.id,
        name: parsed.data.name,
        subtype: parsed.data.subtype,
      });
      message.success('账户已更新');
      drawerOpen.value = false;
      return;
    }

    const parsed = createAccountSchema.safeParse(form);
    if (!parsed.success) {
      for (const issue of parsed.error.issues) {
        const key = String(issue.path[0] ?? 'form');
        fieldErrors.value[key] = issue.message;
      }
      return;
    }

    let openingMinor: number;
    try {
      openingMinor = parseDecimalToMinor(parsed.data.openingBalanceText, parsed.data.currency);
    } catch (err) {
      fieldErrors.value.openingBalanceText = err instanceof Error ? err.message : '金额格式错误';
      return;
    }

    await store.create({
      name: parsed.data.name,
      kind: parsed.data.kind,
      subtype: parsed.data.subtype,
      currency: parsed.data.currency,
      openingBalanceMinor: openingMinor,
      occurredOn: parsed.data.occurredOn,
    });
    message.success('账户已创建');
    drawerOpen.value = false;
  } catch (err) {
    if (err instanceof IpcRequestError && err.field) {
      fieldErrors.value[err.field] = err.message;
    } else {
      formBannerError.value = err instanceof Error ? err.message : '保存账户失败';
    }
  } finally {
    submitting.value = false;
  }
}

function openAdjustModal(row: AccountDto): void {
  adjustTarget.value = row;
  adjustErrors.value = {};
  const digits = getCurrencyFractionDigits(row.currency);
  adjustForm.targetBalanceText =
    digits === 0
      ? String(row.balanceMinor)
      : (row.balanceMinor / 100).toFixed(digits);
  adjustForm.occurredOn = todayYmd();
  adjustForm.note = '';
  adjustModalOpen.value = true;
}

async function handleAdjustSubmit(): Promise<void> {
  if (!adjustTarget.value) return;
  adjustErrors.value = {};
  const parsed = adjustBalanceSchema.safeParse(adjustForm);
  if (!parsed.success) {
    for (const issue of parsed.error.issues) {
      const key = String(issue.path[0] ?? 'form');
      adjustErrors.value[key] = issue.message;
    }
    return;
  }

  let targetMinor: number;
  try {
    targetMinor = parseDecimalToMinor(
      parsed.data.targetBalanceText,
      adjustTarget.value.currency,
    );
  } catch (err) {
    adjustErrors.value.targetBalanceText = err instanceof Error ? err.message : '金额无效';
    return;
  }

  submitting.value = true;
  try {
    await store.adjustBalance({
      accountId: adjustTarget.value.id,
      targetBalanceMinor: targetMinor,
      occurredOn: parsed.data.occurredOn,
      note: parsed.data.note,
    });
    message.success('余额已通过平衡调整分录更新');
    adjustModalOpen.value = false;
  } catch (err) {
    message.error(err instanceof Error ? err.message : '调整失败');
  } finally {
    submitting.value = false;
  }
}

async function handleToggleArchive(row: AccountDto): Promise<void> {
  try {
    await store.toggleArchive(row.id, !row.archivedAt);
    message.success(row.archivedAt ? '账户已恢复' : '账户已归档（历史记录保留）');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '操作失败');
  }
}

const columns = computed<DataTableColumns<AccountDto>>(() => [
  {
    title: '账户名称',
    key: 'name',
    render: (row) =>
      h('div', { class: 'flex items-center gap-2' }, [
        h('span', { class: 'font-medium' }, row.name),
        row.archivedAt
          ? h(NTag, { size: 'small', bordered: false }, { default: () => '已归档' })
          : null,
      ]),
  },
  {
    title: '类型',
    key: 'kind',
    width: 90,
    render: (row) => kindLabels[row.kind],
  },
  {
    title: '子类型',
    key: 'subtype',
    width: 130,
  },
  {
    title: '币种',
    key: 'currency',
    width: 80,
  },
  {
    title: '当前余额',
    key: 'balanceMinor',
    align: 'right',
    render: (row) =>
      h(
        'span',
        { class: 'font-mono tabular-nums font-medium' },
        formatMinorToDisplay(row.balanceMinor, row.currency),
      ),
  },
  {
    title: '操作',
    key: 'actions',
    width: 240,
    render: (row) =>
      h(NSpace, { size: 'small' }, () => [
        h(
          NButton,
          { size: 'small', secondary: true, onClick: () => openEditDrawer(row) },
          { default: () => '编辑' },
        ),
        row.kind === 'asset' || row.kind === 'liability'
          ? h(
              NButton,
              {
                size: 'small',
                secondary: true,
                disabled: Boolean(row.archivedAt),
                onClick: () => openAdjustModal(row),
              },
              { default: () => '调账' },
            )
          : null,
        h(
          NPopconfirm,
          {
            onPositiveClick: () => handleToggleArchive(row),
          },
          {
            trigger: () =>
              h(
                NButton,
                { size: 'small', secondary: true, type: row.archivedAt ? 'primary' : 'warning' },
                { default: () => (row.archivedAt ? '恢复' : '归档') },
              ),
            default: () =>
              row.archivedAt
                ? '确认恢复此账户为活跃状态？'
                : '归档后将从默认列表隐藏，历史分录仍完整保留。确认归档？',
          },
        ),
      ]),
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          账户管理
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          统一管理资产、负债与收支权益账户（活跃 {{ activeCount }} 个）
        </p>
      </div>
      <NButton type="primary" @click="openCreateDrawer">
        新建账户
      </NButton>
    </div>

    <NCard size="medium">
      <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
        <NInput
          v-model:value="searchQuery"
          placeholder="搜索账户名称、币种或子类型"
          clearable
          style="max-width: 300px"
        />
        <div class="flex items-center gap-2 text-xs" style="color: var(--pos-muted)">
          <span>显示已归档账户</span>
          <NSwitch
            v-model:value="store.includeArchived"
            @update:value="() => store.load()"
          />
        </div>
      </div>

      <NAlert v-if="store.errorMessage" type="error" :bordered="false" class="mb-4">
        {{ store.errorMessage }}
      </NAlert>

      <NEmpty
        v-if="!store.loading && filteredAccounts.length === 0"
        description="暂无符合条件的账户，点击右上角“新建账户”开始录入"
      />

      <NDataTable
        v-else
        :columns="columns"
        :data="filteredAccounts"
        :loading="store.loading"
        :bordered="false"
        :scroll-x="760"
      />
    </NCard>

    <NDrawer v-model:show="drawerOpen" :width="420" :mask-closable="true">
      <NDrawerContent :title="editingAccount ? '编辑账户' : '新建账户'" closable>
        <NAlert v-if="formBannerError" type="error" :bordered="false" class="mb-4">
          {{ formBannerError }}
        </NAlert>

        <NForm label-placement="top">
          <NFormItem
            label="账户名称"
            :validation-status="fieldErrors.name ? 'error' : undefined"
            :feedback="fieldErrors.name"
          >
            <NInput v-model:value="form.name" placeholder="例如：招商银行储蓄卡" />
          </NFormItem>

          <NFormItem v-if="!editingAccount" label="账户类型">
            <NSelect v-model:value="form.kind" :options="kindOptions" />
          </NFormItem>

          <NFormItem
            label="子类型"
            :validation-status="fieldErrors.subtype ? 'error' : undefined"
            :feedback="fieldErrors.subtype"
          >
            <NSelect v-model:value="form.subtype" filterable tag :options="subtypeOptions" />
          </NFormItem>

          <NFormItem
            v-if="!editingAccount"
            label="币种（ISO 4217）"
            :validation-status="fieldErrors.currency ? 'error' : undefined"
            :feedback="fieldErrors.currency"
          >
            <NInput v-model:value="form.currency" placeholder="CNY" maxlength="3" />
          </NFormItem>

          <NFormItem
            v-if="!editingAccount"
            label="期初余额"
            :validation-status="fieldErrors.openingBalanceText ? 'error' : undefined"
            :feedback="fieldErrors.openingBalanceText"
          >
            <NInput v-model:value="form.openingBalanceText" placeholder="0.00" />
          </NFormItem>

          <NFormItem
            v-if="!editingAccount"
            label="期初日期"
            :validation-status="fieldErrors.occurredOn ? 'error' : undefined"
            :feedback="fieldErrors.occurredOn"
          >
            <NInput v-model:value="form.occurredOn" placeholder="YYYY-MM-DD" />
          </NFormItem>
        </NForm>

        <template #footer>
          <div class="flex justify-end gap-2">
            <NButton @click="drawerOpen = false">取消</NButton>
            <NButton type="primary" :loading="submitting" @click="handleSubmitAccount">
              保存
            </NButton>
          </div>
        </template>
      </NDrawerContent>
    </NDrawer>

    <NModal
      v-model:show="adjustModalOpen"
      preset="card"
      title="余额调整（生成平衡分录）"
      style="width: 420px"
      :mask-closable="true"
    >
      <NForm label-placement="top">
        <NFormItem label="目标账户">
          <NInput :value="adjustTarget?.name" readonly />
        </NFormItem>
        <NFormItem
          label="调整后目标余额"
          :validation-status="adjustErrors.targetBalanceText ? 'error' : undefined"
          :feedback="adjustErrors.targetBalanceText"
        >
          <NInput v-model:value="adjustForm.targetBalanceText" />
        </NFormItem>
        <NFormItem
          label="调整日期"
          :validation-status="adjustErrors.occurredOn ? 'error' : undefined"
          :feedback="adjustErrors.occurredOn"
        >
          <NInput v-model:value="adjustForm.occurredOn" placeholder="YYYY-MM-DD" />
        </NFormItem>
        <NFormItem label="备注">
          <NInput v-model:value="adjustForm.note" placeholder="可选：对账或盘点差异说明" />
        </NFormItem>
      </NForm>
      <template #footer>
        <div class="flex justify-end gap-2">
          <NButton @click="adjustModalOpen = false">取消</NButton>
          <NButton type="primary" :loading="submitting" @click="handleAdjustSubmit">
            确认调整
          </NButton>
        </div>
      </template>
    </NModal>
  </div>
</template>
