import {
  invokeCommand,
  type CalendarItemDto,
  type RecurrenceRule,
  type ReminderDto,
  type TaskDto,
  type TaskPriority,
} from '@/shared/types/ipc';

export function listTasks(includeArchived: boolean, query?: string): Promise<TaskDto[]> {
  return invokeCommand<TaskDto[]>('list_tasks', { includeArchived, query });
}

export function createTask(input: {
  title: string;
  parentId?: string;
  priority: TaskPriority;
  dueOn?: string;
  recurrence?: RecurrenceRule;
}): Promise<TaskDto> {
  return invokeCommand<TaskDto>('create_task', { input });
}

export function updateTask(input: {
  id: string;
  title: string;
  priority: TaskPriority;
  dueOn?: string;
  recurrence?: RecurrenceRule;
}): Promise<TaskDto> {
  return invokeCommand<TaskDto>('update_task', { input });
}

export function toggleTaskComplete(id: string, completed: boolean): Promise<TaskDto> {
  return invokeCommand<TaskDto>('toggle_task_complete', { id, completed });
}

export function setTaskArchived(id: string, archived: boolean): Promise<TaskDto> {
  return invokeCommand<TaskDto>('set_task_archived', { id, archived });
}

export function compensateDueReminders(todayYmd?: string): Promise<ReminderDto[]> {
  return invokeCommand<ReminderDto[]>('compensate_due_reminders', { todayYmd });
}

export function dismissReminder(id: string): Promise<void> {
  return invokeCommand<void>('dismiss_reminder', { id });
}

export function listCalendarItems(
  startDate: string,
  endDate: string,
): Promise<CalendarItemDto[]> {
  return invokeCommand<CalendarItemDto[]>('list_calendar_items', { startDate, endDate });
}
