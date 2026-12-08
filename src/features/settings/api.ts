import {
  invokeCommand,
  type AppSettingsDto,
  type BackupSummaryDto,
  type UpdateSettingsInput,
} from '@/shared/types/ipc';

export function fetchSettings(): Promise<AppSettingsDto> {
  return invokeCommand<AppSettingsDto>('get_settings');
}

export function saveSettings(input: UpdateSettingsInput): Promise<AppSettingsDto> {
  return invokeCommand<AppSettingsDto>('update_settings', { input });
}

export function fetchBackups(): Promise<BackupSummaryDto[]> {
  return invokeCommand<BackupSummaryDto[]>('list_backups_cmd');
}

export function createBackup(): Promise<BackupSummaryDto> {
  return invokeCommand<BackupSummaryDto>('create_backup_cmd');
}

export function restoreBackup(backupName: string): Promise<void> {
  return invokeCommand<void>('restore_backup_cmd', { backupName });
}
