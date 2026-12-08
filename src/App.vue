<script setup lang="ts">
import { computed } from 'vue';
import { RouterView } from 'vue-router';
import { darkTheme, dateZhCN, NConfigProvider, NMessageProvider, zhCN } from 'naive-ui';
import AppShell from '@/app/AppShell.vue';
import { useSettingsStore } from '@/features/settings/store';
import { getNaiveThemeOverrides } from '@/shared/theme/tokens';

const settingsStore = useSettingsStore();

const naiveTheme = computed(() =>
  settingsStore.settings.theme === 'dark' ? darkTheme : null,
);
const themeOverrides = computed(() =>
  getNaiveThemeOverrides(settingsStore.settings.theme),
);
</script>

<template>
  <NConfigProvider
    :theme="naiveTheme"
    :theme-overrides="themeOverrides"
    :locale="zhCN"
    :date-locale="dateZhCN"
  >
    <NMessageProvider>
      <AppShell>
        <RouterView />
      </AppShell>
    </NMessageProvider>
  </NConfigProvider>
</template>
