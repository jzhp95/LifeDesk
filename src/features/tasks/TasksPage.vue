<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue';
import {
  NAlert,
  NButton,
  NCard,
  NCheckbox,
  NEmpty,
  NForm,
  NFormItem,
  NInput,
  NInputNumber,
  NModal,
  NSelect,
  NSpace,
  NSwitch,
  NTag,
  useMessage,
} from 'naive-ui';
import type { RecurrenceFreq, TaskDto, TaskPriority } from '@/shared/types/ipc';
import { createTask, updateTask } from './api';
import { useTasksStore } from './store';

const message = useMessage();
const store = useTasksStore();

const modalOpen = ref(false);
const editingTask = ref<TaskDto | null>(null);
const saving = ref(false);

const form = reactive({
  title: '',
  parentId: null as string | null,
  priority: 'normal' as TaskPriority,
  dueOn: '',
  recurrenceEnabled: false,
  freq: 'monthly' as RecurrenceFreq,
  interval: 1,
});

const priorityLabels: Record<TaskPriority, { label: string; type: 'default' | 'info' | 'warning' | 'error' }> = {
  low: { label: '低', type: 'default' },
  normal: { label: '普通', type: 'info' },
  high: { label: '高', type: 'warning' },
  urgent: { label: '紧急', type: 'error' },
};

const parentTaskOptions = computed(() =>
  store.tasks
    .filter((t) => !t.parentId && !t.archivedAt)
    .map((t) => ({ label: t.title, value: t.id })),
);

onMounted(() => {
  void store.load();
});

function openCreateModal(): void {
  editingTask.value = null;
  form.title = '';
  form.parentId = null;
  form.priority = 'normal';
  form.dueOn = '';
  form.recurrenceEnabled = false;
  form.freq = 'monthly';
  form.interval = 1;
  modalOpen.value = true;
}

function openEditModal(task: TaskDto): void {
  editingTask.value = task;
  form.title = task.title;
  form.parentId = task.parentId;
  form.priority = task.priority;
  form.dueOn = task.dueOn ?? '';
  form.recurrenceEnabled = Boolean(task.recurrence);
  form.freq = task.recurrence?.freq ?? 'monthly';
  form.interval = task.recurrence?.interval ?? 1;
  modalOpen.value = true;
}

async function handleSave(): Promise<void> {
  saving.value = true;
  try {
    const recurrence = form.recurrenceEnabled
      ? { freq: form.freq, interval: form.interval }
      : undefined;

    if (editingTask.value) {
      await updateTask({
        id: editingTask.value.id,
        title: form.title,
        priority: form.priority,
        dueOn: form.dueOn || undefined,
        recurrence,
      });
      message.success('任务已更新');
    } else {
      await createTask({
        title: form.title,
        parentId: form.parentId ?? undefined,
        priority: form.priority,
        dueOn: form.dueOn || undefined,
        recurrence,
      });
      message.success('任务已创建');
    }
    modalOpen.value = false;
    await store.load();
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存任务失败');
  } finally {
    saving.value = false;
  }
}
</script>

<template>
  <div class="space-y-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
          待办与提醒
        </h1>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          优先级、子任务、月末安全重复规则与启动到期提醒补偿
        </p>
      </div>
      <NButton type="primary" @click="openCreateModal">新建任务</NButton>
    </div>

    <NAlert v-if="store.reminders.length > 0" type="warning" :bordered="false" title="到期提醒">
      <div class="mt-1 space-y-1">
        <div
          v-for="rem in store.reminders"
          :key="rem.id"
          class="flex items-center justify-between text-xs"
        >
          <span>{{ rem.dueAt }} · {{ rem.title }}</span>
          <NButton size="tiny" quaternary @click="store.dismiss(rem.id)">已知晓</NButton>
        </div>
      </div>
    </NAlert>

    <NCard size="medium">
      <div class="mb-4 flex flex-wrap items-center justify-between gap-3">
        <div class="flex items-center gap-2">
          <NInput
            v-model:value="store.searchQuery"
            placeholder="搜索任务标题"
            clearable
            style="width: 260px"
            @keyup.enter="store.load()"
          />
          <NButton @click="store.load()">搜索</NButton>
        </div>
        <div class="flex items-center gap-2 text-xs" style="color: var(--pos-muted)">
          <span>显示已归档</span>
          <NSwitch v-model:value="store.includeArchived" @update:value="() => store.load()" />
        </div>
      </div>

      <NEmpty
        v-if="!store.loading && store.tasks.length === 0"
        description="暂无待办任务，点击右上角“新建任务”添加"
      />

      <div v-else class="space-y-2">
        <div
          v-for="task in store.tasks"
          :key="task.id"
          class="flex flex-wrap items-center justify-between gap-2 rounded-lg px-3 py-2.5"
          :class="task.parentId ? 'ml-6' : ''"
          style="border: 1px solid var(--pos-line)"
        >
          <div class="flex items-center gap-3">
            <NCheckbox
              :checked="task.status === 'done'"
              @update:checked="(val: boolean) => store.toggleComplete(task.id, val)"
            />
            <div>
              <div
                class="text-sm font-medium"
                :class="task.status === 'done' ? 'line-through opacity-60' : ''"
              >
                {{ task.title }}
              </div>
              <div class="mt-0.5 flex flex-wrap items-center gap-2 text-xs" style="color: var(--pos-muted)">
                <NTag size="tiny" :type="priorityLabels[task.priority].type" :bordered="false">
                  {{ priorityLabels[task.priority].label }}
                </NTag>
                <span v-if="task.dueOn">截止 {{ task.dueOn }}</span>
                <NTag v-if="task.recurrence" size="tiny" :bordered="false">
                  重复: {{ task.recurrence.freq }} (每{{ task.recurrence.interval }}期)
                </NTag>
                <NTag v-if="task.archivedAt" size="tiny" :bordered="false">已归档</NTag>
              </div>
            </div>
          </div>

          <NSpace size="small">
            <NButton size="small" secondary @click="openEditModal(task)">编辑</NButton>
            <NButton
              size="small"
              secondary
              type="warning"
              @click="store.toggleArchive(task.id, !task.archivedAt)"
            >
              {{ task.archivedAt ? '恢复' : '归档' }}
            </NButton>
          </NSpace>
        </div>
      </div>
    </NCard>

    <NModal
      v-model:show="modalOpen"
      preset="card"
      :title="editingTask ? '编辑任务' : '新建任务'"
      style="width: 440px"
    >
      <NForm label-placement="top">
        <NFormItem label="任务标题">
          <NInput v-model:value="form.title" placeholder="例如：核对月度账单" />
        </NFormItem>
        <NFormItem v-if="!editingTask" label="所属父任务（可选）">
          <NSelect
            v-model:value="form.parentId"
            clearable
            placeholder="无（作为主任务）"
            :options="parentTaskOptions"
          />
        </NFormItem>
        <div class="grid grid-cols-2 gap-3">
          <NFormItem label="优先级">
            <NSelect
              v-model:value="form.priority"
              :options="[
                { label: '低', value: 'low' },
                { label: '普通', value: 'normal' },
                { label: '高', value: 'high' },
                { label: '紧急', value: 'urgent' },
              ]"
            />
          </NFormItem>
          <NFormItem label="截止日期（可选）">
            <NInput v-model:value="form.dueOn" placeholder="YYYY-MM-DD" />
          </NFormItem>
        </div>
        <NFormItem label="重复规则">
          <div class="flex items-center gap-3">
            <NSwitch v-model:value="form.recurrenceEnabled" />
            <NSelect
              v-if="form.recurrenceEnabled"
              v-model:value="form.freq"
              style="width: 120px"
              :options="[
                { label: '每日', value: 'daily' },
                { label: '每周', value: 'weekly' },
                { label: '每月', value: 'monthly' },
                { label: '每年', value: 'yearly' },
              ]"
            />
            <NInputNumber
              v-if="form.recurrenceEnabled"
              v-model:value="form.interval"
              :min="1"
              style="width: 90px"
            />
          </div>
        </NFormItem>
      </NForm>
      <template #footer>
        <div class="flex justify-end gap-2">
          <NButton @click="modalOpen = false">取消</NButton>
          <NButton type="primary" :loading="saving" @click="handleSave">保存</NButton>
        </div>
      </template>
    </NModal>
  </div>
</template>
