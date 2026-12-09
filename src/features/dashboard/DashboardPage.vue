<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useRouter } from 'vue-router';
import { NButton, NCard, NEmpty, NTag } from 'naive-ui';
import { Wallet, ArrowUpRight, PiggyBank, Receipt } from 'lucide-vue-next';
import { useAccountsStore } from '@/features/accounts/store';
import { useFinanceStore } from '@/features/finance/store';
import { useSettingsStore } from '@/features/settings/store';
import { useTasksStore } from '@/features/tasks/store';
import { invokeCommand, type HoldingDto, type NetWorthSnapshotDto } from '@/shared/types/ipc';
import { formatMinorToDisplay } from '@/shared/utils/money';

const router = useRouter();
const accountsStore = useAccountsStore();
const financeStore = useFinanceStore();
const settingsStore = useSettingsStore();
const tasksStore = useTasksStore();

const snapshots = ref<NetWorthSnapshotDto[]>([]);
const holdings = ref<HoldingDto[]>([]);
const currentYm = new Date().toISOString().slice(0, 7);

onMounted(async () => {
  await settingsStore.load();
  const baseCur = settingsStore.settings.baseCurrency || 'CNY';
  const [, , , snaps, holds] = await Promise.all([
    accountsStore.load(),
    financeStore.loadAll(currentYm, baseCur),
    tasksStore.load(),
    invokeCommand<NetWorthSnapshotDto[]>('list_net_worth_snapshots'),
    invokeCommand<HoldingDto[]>('list_holdings'),
  ]);
  snapshots.value = snaps;
  holdings.value = holds;
});

const activeAccountsCount = computed(
  () => accountsStore.items.filter((a) => !a.archivedAt).length,
);

const latestSnapshot = computed(() => snapshots.value[0] ?? null);

const investmentReturnTotal = computed(() => {
  if (holdings.value.length === 0) return null;
  let total = 0;
  let hasQuote = false;
  for (const h of holdings.value) {
    total += h.realizedPnlMinor + h.dividendMinor - h.feeMinor;
    if (h.unrealizedPnlMinor !== null) {
      total += h.unrealizedPnlMinor;
      hasQuote = true;
    }
  }
  return { total, hasQuote };
});

const hasMonthlyEntries = computed(
  () => (financeStore.monthlySummary?.entryCount ?? 0) > 0,
);

const openTasks = computed(() =>
  tasksStore.tasks.filter((t) => t.status === 'open' && !t.archivedAt).slice(0, 5),
);

const recentEntries = computed(() => financeStore.entries.slice(0, 5));

const metricCards = computed(() => {
  const summary = financeStore.monthlySummary;
  const cur = summary?.currency ?? settingsStore.settings.baseCurrency ?? 'CNY';
  return [
    {
      key: 'netWorth',
      title: '净资产',
      value: latestSnapshot.value
        ? formatMinorToDisplay(latestSnapshot.value.netWorthMinor, latestSnapshot.value.baseCurrency)
        : '未录入',
      hint: latestSnapshot.value
        ? `快照日期 ${latestSnapshot.value.valuedOn}`
        : activeAccountsCount.value > 0
          ? `已接入 ${activeAccountsCount.value} 个账户，可前往“资产”生成快照`
          : '暂无账户数据',
      icon: Wallet,
    },
    {
      key: 'monthlySurplus',
      title: '本月结余',
      value: hasMonthlyEntries.value && summary
        ? formatMinorToDisplay(summary.surplusMinor, cur)
        : '未录入',
      hint: hasMonthlyEntries.value && summary
        ? `本月收入 ${formatMinorToDisplay(summary.incomeMinor, cur)}`
        : '暂无本月记账数据',
      icon: PiggyBank,
    },
    {
      key: 'investmentReturn',
      title: '投资收益',
      value: investmentReturnTotal.value
        ? formatMinorToDisplay(investmentReturnTotal.value.total, cur)
        : '未录入',
      hint: investmentReturnTotal.value
        ? investmentReturnTotal.value.hasQuote
          ? '含已实现、未实现及分红扣费'
          : '部分持仓未录入行情'
        : '暂无投资持仓',
      icon: ArrowUpRight,
    },
    {
      key: 'monthlyExpense',
      title: '本月支出',
      value: hasMonthlyEntries.value && summary
        ? formatMinorToDisplay(summary.expenseMinor, cur)
        : '未录入',
      hint: hasMonthlyEntries.value
        ? '已扣除退款与冲正（不含内部转账）'
        : '暂无本月支出记录',
      icon: Receipt,
    },
  ];
});
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          总览
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          个人本地数据工作台 · v0.3（未录入数据时不以 0 伪造统计）
        </p>
      </div>
      <div class="flex gap-2">
        <NButton @click="router.push('/finance')">记一笔</NButton>
        <NButton type="primary" @click="router.push('/accounts')">管理账户</NButton>
      </div>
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
          <NButton text size="small" @click="router.push('/assets')">管理快照</NButton>
        </template>
        <NEmpty
          v-if="snapshots.length === 0"
          description="尚无历史净资产快照，系统不会以今日数值伪造历史趋势"
        >
          <template #extra>
            <NButton size="small" @click="router.push('/assets')">生成净资产快照</NButton>
          </template>
        </NEmpty>
        <div v-else class="space-y-2">
          <div
            v-for="s in snapshots.slice(0, 6)"
            :key="s.id"
            class="flex items-center justify-between text-sm"
          >
            <span>{{ s.valuedOn }}</span>
            <span class="font-mono tabular-nums font-medium">
              {{ formatMinorToDisplay(s.netWorthMinor, s.baseCurrency) }}
            </span>
          </div>
        </div>
      </NCard>

      <NCard title="资产构成" size="medium">
        <template #header-extra>
          <NTag size="small" :bordered="false">
            {{ latestSnapshot ? latestSnapshot.baseCurrency : '未录入' }}
          </NTag>
        </template>
        <NEmpty v-if="!latestSnapshot" description="生成净资产快照后将展示资产与负债构成" />
        <div v-else class="space-y-2 text-sm">
          <div class="flex justify-between">
            <span>纳入统计总资产</span>
            <span class="font-mono tabular-nums">
              {{ formatMinorToDisplay(latestSnapshot.assetsMinor, latestSnapshot.baseCurrency) }}
            </span>
          </div>
          <div class="flex justify-between">
            <span>总负债</span>
            <span class="font-mono tabular-nums">
              {{ formatMinorToDisplay(latestSnapshot.liabilitiesMinor, latestSnapshot.baseCurrency) }}
            </span>
          </div>
          <div class="text-xs" style="color: var(--pos-muted)">
            覆盖说明：{{ latestSnapshot.coverageJson }}
          </div>
        </div>
      </NCard>
    </div>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <NCard title="近期事项" size="medium">
        <template #header-extra>
          <NButton text size="small" @click="router.push('/tasks')">查看全部</NButton>
        </template>
        <NEmpty v-if="openTasks.length === 0" description="暂无待办事项" />
        <div v-else class="space-y-2">
          <div
            v-for="t in openTasks"
            :key="t.id"
            class="flex items-center justify-between text-sm"
          >
            <span class="truncate">{{ t.title }}</span>
            <span class="text-xs" style="color: var(--pos-muted)">{{ t.dueOn ?? '无截止日' }}</span>
          </div>
        </div>
      </NCard>

      <NCard title="最近交易" size="medium">
        <template #header-extra>
          <NButton text size="small" @click="router.push('/finance')">查看流水</NButton>
        </template>
        <NEmpty v-if="recentEntries.length === 0" description="暂无记账流水" />
        <div v-else class="space-y-2">
          <div
            v-for="e in recentEntries"
            :key="e.id"
            class="flex items-center justify-between text-sm"
          >
            <span class="truncate">
              {{ e.occurredOn }} · {{ e.categoryName ?? e.kind }}
              <span v-if="e.note" style="color: var(--pos-muted)">({{ e.note }})</span>
            </span>
            <span class="font-mono tabular-nums font-medium">
              {{ formatMinorToDisplay(e.amountMinor, e.currency) }}
            </span>
          </div>
        </div>
      </NCard>
    </div>
  </div>
</template>
