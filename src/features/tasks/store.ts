import { defineStore } from 'pinia';
import { ref } from 'vue';
import type { ReminderDto, TaskDto } from '@/shared/types/ipc';
import {
  compensateDueReminders,
  dismissReminder,
  listTasks,
  setTaskArchived,
  toggleTaskComplete,
} from './api';

export const useTasksStore = defineStore('tasks', () => {
  const tasks = ref<TaskDto[]>([]);
  const reminders = ref<ReminderDto[]>([]);
  const includeArchived = ref(false);
  const searchQuery = ref('');
  const loading = ref(false);

  async function load(): Promise<void> {
    loading.value = true;
    try {
      const [taskList, reminderList] = await Promise.all([
        listTasks(includeArchived.value, searchQuery.value || undefined),
        compensateDueReminders(),
      ]);
      tasks.value = taskList;
      reminders.value = reminderList;
    } finally {
      loading.value = false;
    }
  }

  async function toggleComplete(id: string, completed: boolean): Promise<void> {
    await toggleTaskComplete(id, completed);
    await load();
  }

  async function toggleArchive(id: string, archived: boolean): Promise<void> {
    await setTaskArchived(id, archived);
    await load();
  }

  async function dismiss(id: string): Promise<void> {
    await dismissReminder(id);
    await load();
  }

  return {
    tasks,
    reminders,
    includeArchived,
    searchQuery,
    loading,
    load,
    toggleComplete,
    toggleArchive,
    dismiss,
  };
});
