<script setup lang="ts">
import { onMounted, reactive, ref } from 'vue';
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
import { invokeCommand, type VehicleDto, type VehicleEventDto } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const vehicles = ref<VehicleDto[]>([]);
const selectedVehicleId = ref('');
const events = ref<VehicleEventDto[]>([]);
const carModalOpen = ref(false);
const eventModalOpen = ref(false);

const carForm = reactive({ name: '' });
const evForm = reactive({
  kind: 'fuel',
  occurredOn: new Date().toISOString().slice(0, 10),
  odometerKmDecimal: '',
  litersDecimal: '',
  costText: '',
  nextDueOn: '',
  note: '',
});

async function loadData(): Promise<void> {
  vehicles.value = await invokeCommand<VehicleDto[]>('list_vehicles');
  if (!selectedVehicleId.value && vehicles.value[0]) {
    selectedVehicleId.value = vehicles.value[0].id;
  }
  if (selectedVehicleId.value) {
    events.value = await invokeCommand<VehicleEventDto[]>('list_vehicle_events', {
      vehicleId: selectedVehicleId.value,
    });
  }
}

onMounted(() => {
  void loadData();
});

async function handleCreateCar(): Promise<void> {
  try {
    const v = await invokeCommand<VehicleDto>('create_vehicle', { input: { name: carForm.name } });
    selectedVehicleId.value = v.id;
    carModalOpen.value = false;
    carForm.name = '';
    message.success('车辆已添加');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加失败');
  }
}

async function handleRecordEvent(): Promise<void> {
  if (!selectedVehicleId.value) return;
  let costMinor: number | undefined;
  if (evForm.costText.trim()) {
    try {
      costMinor = parseDecimalToMinor(evForm.costText, 'CNY');
    } catch (err) {
      message.error(err instanceof Error ? err.message : '费用无效');
      return;
    }
  }
  try {
    await invokeCommand('record_vehicle_event', {
      input: {
        vehicleId: selectedVehicleId.value,
        kind: evForm.kind,
        occurredOn: evForm.occurredOn,
        odometerKmDecimal: evForm.odometerKmDecimal || undefined,
        litersDecimal: evForm.litersDecimal || undefined,
        costMinor,
        nextDueOn: evForm.nextDueOn || undefined,
        note: evForm.note || undefined,
      },
    });
    eventModalOpen.value = false;
    evForm.costText = '';
    evForm.litersDecimal = '';
    evForm.odometerKmDecimal = '';
    message.success('车辆记录已保存');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存失败');
  }
}

const columns: DataTableColumns<VehicleEventDto> = [
  { title: '日期', key: 'occurredOn', width: 110 },
  { title: '类型', key: 'kind', width: 110 },
  { title: '里程 (km)', key: 'odometerKmDecimal', width: 110 },
  { title: '加油 (L)', key: 'litersDecimal', width: 100 },
  {
    title: '费用',
    key: 'costMinor',
    align: 'right',
    render: (r) => (r.costMinor !== null ? formatMinorToDisplay(r.costMinor, 'CNY') : '-'),
  },
  { title: '下次到期', key: 'nextDueOn', width: 110 },
  { title: '备注', key: 'note' },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          车辆管理
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          加油油耗（按有效递增里程）、维保、保险与年检提醒
        </p>
      </div>
      <NSpace>
        <NButton @click="carModalOpen = true">添加车辆</NButton>
        <NButton v-if="selectedVehicleId" type="primary" @click="eventModalOpen = true">记录用车事件</NButton>
      </NSpace>
    </div>

    <NEmpty v-if="vehicles.length === 0" description="暂无车辆档案" />
    <template v-else>
      <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
        <NCard
          v-for="v in vehicles"
          :key="v.id"
          size="small"
          class="cursor-pointer"
          :style="v.id === selectedVehicleId ? 'border-color: var(--pos-primary)' : ''"
          @click="() => { selectedVehicleId = v.id; loadData(); }"
        >
          <div class="flex items-center justify-between">
            <span class="font-semibold">{{ v.name }}</span>
            <NTag size="small" :bordered="false">
              {{ v.avgFuelLPer100km ? `${v.avgFuelLPer100km} L/100km` : '油耗样本不足' }}
            </NTag>
          </div>
          <div class="mt-2 font-mono text-lg font-semibold">
            累计费用 {{ formatMinorToDisplay(v.totalCostMinor, 'CNY') }}
          </div>
        </NCard>
      </div>

      <NCard title="用车记录" size="medium">
        <NDataTable :columns="columns" :data="events" :bordered="false" />
      </NCard>
    </template>

    <NModal v-model:show="carModalOpen" preset="card" title="添加车辆" style="width: 380px">
      <NForm label-placement="top">
        <NFormItem label="车辆名称"><NInput v-model:value="carForm.name" placeholder="如 家用SUV" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="carModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateCar">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="eventModalOpen" preset="card" title="记录用车事件" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="事件类型">
          <NSelect
            v-model:value="evForm.kind"
            :options="[
              { label: '加油', value: 'fuel' },
              { label: '维保', value: 'maintenance' },
              { label: '保险', value: 'insurance' },
              { label: '年检', value: 'inspection' },
              { label: '其他', value: 'other' },
            ]"
          />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="日期"><NInput v-model:value="evForm.occurredOn" /></NFormItem>
          <NFormItem label="费用 (CNY)"><NInput v-model:value="evForm.costText" /></NFormItem>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="当前里程 (km)"><NInput v-model:value="evForm.odometerKmDecimal" /></NFormItem>
          <NFormItem v-if="evForm.kind === 'fuel'" label="加油量 (L)"><NInput v-model:value="evForm.litersDecimal" /></NFormItem>
          <NFormItem v-else label="下次到期日"><NInput v-model:value="evForm.nextDueOn" placeholder="YYYY-MM-DD" /></NFormItem>
        </div>
        <NFormItem label="备注"><NInput v-model:value="evForm.note" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="eventModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecordEvent">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
