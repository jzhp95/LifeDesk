<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue';
import { useRouter } from 'vue-router';
import { NButton, NCard, NCheckbox, NEmpty, NRadioButton, NRadioGroup, NSpace, NTag } from 'naive-ui';
import type { CalendarItemDto } from '@/shared/types/ipc';
import { listCalendarItems, toggleTaskComplete } from '@/features/tasks/api';

const router = useRouter();

const viewMode = ref<'month' | 'week'>('month');
const anchorDate = ref(new Date());
const items = ref<CalendarItemDto[]>([]);
const selectedDate = ref<string>(new Date().toISOString().slice(0, 10));

const todayStr = new Date().toISOString().slice(0, 10);

function toYmd(d: Date): string {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

const rangeBounds = computed(() => {
  const d = anchorDate.value;
  if (viewMode.value === 'week') {
    const dayOfWeek = d.getDay(); // 0=Sun
    const start = new Date(d.getFullYear(), d.getMonth(), d.getDate() - dayOfWeek);
    const end = new Date(start.getFullYear(), start.getMonth(), start.getDate() + 6);
    return { start, end };
  }
  const start = new Date(d.getFullYear(), d.getMonth(), 1);
  const end = new Date(d.getFullYear(), d.getMonth() + 1, 0);
  return { start, end };
});

const calendarCells = computed(() => {
  const cells: Array<{ date: string; day: number; inRange: boolean }> = [];
  const { start, end } = rangeBounds.value;

  if (viewMode.value === 'week') {
    for (let i = 0; i < 7; i++) {
      const cur = new Date(start.getFullYear(), start.getMonth(), start.getDate() + i);
      cells.push({ date: toYmd(cur), day: cur.getDate(), inRange: true });
    }
    return cells;
  }

  const leading = start.getDay();
  for (let i = 0; i < leading; i++) {
    cells.push({ date: `pad-pre-${i}`, day: 0, inRange: false });
  }
  for (let day = 1; day <= end.getDate(); day++) {
    const cur = new Date(start.getFullYear(), start.getMonth(), day);
    cells.push({ date: toYmd(cur), day, inRange: true });
  }
  return cells;
});

const headerTitle = computed(() => {
  const d = anchorDate.value;
  if (viewMode.value === 'week') {
    return `${toYmd(rangeBounds.value.start)} ~ ${toYmd(rangeBounds.value.end)}`;
  }
  return `${d.getFullYear()} 年 ${d.getMonth() + 1} 月`;
});

const selectedDayItems = computed(() =>
  items.value.filter((item) => item.date === selectedDate.value),
);

async function loadRange(): Promise<void> {
  items.value = await listCalendarItems(
    toYmd(rangeBounds.value.start),
    toYmd(rangeBounds.value.end),
  );
}

function shiftPeriod(delta: number): void {
  const d = anchorDate.value;
  if (viewMode.value === 'week') {
    anchorDate.value = new Date(d.getFullYear(), d.getMonth(), d.getDate() + delta * 7);
  } else {
    anchorDate.value = new Date(d.getFullYear(), d.getMonth() + delta, 1);
  }
}

async function handleToggleTask(item: CalendarItemDto, done: boolean): Promise<void> {
  await toggleTaskComplete(item.sourceId, done);
  await loadRange();
}

watch([viewMode, anchorDate], () => {
  void loadRange();
});

onMounted(() => {
  void loadRange();
});
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          日历
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          月/周视图聚合待办任务与账务日期事项，支持状态同步与来源跳转
        </p>
      </div>
      <NSpace>
        <NRadioGroup v-model:value="viewMode" size="small">
          <NRadioButton value="month">月视图</NRadioButton>
          <NRadioButton value="week">周视图</NRadioButton>
        </NRadioGroup>
        <NButton size="small" @click="shiftPeriod(-1)">上一期</NButton>
        <NButton size="small" @click="anchorDate = new Date(); selectedDate = todayStr">今天</NButton>
        <NButton size="small" @click="shiftPeriod(1)">下一期</NButton>
      </NSpace>
    </div>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
      <NCard :title="headerTitle" size="medium" class="lg:col-span-2">
        <div class="grid grid-cols-7 gap-2 text-center text-xs font-medium" style="color: var(--pos-muted)">
          <div v-for="w in ['日', '一', '二', '三', '四', '五', '六']" :key="w">{{ w }}</div>
        </div>

        <div class="mt-2 grid grid-cols-7 gap-2">
          <button
            v-for="cell in calendarCells"
            :key="cell.date"
            type="button"
            :disabled="!cell.inRange"
            class="min-h-[76px] rounded-lg p-1.5 text-left transition"
            :style="{
              border: cell.date === selectedDate ? '1.5px solid var(--pos-primary)' : '1px solid var(--pos-line)',
              background: cell.date === todayStr ? 'var(--pos-primary-soft)' : 'transparent',
              opacity: cell.inRange ? 1 : 0,
            }"
            @click="cell.inRange && (selectedDate = cell.date)"
          >
            <div class="text-xs font-semibold">{{ cell.inRange ? cell.day : '' }}</div>
            <div v-if="cell.inRange" class="mt-1 space-y-0.5">
              <div
                v-for="ev in items.filter((i) => i.date === cell.date).slice(0, 2)"
                :key="ev.id"
                class="truncate rounded px-1 text-[11px]"
                :style="{
                  background: ev.sourceType === 'task' ? 'var(--pos-primary-soft)' : 'var(--pos-bg)',
                  color: 'var(--pos-text)',
                }"
              >
                {{ ev.title }}
              </div>
              <div
                v-if="items.filter((i) => i.date === cell.date).length > 2"
                class="text-[10px]"
                style="color: var(--pos-muted)"
              >
                +{{ items.filter((i) => i.date === cell.date).length - 2 }} 项
              </div>
            </div>
          </button>
        </div>
      </NCard>

      <NCard :title="`${selectedDate} 事项详情`" size="medium">
        <NEmpty v-if="selectedDayItems.length === 0" description="当日暂无聚合事项" />
        <div v-else class="space-y-2">
          <div
            v-for="item in selectedDayItems"
            :key="item.id"
            class="flex items-center justify-between gap-2 rounded-lg p-2.5 text-sm"
            style="border: 1px solid var(--pos-line)"
          >
            <div class="flex items-center gap-2 min-w-0">
              <NCheckbox
                v-if="item.sourceType === 'task'"
                :checked="item.status === 'done'"
                @update:checked="(val: boolean) => handleToggleTask(item, val)"
              />
              <div class="min-w-0">
                <div class="truncate font-medium">{{ item.title }}</div>
                <NTag size="tiny" :bordered="false" class="mt-0.5">
                  {{ item.sourceType === 'task' ? '待办' : '财务' }}
                </NTag>
              </div>
            </div>
            <NButton size="tiny" secondary @click="router.push(item.route)">查看来源</NButton>
          </div>
        </div>
      </NCard>
    </div>
  </div>
</template>
