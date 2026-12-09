<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import {
  NAlert,
  NButton,
  NCard,
  NDataTable,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
  NSpace,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useAccountsStore } from '@/features/accounts/store';
import {
  invokeCommand,
  type LoanDto,
  type LoanScheduleRow,
  type LoanSimulationResult,
} from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const accountsStore = useAccountsStore();

const loans = ref<LoanDto[]>([]);
const createModalOpen = ref(false);
const payModalOpen = ref(false);

const loanForm = reactive({
  name: '住房按揭贷款',
  accountId: '',
  principalText: '1000000',
  annualRateDecimal: '0.036',
  months: 360,
  method: 'equal_payment',
  startOn: new Date().toISOString().slice(0, 10),
});

const simForm = reactive({
  principalText: '1000000',
  annualRateDecimal: '0.036',
  months: 360,
  method: 'equal_payment',
  prepayAfterMonth: 12,
  prepayAmountText: '0',
});
const simResult = ref<LoanSimulationResult | null>(null);

const payForm = reactive({
  loanId: '',
  paidOn: new Date().toISOString().slice(0, 10),
  principalText: '',
  interestText: '',
});

const liabilityAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && a.kind === 'liability'),
);

async function loadData(): Promise<void> {
  await accountsStore.load();
  loans.value = await invokeCommand<LoanDto[]>('list_loans');
}

onMounted(() => {
  void loadData();
});

async function handleCreateLoan(): Promise<void> {
  let targetAccountId = loanForm.accountId;
  let currency = 'CNY';

  if (!targetAccountId) {
    try {
      const createdAcc = await accountsStore.create({
        name: loanForm.name || '按揭贷款账户',
        kind: 'liability',
        subtype: 'loan',
        currency: 'CNY',
        openingBalanceMinor: 0,
      });
      targetAccountId = createdAcc.id;
      currency = createdAcc.currency;
    } catch (err) {
      message.error(err instanceof Error ? err.message : '自动创建贷款负债账户失败');
      return;
    }
  } else {
    const acc = liabilityAccounts.value.find((a) => a.id === targetAccountId);
    if (acc) currency = acc.currency;
  }

  let principalMinor: number;
  try {
    principalMinor = parseDecimalToMinor(loanForm.principalText, currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '本金格式错误');
    return;
  }

  try {
    await invokeCommand('create_loan', {
      input: {
        name: loanForm.name,
        accountId: targetAccountId,
        principalMinor,
        annualRateDecimal: loanForm.annualRateDecimal,
        months: loanForm.months,
        method: loanForm.method,
        startOn: loanForm.startOn,
      },
    });
    createModalOpen.value = false;
    message.success('房贷档案已创建');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '创建失败');
  }
}

async function handleSimulate(): Promise<void> {
  let principalMinor: number;
  let prepayMinor: number;
  try {
    principalMinor = parseDecimalToMinor(simForm.principalText, 'CNY');
    prepayMinor = parseDecimalToMinor(simForm.prepayAmountText || '0', 'CNY');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额格式错误');
    return;
  }

  try {
    simResult.value = await invokeCommand<LoanSimulationResult>('simulate_loan', {
      input: {
        principalMinor,
        annualRateDecimal: simForm.annualRateDecimal,
        months: simForm.months,
        method: simForm.method,
        prepayAfterMonth: prepayMinor > 0 ? simForm.prepayAfterMonth : undefined,
        prepayAmountMinor: prepayMinor > 0 ? prepayMinor : undefined,
      },
    });
  } catch (err) {
    message.error(err instanceof Error ? err.message : '模拟失败');
  }
}

async function handleRecordPayment(): Promise<void> {
  let principalMinor: number;
  let interestMinor: number;
  try {
    principalMinor = parseDecimalToMinor(payForm.principalText, 'CNY');
    interestMinor = parseDecimalToMinor(payForm.interestText, 'CNY');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额格式错误');
    return;
  }

  try {
    await invokeCommand('record_loan_payment', {
      input: {
        loanId: payForm.loanId,
        paidOn: payForm.paidOn,
        principalMinor,
        interestMinor,
        feeMinor: 0,
      },
    });
    payModalOpen.value = false;
    message.success('实际还款已记录');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '记录失败');
  }
}

const simColumns: DataTableColumns<LoanScheduleRow> = [
  { title: '期数', key: 'monthIndex', width: 70 },
  { title: '偿还本金', key: 'principalMinor', align: 'right', render: (r) => formatMinorToDisplay(r.principalMinor, 'CNY') },
  { title: '偿还利息', key: 'interestMinor', align: 'right', render: (r) => formatMinorToDisplay(r.interestMinor, 'CNY') },
  { title: '当期合计', key: 'totalPaymentMinor', align: 'right', render: (r) => formatMinorToDisplay(r.totalPaymentMinor, 'CNY') },
  { title: '剩余本金', key: 'remainingPrincipalMinor', align: 'right', render: (r) => formatMinorToDisplay(r.remainingPrincipalMinor, 'CNY') },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          房贷管理与模拟
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          等额本金/本息、提前还款模拟（模拟不改动实际还款记录）
        </p>
      </div>
      <NSpace>
        <NButton @click="payModalOpen = true">记录实还</NButton>
        <NButton type="primary" @click="createModalOpen = true">添加贷款</NButton>
      </NSpace>
    </div>

    <NCard title="我的贷款" size="medium">
      <NEmpty v-if="loans.length === 0" description="暂无贷款档案" />
      <div v-else class="grid grid-cols-1 gap-3 md:grid-cols-2">
        <div
          v-for="l in loans"
          :key="l.id"
          class="rounded-lg p-3"
          style="border: 1px solid var(--pos-line)"
        >
          <div class="font-semibold">{{ l.name }}</div>
          <div class="mt-1 font-mono text-lg font-semibold tabular-nums">
            剩余本金 {{ formatMinorToDisplay(l.remainingPrincipalMinor, l.currency) }}
          </div>
          <div class="mt-1 text-xs" style="color: var(--pos-muted)">
            年利率 {{ l.annualRateDecimal }} · {{ l.months }} 期 · 已还本金 {{ formatMinorToDisplay(l.paidPrincipalMinor, l.currency) }}
          </div>
        </div>
      </div>
    </NCard>

    <NCard title="还款与提前还款模拟器（只读测算）" size="medium">
      <NAlert type="info" :bordered="false" class="mb-4">
        模拟测算按月利率计算并保留末期尾差结清；银行合同按日计息差异以实际扣款账单为准。
      </NAlert>

      <div class="mb-4 grid grid-cols-2 gap-3 lg:grid-cols-6">
        <div>
          <div class="mb-1 text-xs">本金</div>
          <NInput v-model:value="simForm.principalText" />
        </div>
        <div>
          <div class="mb-1 text-xs">年利率 (小数如 0.036)</div>
          <NInput v-model:value="simForm.annualRateDecimal" />
        </div>
        <div>
          <div class="mb-1 text-xs">总期数 (月)</div>
          <NInputNumber v-model:value="simForm.months" :min="1" />
        </div>
        <div>
          <div class="mb-1 text-xs">方式</div>
          <NSelect
            v-model:value="simForm.method"
            :options="[
              { label: '等额本息', value: 'equal_payment' },
              { label: '等额本金', value: 'equal_principal' },
            ]"
          />
        </div>
        <div>
          <div class="mb-1 text-xs">第几期后提前还款</div>
          <NInputNumber v-model:value="simForm.prepayAfterMonth" :min="1" />
        </div>
        <div>
          <div class="mb-1 text-xs">提前还款额 (0=不提前)</div>
          <NInput v-model:value="simForm.prepayAmountText" />
        </div>
      </div>
      <NButton type="primary" @click="handleSimulate">运行模拟</NButton>

      <div v-if="simResult" class="mt-4 space-y-3">
        <div class="text-sm font-medium">
          基准总利息：{{ formatMinorToDisplay(simResult.baselineInterestMinor, 'CNY') }} |
          模拟总利息：{{ formatMinorToDisplay(simResult.totalInterestMinor, 'CNY') }} |
          预计节省利息：<strong style="color: var(--pos-positive)">{{ formatMinorToDisplay(simResult.savedInterestMinor, 'CNY') }}</strong>
        </div>
        <NDataTable :columns="simColumns" :data="simResult.schedule" :max-height="300" size="small" />
      </div>
    </NCard>

    <NModal v-model:show="createModalOpen" preset="card" title="添加贷款档案" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="贷款名称"><NInput v-model:value="loanForm.name" /></NFormItem>
        <NFormItem label="关联负债账户（留空则自动新建）">
          <NSelect
            v-model:value="loanForm.accountId"
            clearable
            placeholder="留空自动创建同名负债账户，或选择已有账户"
            :options="liabilityAccounts.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="初始本金"><NInput v-model:value="loanForm.principalText" /></NFormItem>
          <NFormItem label="年利率 (如 0.036)"><NInput v-model:value="loanForm.annualRateDecimal" /></NFormItem>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="总期数(月)"><NInputNumber v-model:value="loanForm.months" :min="1" /></NFormItem>
          <NFormItem label="方式">
            <NSelect
              v-model:value="loanForm.method"
              :options="[
                { label: '等额本息', value: 'equal_payment' },
                { label: '等额本金', value: 'equal_principal' },
              ]"
            />
          </NFormItem>
        </div>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="createModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateLoan">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="payModalOpen" preset="card" title="记录实际还款" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="选择贷款">
          <NSelect
            v-model:value="payForm.loanId"
            :options="loans.map((l) => ({ label: l.name, value: l.id }))"
          />
        </NFormItem>
        <NFormItem label="还款日期"><NInput v-model:value="payForm.paidOn" /></NFormItem>
        <NFormItem label="实还本金"><NInput v-model:value="payForm.principalText" /></NFormItem>
        <NFormItem label="实还利息"><NInput v-model:value="payForm.interestText" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="payModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecordPayment">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
