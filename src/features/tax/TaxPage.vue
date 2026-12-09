<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue';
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
import { invokeCommand, type TaxRecordDto, type TaxSimulationResult } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const taxYear = ref(new Date().getFullYear());
const records = ref<TaxRecordDto[]>([]);
const simulation = ref<TaxSimulationResult | null>(null);
const modalOpen = ref(false);

const form = reactive({
  taxYear: new Date().getFullYear(),
  taxMonth: 12 as number | null,
  kind: 'salary',
  amountText: '',
  note: '',
});

async function loadData(): Promise<void> {
  records.value = await invokeCommand<TaxRecordDto[]>('list_tax_records', { taxYear: taxYear.value });
  try {
    simulation.value = await invokeCommand<TaxSimulationResult>('simulate_annual_tax', {
      taxYear: taxYear.value,
      region: 'CN',
    });
  } catch {
    simulation.value = null;
  }
}

onMounted(() => {
  void loadData();
});

async function handleCreate(): Promise<void> {
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(form.amountText, 'CNY');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额无效');
    return;
  }
  try {
    await invokeCommand('create_tax_record', {
      input: {
        taxYear: form.taxYear,
        taxMonth: form.taxMonth,
        kind: form.kind,
        amountMinor,
        note: form.note || undefined,
      },
    });
    modalOpen.value = false;
    form.amountText = '';
    form.note = '';
    message.success('个税记录已保存');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存失败');
  }
}

const kindLabels: Record<string, string> = {
  salary: '工资薪金',
  bonus: '年终奖金',
  deduction: '专项附加扣除',
  paid_tax: '已预缴税额',
};

const columns: DataTableColumns<TaxRecordDto> = [
  { title: '年度', key: 'taxYear', width: 80 },
  { title: '月份', key: 'taxMonth', width: 80, render: (r) => (r.taxMonth ? `${r.taxMonth}月` : '全年') },
  { title: '类型', key: 'kind', width: 130, render: (r) => kindLabels[r.kind] ?? r.kind },
  { title: '金额', key: 'amountMinor', align: 'right', render: (r) => formatMinorToDisplay(r.amountMinor, 'CNY') },
  { title: '备注', key: 'note' },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          个税记录与模拟
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          工资、奖金、专项扣除与版本化政策汇算模拟（非正式报税）
        </p>
      </div>
      <NSpace>
        <NInputNumber v-model:value="taxYear" :min="2020" :max="2035" style="width: 110px" @update:value="() => loadData()" />
        <NButton type="primary" @click="modalOpen = true">录入个税记录</NButton>
      </NSpace>
    </div>

    <NCard v-if="simulation" title="年度汇算模拟" size="medium">
      <template #header-extra>
        <NTag size="small" type="info" :bordered="false">政策版本 {{ simulation.policyVersion }}</NTag>
      </template>
      <NAlert type="warning" :bordered="false" class="mb-4">
        {{ simulation.disclaimer }}（引用地区：{{ simulation.region }}，版本：{{ simulation.policyVersion }}）
      </NAlert>
      <div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
        <div>
          <div class="text-xs" style="color: var(--pos-muted)">年度总收入</div>
          <div class="font-mono text-lg font-semibold">{{ formatMinorToDisplay(simulation.grossIncomeMinor, 'CNY') }}</div>
        </div>
        <div>
          <div class="text-xs" style="color: var(--pos-muted)">总扣除（含起征点）</div>
          <div class="font-mono text-lg font-semibold">{{ formatMinorToDisplay(simulation.totalDeductionMinor, 'CNY') }}</div>
        </div>
        <div>
          <div class="text-xs" style="color: var(--pos-muted)">估算应纳税额</div>
          <div class="font-mono text-lg font-semibold">{{ formatMinorToDisplay(simulation.estimatedTaxMinor, 'CNY') }}</div>
        </div>
        <div>
          <div class="text-xs" style="color: var(--pos-muted)">预计补/退税</div>
          <div class="font-mono text-lg font-semibold">{{ formatMinorToDisplay(simulation.balanceDueOrRefundMinor, 'CNY') }}</div>
        </div>
      </div>
    </NCard>

    <NCard title="个税明细" size="medium">
      <NEmpty v-if="records.length === 0" description="暂无该年度个税记录" />
      <NDataTable v-else :columns="columns" :data="records" :bordered="false" />
    </NCard>

    <NModal v-model:show="modalOpen" preset="card" title="录入个税记录" style="width: 420px">
      <NForm label-placement="top">
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="年度"><NInputNumber v-model:value="form.taxYear" :min="2020" /></NFormItem>
          <NFormItem label="月份 (1-12)"><NInputNumber v-model:value="form.taxMonth" :min="1" :max="12" /></NFormItem>
        </div>
        <NFormItem label="类型">
          <NSelect
            v-model:value="form.kind"
            :options="[
              { label: '工资薪金', value: 'salary' },
              { label: '年终奖金', value: 'bonus' },
              { label: '专项附加扣除', value: 'deduction' },
              { label: '已预缴税额', value: 'paid_tax' },
            ]"
          />
        </NFormItem>
        <NFormItem label="金额"><NInput v-model:value="form.amountText" /></NFormItem>
        <NFormItem label="备注"><NInput v-model:value="form.note" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="modalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreate">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
