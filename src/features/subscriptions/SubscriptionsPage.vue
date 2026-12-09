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
  NModal,
  NSelect,
  NSpace,
  NSwitch,
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { invokeCommand, type SubscriptionDto } from '@/shared/types/ipc';
import { formatMinorToDisplay, parseDecimalToMinor } from '@/shared/utils/money';

const message = useMessage();
const items = ref<SubscriptionDto[]>([]);
const includeInactive = ref(false);
const modalOpen = ref(false);

const form = reactive({
  name: '',
  currency: 'CNY',
  amountText: '',
  cycle: 'monthly',
  nextOn: new Date().toISOString().slice(0, 10),
  autoRenew: true,
});

const annualTotalCny = computed(() =>
  items.value
    .filter((s) => s.active && s.currency === 'CNY')
    .reduce((acc, s) => acc + s.annualizedMinor, 0),
);

async function loadData(): Promise<void> {
  items.value = await invokeCommand<SubscriptionDto[]>('list_subscriptions', {
    includeInactive: includeInactive.value,
  });
}

onMounted(() => {
  void loadData();
});

async function handleCreate(): Promise<void> {
  let amountMinor: number;
  try {
    amountMinor = parseDecimalToMinor(form.amountText, form.currency);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '金额无效');
    return;
  }

  try {
    await invokeCommand('create_subscription', {
      input: {
        name: form.name,
        currency: form.currency,
        amountMinor,
        rule: { cycle: form.cycle },
        nextOn: form.nextOn,
        autoRenew: form.autoRenew,
      },
    });
    modalOpen.value = false;
    form.name = '';
    form.amountText = '';
    message.success('订阅已添加');
    await loadData();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '添加失败');
  }
}

async function handleToggleActive(row: SubscriptionDto): Promise<void> {
  await invokeCommand('set_subscription_active', { id: row.id, active: !row.active });
  await loadData();
}

const columns = computed<DataTableColumns<SubscriptionDto>>(() => [
  { title: '订阅名称', key: 'name' },
  {
    title: '金额',
    key: 'amountMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.amountMinor, r.currency),
  },
  { title: '周期', key: 'rule', width: 90, render: (r) => r.rule.cycle },
  { title: '下次续费', key: 'nextOn', width: 110 },
  {
    title: '折算年成本',
    key: 'annualizedMinor',
    align: 'right',
    render: (r) => formatMinorToDisplay(r.annualizedMinor, r.currency),
  },
  {
    title: '状态',
    key: 'active',
    width: 90,
    render: (r) =>
      h(
        NTag,
        { size: 'small', type: r.active ? 'success' : 'default', bordered: false },
        { default: () => (r.active ? '启用中' : '已停用') },
      ),
  },
  {
    title: '操作',
    key: 'actions',
    width: 100,
    render: (r) =>
      h(
        NButton,
        { size: 'small', secondary: true, onClick: () => handleToggleActive(r) },
        { default: () => (r.active ? '停用' : '启用') },
      ),
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          订阅管理
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          周期订阅年度折算成本与到期提醒（仅提醒，不自动扣款）
        </p>
      </div>
      <NButton type="primary" @click="modalOpen = true">添加订阅</NButton>
    </div>

    <NAlert type="info" :bordered="false">
      当前活跃 CNY 订阅折算年度总成本：<strong class="font-mono">{{ formatMinorToDisplay(annualTotalCny, 'CNY') }}</strong>
    </NAlert>

    <NCard size="medium">
      <div class="mb-3 flex justify-end gap-2 text-xs" style="color: var(--pos-muted)">
        <span>显示已停用</span>
        <NSwitch v-model:value="includeInactive" @update:value="() => loadData()" />
      </div>
      <NEmpty v-if="items.length === 0" description="暂无订阅记录" />
      <NDataTable v-else :columns="columns" :data="items" :bordered="false" />
    </NCard>

    <NModal v-model:show="modalOpen" preset="card" title="添加周期订阅" style="width: 420px">
      <NForm label-placement="top">
        <NFormItem label="订阅名称"><NInput v-model:value="form.name" placeholder="如 iCloud+ / 视频会员" /></NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="金额"><NInput v-model:value="form.amountText" /></NFormItem>
          <NFormItem label="币种"><NInput v-model:value="form.currency" maxlength="3" /></NFormItem>
        </div>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="周期">
            <NSelect
              v-model:value="form.cycle"
              :options="[
                { label: '每月', value: 'monthly' },
                { label: '每年', value: 'yearly' },
                { label: '每季', value: 'quarterly' },
                { label: '每周', value: 'weekly' },
              ]"
            />
          </NFormItem>
          <NFormItem label="下次续费日"><NInput v-model:value="form.nextOn" /></NFormItem>
        </div>
        <NFormItem label="自动续费标记"><NSwitch v-model:value="form.autoRenew" /></NFormItem>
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
