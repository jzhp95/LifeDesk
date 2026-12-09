<script setup lang="ts">
import { computed, h, onMounted, reactive, ref } from 'vue';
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
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useAccountsStore } from '@/features/accounts/store';
import type {
  CardStatementDto,
  CreditCardDto,
  ParsedStatementPreview,
  ParsedStatementTx,
} from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';
import {
  commitParsedStatement,
  createCreditCard,
  listCardStatements,
  listCreditCards,
  previewCcbPdfStatement,
  recordCardRepayment,
} from './api';

const message = useMessage();
const accountsStore = useAccountsStore();

const cards = ref<CreditCardDto[]>([]);
const selectedCardId = ref<string>('');
const statements = ref<CardStatementDto[]>([]);
const loading = ref(false);

const createModalOpen = ref(false);
const cardForm = reactive({
  accountId: '',
  issuer: '中国建设银行',
  last4: '',
  limitText: '50000',
  billingDay: 27,
  dueDay: 16,
  waiverRule: '',
});

const pdfPreview = ref<ParsedStatementPreview | null>(null);
const parsingPdf = ref(false);

const repayModalOpen = ref(false);
const repayStmt = ref<CardStatementDto | null>(null);
const repayForm = reactive({
  fromAccountId: '',
  amountText: '',
  occurredOn: new Date().toISOString().slice(0, 10),
});

const liabilityAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && a.kind === 'liability'),
);
const assetAccounts = computed(() =>
  accountsStore.items.filter((a) => !a.archivedAt && a.kind === 'asset'),
);

async function loadData(): Promise<void> {
  loading.value = true;
  try {
    await accountsStore.load();
    cards.value = await listCreditCards();
    if (!selectedCardId.value && cards.value[0]) {
      selectedCardId.value = cards.value[0].id;
    }
    if (selectedCardId.value) {
      statements.value = await listCardStatements(selectedCardId.value);
    }
  } finally {
    loading.value = false;
  }
}

onMounted(() => {
  void loadData();
});

async function handleCreateCard(): Promise<void> {
  let targetAccountId = cardForm.accountId;
  let currency = 'CNY';

  if (!targetAccountId) {
    try {
      const autoName = `${cardForm.issuer}${cardForm.last4 ? `(*${cardForm.last4})` : ''}信用卡`;
      const createdAcc = await accountsStore.create({
        name: autoName,
        kind: 'liability',
        subtype: 'credit_card',
        currency: 'CNY',
        openingBalanceMinor: 0,
      });
      targetAccountId = createdAcc.id;
      currency = createdAcc.currency;
    } catch (err) {
      message.error(err instanceof Error ? err.message : '自动创建关联负债账户失败');
      return;
    }
  } else {
    const acc = liabilityAccounts.value.find((a) => a.id === targetAccountId);
    if (acc) currency = acc.currency;
  }

  let limitMinor: number;
  try {
    limitMinor = parseDecimalToMinor(cardForm.limitText, currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '额度格式错误');
    return;
  }

  try {
    const created = await createCreditCard({
      accountId: targetAccountId,
      issuer: cardForm.issuer,
      last4: cardForm.last4 || undefined,
      limitMinor,
      billingDay: cardForm.billingDay,
      dueDay: cardForm.dueDay,
      waiverRule: cardForm.waiverRule || undefined,
    });
    selectedCardId.value = created.id;
    createModalOpen.value = false;
    message.success('信用卡已添加');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加失败');
  }
}

async function handlePdfUpload(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file || !selectedCardId.value) return;

  parsingPdf.value = true;
  try {
    const buf = await file.arrayBuffer();
    pdfPreview.value = await previewCcbPdfStatement(
      selectedCardId.value,
      Array.from(new Uint8Array(buf)),
    );
    message.success(`解析完成：共识别 ${pdfPreview.value.transactions.length} 条明细`);
  } catch (err) {
    message.error(err instanceof Error ? err.message : 'PDF 解析失败');
  } finally {
    parsingPdf.value = false;
  }
}

async function handleCommitPdf(): Promise<void> {
  if (!pdfPreview.value || !selectedCardId.value) return;
  const h = pdfPreview.value.header;
  const stmtInput =
    h.periodStart && h.periodEnd && h.dueOn && h.newBalanceMinor !== null
      ? {
          cardId: selectedCardId.value,
          periodStart: h.periodStart,
          periodEnd: h.periodEnd,
          dueOn: h.dueOn,
          totalMinor: h.newBalanceMinor,
          minPaymentMinor: h.minPaymentMinor ?? undefined,
        }
      : null;

  try {
    const res = await commitParsedStatement(
      selectedCardId.value,
      stmtInput,
      pdfPreview.value.transactions,
    );
    message.success(`入账完成：新增 ${res.insertedCount} 笔消费，跳过 ${res.skippedCount} 条`);
    pdfPreview.value = null;
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '账单入账失败');
  }
}

function openRepayModal(stmt: CardStatementDto): void {
  repayStmt.value = stmt;
  repayForm.fromAccountId = assetAccounts.value[0]?.id ?? '';
  repayForm.amountText = String(Math.max(0, (stmt.totalMinor - stmt.paidMinor) / 100));
  repayModalOpen.value = true;
}

async function handleRepaySubmit(): Promise<void> {
  if (!repayStmt.value) return;
  const card = cards.value.find((c) => c.id === repayStmt.value?.cardId);
  const currency = card?.currency ?? 'CNY';
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(repayForm.amountText, currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额无效');
    return;
  }

  try {
    await recordCardRepayment({
      statementId: repayStmt.value.id,
      fromAccountId: repayForm.fromAccountId,
      amountMinor,
      occurredOn: repayForm.occurredOn,
    });
    repayModalOpen.value = false;
    message.success('还款已关联（内部转账不重复计入日常支出）');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '还款失败');
  }
}

const parsedColumns: DataTableColumns<ParsedStatementTx> = [
  { title: '交易日', key: 'tradeDate', width: 105 },
  { title: '尾号', key: 'cardLast4', width: 70 },
  {
    title: '分类',
    key: 'classifiedKind',
    width: 110,
    render: (row) => {
      const map: Record<string, { label: string; type: 'error' | 'warning' | 'info' | 'default' }> = {
        expense: { label: '消费', type: 'error' },
        refund: { label: '退款(跳过)', type: 'warning' },
        repayment: { label: '还款(跳过)', type: 'info' },
        ignored_summary: { label: '分期汇总(过滤)', type: 'default' },
      };
      const cfg = map[row.classifiedKind] ?? { label: row.classifiedKind, type: 'default' as const };
      return h(NTag, { size: 'small', type: cfg.type, bordered: false }, { default: () => cfg.label });
    },
  },
  { title: '交易描述', key: 'description' },
  {
    title: '结算金额',
    key: 'amountMinor',
    align: 'right',
    width: 120,
    render: (row) => formatMinorToDisplay(row.amountMinor, row.currency),
  },
];

const stmtColumns = computed<DataTableColumns<CardStatementDto>>(() => [
  { title: '账单周期', key: 'periodEnd', render: (r) => `${r.periodStart} ~ ${r.periodEnd}` },
  { title: '到期还款日', key: 'dueOn', width: 110 },
  {
    title: '应还总额',
    key: 'totalMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.totalMinor, 'CNY'),
  },
  {
    title: '已还金额',
    key: 'paidMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.paidMinor, 'CNY'),
  },
  {
    title: '状态',
    key: 'status',
    width: 90,
    render: (r) =>
      h(
        NTag,
        { size: 'small', type: r.status === 'paid' ? 'success' : 'warning', bordered: false },
        { default: () => (r.status === 'paid' ? '已还清' : r.status === 'partial' ? '部分还款' : '待还') },
      ),
  },
  {
    title: '操作',
    key: 'actions',
    width: 110,
    render: (r) =>
      r.status !== 'paid'
        ? h(NButton, { size: 'small', secondary: true, onClick: () => openRepayModal(r) }, { default: () => '关联还款' })
        : null,
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          信用卡管理
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          额度与账单日管理、还款核对，以及建行等银行 PDF 对账单离线解析入账
        </p>
      </div>
      <NButton type="primary" @click="createModalOpen = true">添加信用卡</NButton>
    </div>

    <NEmpty
      v-if="!loading && cards.length === 0"
      description="暂无信用卡档案，请先确保已在“账户”中建立负债类信用卡账户，再点击右上角“添加信用卡”"
    />

    <template v-else>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
        <NCard
          v-for="card in cards"
          :key="card.id"
          size="small"
          class="cursor-pointer"
          :style="card.id === selectedCardId ? 'border-color: var(--pos-primary)' : ''"
          @click="() => { selectedCardId = card.id; loadData(); }"
        >
          <div class="flex items-center justify-between">
            <span class="font-semibold">{{ card.issuer }} {{ card.last4 ? `(*${card.last4})` : '' }}</span>
            <NTag size="small" :bordered="false">账单日 {{ card.billingDay }} / 还款日 {{ card.dueDay }}</NTag>
          </div>
          <div class="mt-2 font-mono text-lg font-semibold tabular-nums">
            当前待还 {{ formatMinorToDisplay(card.debtMinor, card.currency) }}
          </div>
          <div class="mt-1 text-xs" style="color: var(--pos-muted)">
            可用额度 {{ formatMinorToDisplay(card.availableLimitMinor, card.currency) }} / 总额度 {{ formatMinorToDisplay(card.effectiveLimitMinor, card.currency) }}
          </div>
        </NCard>
      </div>

      <NCard title="银行 PDF 对账单离线解析（支持建行龙卡格式）" size="medium">
        <div class="space-y-3">
          <NAlert type="info" :bordered="false">
            纯本地解析电子 PDF 文本，不上传任何账单数据；自动识别账单周期、到期日、应还总额，并过滤“分期金额(不计入账单)”汇总行防止重复统计。
          </NAlert>
          <div class="flex flex-wrap items-center gap-3">
            <input type="file" accept=".pdf" @change="handlePdfUpload" />
            <NButton
              v-if="pdfPreview"
              type="primary"
              :loading="parsingPdf"
              @click="handleCommitPdf"
            >
              确认生成账单并导入消费 ({{ pdfPreview.expenseCount }} 笔)
            </NButton>
          </div>

          <div v-if="pdfPreview" class="space-y-2">
            <div class="text-xs" style="color: var(--pos-muted)">
              账单周期：{{ pdfPreview.header.periodStart ?? '-' }} ~ {{ pdfPreview.header.periodEnd ?? '-' }} |
              到期还款日：{{ pdfPreview.header.dueOn ?? '-' }} |
              本期应还：{{ pdfPreview.header.newBalanceMinor !== null ? formatMinorToDisplay(pdfPreview.header.newBalanceMinor, 'CNY') : '-' }}
            </div>
            <NDataTable
              :columns="parsedColumns"
              :data="pdfPreview.transactions"
              size="small"
              :max-height="260"
            />
          </div>
        </div>
      </NCard>

      <NCard title="账单周期与还款记录" size="medium">
        <NDataTable :columns="stmtColumns" :data="statements" :bordered="false" />
      </NCard>
    </template>

    <NModal v-model:show="createModalOpen" preset="card" title="添加信用卡档案" style="width: 440px">
      <NForm label-placement="top">
        <NFormItem label="关联负债账户（留空则自动新建）">
          <NSelect
            v-model:value="cardForm.accountId"
            clearable
            placeholder="留空自动创建同名负债账户，或选择已有账户"
            :options="liabilityAccounts.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="发卡行">
            <NInput v-model:value="cardForm.issuer" />
          </NFormItem>
          <NFormItem label="卡号后四位">
            <NInput v-model:value="cardForm.last4" maxlength="4" placeholder="例如 4961" />
          </NFormItem>
        </div>
        <NFormItem label="固定额度">
          <NInput v-model:value="cardForm.limitText" />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="账单日 (1-31)">
            <NInputNumber v-model:value="cardForm.billingDay" :min="1" :max="31" />
          </NFormItem>
          <NFormItem label="还款日 (1-31)">
            <NInputNumber v-model:value="cardForm.dueDay" :min="1" :max="31" />
          </NFormItem>
        </div>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="createModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateCard">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="repayModalOpen" preset="card" title="关联信用卡还款转账" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="转出储蓄账户">
          <NSelect
            v-model:value="repayForm.fromAccountId"
            :options="assetAccounts.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <NFormItem label="还款金额">
          <NInput v-model:value="repayForm.amountText" />
        </NFormItem>
        <NFormItem label="还款日期">
          <NInput v-model:value="repayForm.occurredOn" />
        </NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="repayModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRepaySubmit">确认还款</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
