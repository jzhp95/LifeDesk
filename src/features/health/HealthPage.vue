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
  NModal,
  NSelect,
  NSpace,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import {
  invokeCommand,
  type ExportResultDto,
  type HealthMetricDto,
  type HealthRecordDto,
} from '@/shared/types/ipc';

const message = useMessage();
const metrics = ref<HealthMetricDto[]>([]);
const records = ref<HealthRecordDto[]>([]);
const metricModalOpen = ref(false);
const recordModalOpen = ref(false);

const metricForm = reactive({ name: '', unit: '' });
const recForm = reactive({
  metricId: '',
  recordedAt: new Date().toISOString().slice(0, 10),
  valueDecimal: '',
  note: '',
});

async function loadData(): Promise<void> {
  [metrics.value, records.value] = await Promise.all([
    invokeCommand<HealthMetricDto[]>('list_health_metrics'),
    invokeCommand<HealthRecordDto[]>('list_health_records', {}),
  ]);
}

onMounted(() => {
  void loadData();
});

async function handleCreateMetric(): Promise<void> {
  try {
    await invokeCommand('create_health_metric', { input: metricForm });
    metricModalOpen.value = false;
    metricForm.name = '';
    metricForm.unit = '';
    message.success('健康指标已添加');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加失败');
  }
}

async function handleRecord(): Promise<void> {
  try {
    await invokeCommand('record_health', {
      input: {
        metricId: recForm.metricId,
        recordedAt: recForm.recordedAt,
        valueDecimal: recForm.valueDecimal,
        note: recForm.note || undefined,
      },
    });
    recordModalOpen.value = false;
    recForm.valueDecimal = '';
    recForm.note = '';
    message.success('健康数据已记录');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '记录失败');
  }
}

async function handleExport(type: 'csv' | 'json'): Promise<void> {
  try {
    const res = await invokeCommand<ExportResultDto>(
      type === 'csv' ? 'export_health_csv' : 'export_health_json',
    );
    message.success(`已离线导出 ${res.recordCount} 条记录至：${res.filePath}`);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '导出失败');
  }
}

const columns: DataTableColumns<HealthRecordDto> = [
  { title: '日期', key: 'recordedAt', width: 120 },
  { title: '指标', key: 'metricName', width: 140 },
  { title: '数值', key: 'valueDecimal', align: 'right', render: (r) => `${r.valueDecimal} ${r.unit}` },
  { title: '备注', key: 'note' },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          健康指标
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          体重、运动与自定义指标时序跟踪及离线导出（非医疗诊断）
        </p>
      </div>
      <NSpace>
        <NButton @click="handleExport('csv')">导出 CSV</NButton>
        <NButton @click="handleExport('json')">导出 JSON</NButton>
        <NButton @click="metricModalOpen = true">新建指标</NButton>
        <NButton type="primary" @click="recordModalOpen = true">录入记录</NButton>
      </NSpace>
    </div>

    <NAlert type="info" :bordered="false">
      健康数据仅作个人趋势记录与离线备份导出，不构成任何医疗诊断或临床建议。
    </NAlert>

    <div v-if="metrics.length > 0" class="grid grid-cols-2 gap-4 lg:grid-cols-4">
      <NCard v-for="m in metrics" :key="m.id" size="small">
        <div class="text-xs" style="color: var(--pos-muted)">{{ m.name }}</div>
        <div class="mt-1 font-mono text-xl font-semibold">
          {{ m.latestValueDecimal ? `${m.latestValueDecimal} ${m.unit}` : '未录入' }}
        </div>
      </NCard>
    </div>

    <NCard title="历史记录" size="medium">
      <NEmpty v-if="records.length === 0" description="暂无健康记录" />
      <NDataTable v-else :columns="columns" :data="records" :bordered="false" />
    </NCard>

    <NModal v-model:show="metricModalOpen" preset="card" title="新建健康指标" style="width: 380px">
      <NForm label-placement="top">
        <NFormItem label="指标名称"><NInput v-model:value="metricForm.name" placeholder="如 体重 / 跑步" /></NFormItem>
        <NFormItem label="单位"><NInput v-model:value="metricForm.unit" placeholder="如 kg / km" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="metricModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateMetric">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="recordModalOpen" preset="card" title="录入健康数据" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="选择指标">
          <NSelect
            v-model:value="recForm.metricId"
            :options="metrics.map((m) => ({ label: `${m.name} (${m.unit})`, value: m.id }))"
          />
        </NFormItem>
        <NFormItem label="日期"><NInput v-model:value="recForm.recordedAt" /></NFormItem>
        <NFormItem label="数值"><NInput v-model:value="recForm.valueDecimal" /></NFormItem>
        <NFormItem label="备注"><NInput v-model:value="recForm.note" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="recordModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecord">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
