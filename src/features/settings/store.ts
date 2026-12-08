import { defineStore } from 'pinia';
import { ref } from 'vue';
import { applyThemeCssVars } from '@/shared/theme/tokens';
import type { AppSettingsDto, BackupSummaryDto, ThemeMode, UpdateSettingsInput } from '@/shared/types/ipc';
import { createBackup, fetchBackups, fetchSettings, restoreBackup, saveSettings } from './api';

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<AppSettingsDto>({
    theme: 'light',
    baseCurrency: 'CNY',
    timezone: 'Asia/Shanghai',
    dataRoot: '',
    appVersion: '0.1.0',
  });
  const backups = ref<BackupSummaryDto[]>([]);
  const loading = ref(false);
  const backingUp = ref(false);
  const restoring = ref(false);
  const errorMessage = ref<string | null>(null);

  applyThemeCssVars(settings.value.theme);

  async function load(): Promise<void> {
    loading.value = true;
    errorMessage.value = null;
    try {
      const data = await fetchSettings();
      settings.value = data;
      applyThemeCssVars(data.theme);
    } catch (err) {
      errorMessage.value = err instanceof Error ? err.message : '加载设置失败';
    } finally {
      loading.value = false;
    }
  }

  async function update(input: UpdateSettingsInput): Promise<void> {
    const updated = await saveSettings(input);
    settings.value = updated;
    applyThemeCssVars(updated.theme);
  }

  async function toggleTheme(): Promise<void> {
    const nextTheme: ThemeMode = settings.value.theme === 'light' ? 'dark' : 'light';
    // Optimistically apply CSS vars for instant UI feedback; persist via IPC
    applyThemeCssVars(nextTheme);
    try {
      await update({
        theme: nextTheme,
        baseCurrency: settings.value.baseCurrency,
        timezone: settings.value.timezone,
      });
    } catch (err) {
      applyThemeCssVars(settings.value.theme);
      throw err;
    }
  }

  async function loadBackups(): Promise<void> {
    backups.value = await fetchBackups();
  }

  async function runBackup(): Promise<BackupSummaryDto> {
    backingUp.value = true;
    try {
      const created = await createBackup();
      await loadBackups();
      return created;
    } finally {
      backingUp.value = false;
    }
  }

  async function runRestore(backupName: string): Promise<void> {
    restoring.value = true;
    try {
      await restoreBackup(backupName);
      await load();
      await loadBackups();
    } finally {
      restoring.value = false;
    }
  }

  return {
    settings,
    backups,
    loading,
    backingUp,
    restoring,
    errorMessage,
    load,
    update,
    toggleTheme,
    loadBackups,
    runBackup,
    runRestore,
  };
});
