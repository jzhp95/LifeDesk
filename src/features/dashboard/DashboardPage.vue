<script setup lang="ts">
import { onMounted, computed } from 'vue';
import { useRouter } from 'vue-router';
import { NButton, NCard, NEmpty, NTag } from 'naive-ui';
import { Wallet, ArrowUpRight, PiggyBank, Receipt } from 'lucide-vue-next';
import { useAccountsStore } from '@/features/accounts/store';

const router = useRouter();
const accountsStore = useAccountsStore();

onMounted(() => {
  void accountsStore.load();
});

const activeAccountsCount = computed(
  () => accountsStore.items.filter((a) => !a.archivedAt).length,
);

const metricCards = computed(() => [
  {
    key: 'netWorth',
    title: '净资产',
    value: '未录入',
    hint: activeAccountsCount.value > 0 ? `已接入 ${activeAccountsCount.value} 个账户，待 v0.3 净资产快照` : '暂无账户数据',
    icon: Wallet,
  },
  {
    key: 'monthlySurplus',
    title: '本月结余',
    value: '未录入',
    hint: '记账流水将于 v0.2 启用',
    icon: PiggyBank,
  },
  {
    key: 'investmentReturn',
    title: '投资收益',
    value: '未录入',
    hint: '投资模块将于 v0.3 启用',
    icon: ArrowUpRight,
  },
  {
    key: 'monthlyExpense',
    title: '本月支出',
    value: '未录入',
    hint: '记账流水将于 v0.2 启用',
    icon: Receipt,
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          总览
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          个人本地数据工作台 · 基础平台 v0.1（未录入数据时不以 0 伪造统计）
        </p>
      </div>
      <NButton type="primary" @click="router.push('/accounts')">
        管理账户
      </NButton>
    </div>

    <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
      <NCard v-for="card in metricCards" :key="card.key" size="medium">
        <div class="flex items-start justify-between">
          <div>
            <div class="text-xs font-medium" style="color: var(--pos-muted)">
              {{ card.title }}
            </div>
            <div
              class="mt-2 font-mono text-2xl font-semibold tabular-nums"
              style="color: var(--pos-text)"
            >
              {{ card.value }}
            </div>
            <div class="mt-2 text-xs" style="color: var(--pos-muted)">
              {{ card.hint }}
            </div>
          </div>
          <div
            class="flex h-9 w-9 items-center justify-center rounded-lg"
            style="background: var(--pos-primary-soft); color: var(--pos-primary)"
          >
            <component :is="card.icon" :size="18" />
          </div>
        </div>
      </NCard>
    </div>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <NCard title="净资产趋势" size="medium">
        <template #header-extra>
          <NTag size="small" :bordered="false">未录入</NTag>
        </template>
        <NEmpty description="尚无历史净资产快照，系统不会以今日数值伪造历史趋势">
          <template #extra>
            <NButton v-if="activeAccountsCount === 0" size="small" @click="router.push('/accounts')">
              创建首个账户
            </NButton>
          </template>
        </NEmpty>
      </NCard>

      <NCard title="资产构成" size="medium">
        <template #header-extra>
          <NTag size="small" :bordered="false">未录入</NTag>
        </template>
        <NEmpty description="录入账户并启用多模块后将按币种与资产类别展示构成" />
      </NCard>
    </div>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <NCard title="近期事项" size="medium">
        <NEmpty description="待办与提醒模块将在 v0.2 版本提供" />
      </NCard>

      <NCard title="最近交易" size="medium">
        <NEmpty description="复式记账流水将在 v0.2 版本提供" />
      </NCard>
    </div>
  </div>
</template>
