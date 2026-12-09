<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import {
  NButton,
  NCard,
  NDataTable,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NSelect,
  NSpace,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useAccountsStore } from '@/features/accounts/store';
import { invokeCommand, type HousingEventDto, type HousingSummaryDto } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const accountsStore = useAccountsStore();

const events = ref<HousingEventDto[]>([]);
const summary = ref<HousingSummaryDto | null>(null);
const selectedAccountId = ref<string>('');
const modalOpen = ref(false);

const form = reactive({
  accountId: '',
  targetBankAccountId: '',
  kind: 'personal_deposit',
  occurredOn: new Date().toISOString().slice(0, 10),
  amountText: '',
  note: '',
});

const assetAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && a.kind === 'asset'),
);

async function loadData(): Promise<void> {
  await accountsStore.load();
  if (!selectedAccountId.value) {
    const hf = assetAccounts.value.find((a) => a.subtype === 'housing_fund') ?? assetAccounts.value[0];
    selectedAccountId.value = hf?.id ?? '';
  }
  events.value = await invokeCommand<HousingEventDto[]>('list_housing_events', {
    accountId: selectedAccountId.value || undefined,
  });
  if (selectedAccountId.value) {
    summary.value = await invokeCommand<HousingSummaryDto>('get_housing_summary', {
      accountId: selectedAccountId.value,
    });
  }
}

onMounted(() => {
  void loadData();
});

async function handleRecord(): Promise<void> {
  const acc = assetAccounts.value.find((a) => a.id === form.accountId);
  if (!acc) return;
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(form.amountText, acc.currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额无效');
    return;
  }

  try {
    await invokeCommand('record_housing_event', {
      input: {
        accountId: form.accountId,
        targetBankAccountId: form.kind === 'withdrawal' ? form.targetBankAccountId : undefined,
        kind: form.kind,
        occurredOn: form.occurredOn,
        amountMinor,
        note: form.note || undefined,
      },
    });
    modalOpen.value = false;
    form.amountText = '';
    form.note = '';
    message.success('公积金记录已保存');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存失败');
  }
}

const kindLabels: Record<string, string> = {
  personal_deposit: '个人缴存',
  employer_deposit: '单位缴存',
  interest: '年度结息',
  withdrawal: '提取至银行卡',
};

const columns: DataTableColumns<HousingEventDto> = [
  { title: '日期', key: 'occurredOn', width: 110 },
  { title: '账户', key: 'accountName', width: 140 },
  { title: '类型', key: 'kind', width: 130, render: (r) => kindLabels[r.kind] ?? r.kind },
  { title: '金额', key: 'amountMinor', align: 'right', render: (r) => formatMinorToDisplay(r.amountMinor, r.currency) },
  { title: '备注', key: 'note' },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          住房公积金
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          缴存、结息与提取（提取作为资产间内部转账处理，不计入日常收入）
        </p>
      </div>
      <NButton
        type="primary"
        @click="() => { form.accountId = selectedAccountId; modalOpen = true; }"
      >
        记录公积金变动
      </NButton>
    </div>

    <div v-if="summary" class="grid grid-cols-2 gap-4 lg:grid-cols-4">
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">当前余额</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums">
          {{ formatMinorToDisplay(summary.currentBalanceMinor, 'CNY') }}
        </div>
      </NCard>
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">个人缴存</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums">
          {{ formatMinorToDisplay(summary.personalDepositMinor, 'CNY') }}
        </div>
      </NCard>
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">单位缴存</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums">
          {{ formatMinorToDisplay(summary.employerDepositMinor, 'CNY') }}
        </div>
      </NCard>
      <NCard size="small">
        <div class="text-xs" style="color: var(--pos-muted)">累计提取</div>
        <div class="mt-1 font-mono text-xl font-semibold tabular-nums">
          {{ formatMinorToDisplay(summary.withdrawalMinor, 'CNY') }}
        </div>
      </NCard>
    </div>

    <NCard title="公积金流水" size="medium">
      <NEmpty v-if="events.length === 0" description="暂无公积金变动记录" />
      <NDataTable v-else :columns="columns" :data="events" :bordered="false" />
    </NCard>

    <NModal v-model:show="modalOpen" preset="card" title="记录公积金变动" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="公积金账户">
          <NSelect
            v-model:value="form.accountId"
            :options="assetAccounts.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <NFormItem label="事件类型">
          <NSelect
            v-model:value="form.kind"
            :options="[
              { label: '个人缴存', value: 'personal_deposit' },
              { label: '单位缴存', value: 'employer_deposit' },
              { label: '年度结息', value: 'interest' },
              { label: '提取至银行卡 (资产转账)', value: 'withdrawal' },
            ]"
          />
        </NFormItem>
        <NFormItem v-if="form.kind === 'withdrawal'" label="转入银行账户">
          <NSelect
            v-model:value="form.targetBankAccountId"
            :options="assetAccounts.filter((a) => a.id !== form.accountId).map((a) => ({ label: a.name, value: a.id }))"
          />
        </NFormItem>
        <NFormItem label="金额"><NInput v-model:value="form.amountText" /></NFormItem>
        <NFormItem label="日期"><NInput v-model:value="form.occurredOn" /></NFormItem>
        <NFormItem label="备注"><NInput v-model:value="form.note" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="modalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecord">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
