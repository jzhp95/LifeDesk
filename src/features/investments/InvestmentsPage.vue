<script setup lang="ts">
import { computed, h, onMounted, reactive, ref } from 'vue';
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
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useAccountsStore } from '@/features/accounts/store';
import { invokeCommand, type HoldingDto, type InstrumentDto, type InvestmentPlanDto } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const accountsStore = useAccountsStore();

const instruments = ref<InstrumentDto[]>([]);
const holdings = ref<HoldingDto[]>([]);
const plans = ref<InvestmentPlanDto[]>([]);
const loading = ref(false);

const instModalOpen = ref(false);
const instForm = reactive({ code: '', name: '', kind: 'etf', currency: 'CNY' });

const tradeModalOpen = ref(false);
const tradeForm = reactive({
  accountId: '',
  instrumentId: '',
  kind: 'buy',
  tradeOn: new Date().toISOString().slice(0, 10),
  quantityDecimal: '',
  priceDecimal: '',
  amountText: '',
  feeText: '0',
});

const quoteModalOpen = ref(false);
const quoteForm = reactive({
  instrumentId: '',
  quotedOn: new Date().toISOString().slice(0, 10),
  priceDecimal: '',
});

const assetAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && a.kind === 'asset'),
);

async function loadData(): Promise<void> {
  loading.value = true;
  try {
    await accountsStore.load();
    [instruments.value, holdings.value, plans.value] = await Promise.all([
      invokeCommand<InstrumentDto[]>('list_instruments'),
      invokeCommand<HoldingDto[]>('list_holdings'),
      invokeCommand<InvestmentPlanDto[]>('list_investment_plans'),
    ]);
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  void loadData();
});

async function handleCreateInst(): Promise<void> {
  try {
    await invokeCommand('create_instrument', {
      input: {
        code: instForm.code || undefined,
        name: instForm.name,
        kind: instForm.kind,
        currency: instForm.currency,
      },
    });
    instModalOpen.value = false;
    instForm.code = '';
    instForm.name = '';
    message.success('标的已添加');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加失败');
  }
}

async function handleRecordTrade(): Promise<void> {
  const inst = instruments.value.find((i) => i.id === tradeForm.instrumentId);
  const currency = inst?.currency ?? 'CNY';
  let amountMinor: number;
  let feeMinor: number;
  try {
    amountMinor = parseDecimalToMinor(tradeForm.amountText, currency);
    feeMinor = parseDecimalToMinor(tradeForm.feeText || '0', currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额格式错误');
    return;
  }

  try {
    await invokeCommand('record_investment_trade', {
      input: {
        accountId: tradeForm.accountId,
        instrumentId: tradeForm.instrumentId,
        kind: tradeForm.kind,
        tradeOn: tradeForm.tradeOn,
        quantityDecimal: tradeForm.quantityDecimal || '0',
        priceDecimal: tradeForm.priceDecimal || '0',
        amountMinor,
        feeMinor,
      },
    });
    tradeModalOpen.value = false;
    message.success('投资交易已记录');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '记录交易失败');
  }
}

async function handleUpsertQuote(): Promise<void> {
  try {
    await invokeCommand('upsert_quote', {
      input: {
        instrumentId: quoteForm.instrumentId,
        quotedOn: quoteForm.quotedOn,
        source: 'manual',
        priceDecimal: quoteForm.priceDecimal,
      },
    });
    quoteModalOpen.value = false;
    message.success('行情已更新');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '更新行情失败');
  }
}

const holdingColumns: DataTableColumns<HoldingDto> = [
  { title: '标的', key: 'instrumentName', render: (r) => (r.code ? `${r.instrumentName} (${r.code})` : r.instrumentName) },
  { title: '账户', key: 'accountName' },
  { title: '份额', key: 'quantityDecimal', align: 'right' },
  { title: '加权成本', key: 'avgCostDecimal', align: 'right' },
  {
    title: '最新市值',
    key: 'marketValueMinor',
    align: 'right',
    render: (r) =>
      r.quoteMissing || r.marketValueMinor === null
        ? h(NTag, { size: 'small', type: 'warning', bordered: false }, { default: () => '未录入行情' })
        : formatMinorToDisplay(r.marketValueMinor, r.currency),
  },
  {
    title: '未实现收益',
    key: 'unrealizedPnlMinor',
    align: 'right',
    render: (r) =>
      r.quoteMissing || r.unrealizedPnlMinor === null
        ? '未录入'
        : formatMinorToDisplay(r.unrealizedPnlMinor, r.currency),
  },
  {
    title: '已实现 / 分红',
    key: 'realizedPnlMinor',
    align: 'right',
    render: (r) =>
      `${formatMinorToDisplay(r.realizedPnlMinor, r.currency)} / ${formatMinorToDisplay(r.dividendMinor, r.currency)}`,
  },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          投资与定投
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          加权平均成本、防超卖校验、手工行情（缺失显式标注，不以 0 替代）
        </p>
      </div>
      <NSpace>
        <NButton @click="instModalOpen = true">添加标的</NButton>
        <NButton @click="quoteModalOpen = true">录入行情</NButton>
        <NButton type="primary" @click="tradeModalOpen = true">记录交易</NButton>
      </NSpace>
    </div>

    <NCard title="当前持仓" size="medium">
      <NEmpty v-if="!loading && holdings.length === 0" description="暂无投资持仓，请先添加标的并记录买入交易" />
      <NDataTable v-else :columns="holdingColumns" :data="holdings" :bordered="false" :scroll-x="820" />
    </NCard>

    <NModal v-model:show="instModalOpen" preset="card" title="添加投资标的" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="代码（可选）"><NInput v-model:value="instForm.code" placeholder="如 510300" /></NFormItem>
        <NFormItem label="名称"><NInput v-model:value="instForm.name" placeholder="如 沪深300ETF" /></NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="类型">
            <NSelect
              v-model:value="instForm.kind"
              :options="[
                { label: 'ETF', value: 'etf' },
                { label: '基金', value: 'fund' },
                { label: '股票', value: 'stock' },
                { label: '债券', value: 'bond' },
                { label: '其他', value: 'other' },
              ]"
            />
          </NFormItem>
          <NFormItem label="币种"><NInput v-model:value="instForm.currency" maxlength="3" /></NFormItem>
        </div>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="instModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateInst">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="tradeModalOpen" preset="card" title="记录投资交易" style="width: 440px">
      <NForm label-placement="top">
        <NFormItem label="交易类型">
          <NSelect
            v-model:value="tradeForm.kind"
            :options="[
              { label: '买入', value: 'buy' },
              { label: '卖出', value: 'sell' },
              { label: '分红', value: 'dividend' },
              { label: '费用', value: 'fee' },
            ]"
          />
        </NFormItem>
        <NFormItem label="投资账户">
          <NSelect
            v-model:value="tradeForm.accountId"
            :options="assetAccounts.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <NFormItem label="投资标的">
          <NSelect
            v-model:value="tradeForm.instrumentId"
            :options="instruments.map((i) => ({ label: `${i.name} (${i.currency})`, value: i.id }))"
          />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="份额"><NInput v-model:value="tradeForm.quantityDecimal" placeholder="100" /></NFormItem>
          <NFormItem label="成交单价"><NInput v-model:value="tradeForm.priceDecimal" placeholder="4.00" /></NFormItem>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="总金额"><NInput v-model:value="tradeForm.amountText" placeholder="400.00" /></NFormItem>
          <NFormItem label="手续费"><NInput v-model:value="tradeForm.feeText" placeholder="0" /></NFormItem>
        </div>
        <NFormItem label="交易日期"><NInput v-model:value="tradeForm.tradeOn" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="tradeModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecordTrade">提交</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="quoteModalOpen" preset="card" title="录入最新行情" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="投资标的">
          <NSelect
            v-model:value="quoteForm.instrumentId"
            :options="instruments.map((i) => ({ label: `${i.name} (${i.currency})`, value: i.id }))"
          />
        </NFormItem>
        <NFormItem label="行情日期"><NInput v-model:value="quoteForm.quotedOn" /></NFormItem>
        <NFormItem label="单位净值 / 价格"><NInput v-model:value="quoteForm.priceDecimal" placeholder="4.20" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="quoteModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleUpsertQuote">保存行情</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
