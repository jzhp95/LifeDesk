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
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useSettingsStore } from '@/features/settings/store';
import { invokeCommand, type AssetDto, type NetWorthSnapshotDto } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const settingsStore = useSettingsStore();

const assets = ref<AssetDto[]>([]);
const snapshots = ref<NetWorthSnapshotDto[]>([]);
const createModalOpen = ref(false);
const valModalOpen = ref(false);
const fxModalOpen = ref(false);

const assetForm = reactive({
  name: '',
  kind: 'property',
  currency: 'CNY',
  initialValuationText: '',
  valuedOn: new Date().toISOString().slice(0, 10),
});

const valForm = reactive({
  assetId: '',
  valuedOn: new Date().toISOString().slice(0, 10),
  amountText: '',
});

const fxForm = reactive({
  baseCurrency: 'USD',
  quoteCurrency: 'CNY',
  quotedOn: new Date().toISOString().slice(0, 10),
  rateDecimal: '',
});

async function loadData(): Promise<void> {
  await settingsStore.load();
  [assets.value, snapshots.value] = await Promise.all([
    invokeCommand<AssetDto[]>('list_assets', { includeArchived: false }),
    invokeCommand<NetWorthSnapshotDto[]>('list_net_worth_snapshots'),
  ]);
}

onMounted(() => {
  void loadData();
});

async function handleCreateAsset(): Promise<void> {
  let initMinor: number | undefined;
  if (assetForm.initialValuationText.trim()) {
    try {
      initMinor = parseDecimalToMinor(assetForm.initialValuationText, assetForm.currency);
    } catch (err) {
      message.error(err instanceof Error ? err.message : '估值格式错误');
      return;
    }
  }
  try {
    await invokeCommand('create_asset', {
      input: {
        name: assetForm.name,
        kind: assetForm.kind,
        currency: assetForm.currency,
        initialValuationMinor: initMinor,
        valuedOn: initMinor !== undefined ? assetForm.valuedOn : undefined,
      },
    });
    createModalOpen.value = false;
    assetForm.name = '';
    assetForm.initialValuationText = '';
    message.success('资产已登记');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '登记失败');
  }
}

async function handleRecordValuation(): Promise<void> {
  const ast = assets.value.find((a) => a.id === valForm.assetId);
  if (!ast) return;
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(valForm.amountText, ast.currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '估值格式错误');
    return;
  }
  try {
    await invokeCommand('record_asset_valuation', {
      input: { assetId: ast.id, valuedOn: valForm.valuedOn, amountMinor },
    });
    valModalOpen.value = false;
    message.success('估值已更新');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '更新估值失败');
  }
}

async function handleSaveFx(): Promise<void> {
  try {
    await invokeCommand('upsert_exchange_rate', { input: fxForm });
    fxModalOpen.value = false;
    message.success('汇率已保存');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存汇率失败');
  }
}

async function handleGenerateSnapshot(): Promise<void> {
  try {
    const today = new Date().toISOString().slice(0, 10);
    await invokeCommand('generate_net_worth_snapshot', {
      valuedOn: today,
      baseCurrency: settingsStore.settings.baseCurrency || 'CNY',
    });
    message.success('已生成今日净资产快照');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '生成快照失败');
  }
}

const assetColumns: DataTableColumns<AssetDto> = [
  { title: '资产名称', key: 'name' },
  { title: '类别', key: 'kind', width: 100 },
  { title: '币种', key: 'currency', width: 80 },
  {
    title: '最新估值',
    key: 'latestValuationMinor',
    align: 'right',
    render: (r) =>
      r.latestValuationMinor !== null
        ? formatMinorToDisplay(r.latestValuationMinor, r.currency)
        : '未估值',
  },
  { title: '估值日期', key: 'latestValuedOn', width: 120 },
];

const snapshotColumns: DataTableColumns<NetWorthSnapshotDto> = [
  { title: '快照日期', key: 'valuedOn', width: 120 },
  {
    title: '总资产',
    key: 'assetsMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.assetsMinor, r.baseCurrency),
  },
  {
    title: '总负债',
    key: 'liabilitiesMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.liabilitiesMinor, r.baseCurrency),
  },
  {
    title: '净资产',
    key: 'netWorthMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.netWorthMinor, r.baseCurrency),
  },
  { title: '覆盖与遗漏披露', key: 'coverageJson' },
];
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          资产与净资产快照
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          实物资产估值、汇率维护与去重净资产快照（未折算币种显式披露）
        </p>
      </div>
      <NSpace>
        <NButton @click="fxModalOpen = true">录入汇率</NButton>
        <NButton @click="valModalOpen = true">更新估值</NButton>
        <NButton @click="createModalOpen = true">登记资产</NButton>
        <NButton type="primary" @click="handleGenerateSnapshot">生成今日快照</NButton>
      </NSpace>
    </div>

    <NCard title="资产档案" size="medium">
      <NEmpty v-if="assets.length === 0" description="暂无实物资产记录" />
      <NDataTable v-else :columns="assetColumns" :data="assets" :bordered="false" />
    </NCard>

    <NCard title="历史净资产快照" size="medium">
      <NEmpty v-if="snapshots.length === 0" description="尚未生成净资产快照" />
      <NDataTable v-else :columns="snapshotColumns" :data="snapshots" :bordered="false" />
    </NCard>

    <NModal v-model:show="createModalOpen" preset="card" title="登记资产" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="资产名称"><NInput v-model:value="assetForm.name" placeholder="如 自住房产" /></NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="类型">
            <NSelect
              v-model:value="assetForm.kind"
              :options="[
                { label: '房产', value: 'property' },
                { label: '车辆', value: 'vehicle' },
                { label: '收藏品', value: 'collectible' },
                { label: '其他', value: 'other' },
              ]"
            />
          </NFormItem>
          <NFormItem label="币种"><NInput v-model:value="assetForm.currency" maxlength="3" /></NFormItem>
        </div>
        <NFormItem label="初始估值（可选）"><NInput v-model:value="assetForm.initialValuationText" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="createModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleCreateAsset">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="valModalOpen" preset="card" title="更新资产估值" style="width: 400px">
      <NForm label-placement="top">
        <NFormItem label="选择资产">
          <NSelect
            v-model:value="valForm.assetId"
            :options="assets.map((a) => ({ label: `${a.name} (${a.currency})`, value: a.id }))"
          />
        </NFormItem>
        <NFormItem label="估值日期"><NInput v-model:value="valForm.valuedOn" /></NFormItem>
        <NFormItem label="估值金额"><NInput v-model:value="valForm.amountText" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="valModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleRecordValuation">保存</NButton>
        </NSpace>
      </template>
    </NModal>

    <NModal v-model:show="fxModalOpen" preset="card" title="录入手工汇率" style="width: 400px">
      <NForm label-placement="top">
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="原币种"><NInput v-model:value="fxForm.baseCurrency" maxlength="3" /></NFormItem>
          <NFormItem label="目标基准币种"><NInput v-model:value="fxForm.quoteCurrency" maxlength="3" /></NFormItem>
        </div>
        <NFormItem label="汇率 (1 原币种 = ? 目标币种)"><NInput v-model:value="fxForm.rateDecimal" placeholder="7.25" /></NFormItem>
        <NFormItem label="日期"><NInput v-model:value="fxForm.quotedOn" /></NFormItem>
      </NForm>
      <template #footer>
        <NSpace justify="end">
          <NButton @click="fxModalOpen = false">取消</NButton>
          <NButton type="primary" @click="handleSaveFx">保存</NButton>
        </NSpace>
      </template>
    </NModal>
  </div>
</template>
