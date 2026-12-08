<script setup lang="ts">
import { computed, h, onMounted, onUnmounted, ref, type Component } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import {
  NButton,
  NInput,
  NLayout,
  NLayoutContent,
  NLayoutSider,
  NMenu,
  NModal,
  type MenuOption,
} from 'naive-ui';
import {
  LayoutDashboard,
  Wallet,
  CreditCard,
  TrendingUp,
  Landmark,
  Home,
  Building2,
  Receipt,
  CheckSquare,
  CalendarDays,
  Repeat,
  FileSpreadsheet,
  Car,
  HeartPulse,
  Settings,
  PanelLeftClose,
  PanelLeftOpen,
  Sun,
  Moon,
  Search,
  FolderKanban,
  CalendarCheck,
} from 'lucide-vue-next';
import { DESIGN_TOKENS } from '@/shared/theme/tokens';
import { useSettingsStore } from '@/features/settings/store';

const route = useRoute();
const router = useRouter();
const settingsStore = useSettingsStore();

const collapsed = ref(false);
const expandedKeys = ref<string[]>(['grp-workspace', 'grp-daily']);
const quickSearchOpen = ref(false);
const quickQuery = ref('');

interface NavItemMeta {
  key: string;
  label: string;
  group: string;
  icon: Component;
}

const navItems: NavItemMeta[] = [
  { key: '/', label: '总览', group: '工作空间', icon: LayoutDashboard },
  { key: '/finance', label: '财务', group: '工作空间', icon: Receipt },
  { key: '/accounts', label: '账户', group: '工作空间', icon: Wallet },
  { key: '/cards', label: '信用卡', group: '工作空间', icon: CreditCard },
  { key: '/investments', label: '投资', group: '工作空间', icon: TrendingUp },
  { key: '/assets', label: '资产', group: '工作空间', icon: Landmark },
  { key: '/loans', label: '房贷', group: '工作空间', icon: Home },
  { key: '/housing', label: '公积金', group: '工作空间', icon: Building2 },
  { key: '/tasks', label: '待办', group: '日常', icon: CheckSquare },
  { key: '/calendar', label: '日历', group: '日常', icon: CalendarDays },
  { key: '/subscriptions', label: '订阅', group: '日常', icon: Repeat },
  { key: '/tax', label: '个税', group: '日常', icon: FileSpreadsheet },
  { key: '/vehicles', label: '车辆', group: '日常', icon: Car },
  { key: '/health', label: '健康', group: '日常', icon: HeartPulse },
  { key: '/settings', label: '设置', group: '系统', icon: Settings },
];

const renderIcon = (icon: Component) => () => h(icon, { size: 17 });

const menuOptions = computed<MenuOption[]>(() => {
  const workspace = navItems
    .filter((i) => i.group === '工作空间')
    .map((i) => ({ label: i.label, key: i.key, icon: renderIcon(i.icon) }));

  const daily = navItems
    .filter((i) => i.group === '日常')
    .map((i) => ({ label: i.label, key: i.key, icon: renderIcon(i.icon) }));

  const settingsItem = navItems.find((i) => i.key === '/settings')!;

  if (collapsed.value) {
    return [
      ...workspace,
      { type: 'divider', key: 'div-mid' },
      ...daily,
      { type: 'divider', key: 'div-bottom' },
      { label: settingsItem.label, key: settingsItem.key, icon: renderIcon(settingsItem.icon) },
    ];
  }

  return [
    {
      label: '工作空间',
      key: 'grp-workspace',
      icon: renderIcon(FolderKanban),
      children: workspace,
    },
    {
      label: '日常',
      key: 'grp-daily',
      icon: renderIcon(CalendarCheck),
      children: daily,
    },
    { type: 'divider', key: 'div-bottom' },
    { label: settingsItem.label, key: settingsItem.key, icon: renderIcon(settingsItem.icon) },
  ];
});

const quickMatches = computed(() => {
  const q = quickQuery.value.trim().toLowerCase();
  if (!q) return navItems;
  return navItems.filter(
    (item) => item.label.toLowerCase().includes(q) || item.group.toLowerCase().includes(q),
  );
});

function handleKeydown(e: KeyboardEvent): void {
  if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
    e.preventDefault();
    quickQuery.value = '';
    quickSearchOpen.value = !quickSearchOpen.value;
  }
}

function handleMenuSelect(key: string): void {
  if (key.startsWith('/')) {
    void router.push(key);
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown);
  void settingsStore.load();
});

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown);
});
</script>

<template>
  <NLayout has-sider class="h-screen overflow-hidden" style="background: var(--pos-bg)">
    <NLayoutSider
      collapse-mode="width"
      :collapsed="collapsed"
      :collapsed-width="DESIGN_TOKENS.layout.collapsed"
      :width="DESIGN_TOKENS.layout.sidebar"
      bordered
      class="h-screen overflow-hidden"
      content-style="height: 100%; overflow: hidden; display: flex; flex-direction: column; justify-content: space-between;"
      style="background: var(--pos-sidebar); border-color: var(--pos-line)"
    >
      <div class="flex min-h-0 flex-1 flex-col overflow-hidden">
        <div
          class="flex shrink-0 items-center justify-between px-4 py-3"
          style="border-bottom: 1px solid var(--pos-line)"
        >
          <div v-if="!collapsed" class="flex items-center gap-2">
            <div
              class="flex h-7 w-7 items-center justify-center rounded-lg text-xs font-bold text-white"
              style="background: var(--pos-primary)"
            >
              P
            </div>
            <span class="text-sm font-semibold" style="color: var(--pos-text)">
              PersonalOS
            </span>
          </div>
          <NButton
            quaternary
            circle
            size="small"
            aria-label="切换侧栏"
            @click="collapsed = !collapsed"
          >
            <template #icon>
              <PanelLeftOpen v-if="collapsed" :size="18" />
              <PanelLeftClose v-else :size="18" />
            </template>
          </NButton>
        </div>

        <div v-if="!collapsed" class="shrink-0 px-3 pt-2.5">
          <NButton
            block
            secondary
            size="small"
            class="justify-between"
            @click="quickSearchOpen = true"
          >
            <span class="flex items-center gap-1.5 text-xs" style="color: var(--pos-muted)">
              <Search :size="14" />
              快捷跳转...
            </span>
            <span class="text-[11px]" style="color: var(--pos-muted)">Ctrl+K</span>
          </NButton>
        </div>

        <div class="min-h-0 flex-1 overflow-hidden">
          <NMenu
            v-model:expanded-keys="expandedKeys"
            :value="route.path"
            :collapsed="collapsed"
            :collapsed-width="DESIGN_TOKENS.layout.collapsed"
            :collapsed-icon-size="18"
            :indent="18"
            :root-indent="16"
            :options="menuOptions"
            class="mt-1 pos-compact-menu"
            @update:value="handleMenuSelect"
          />
        </div>
      </div>

      <div class="shrink-0 p-3" style="border-top: 1px solid var(--pos-line)">
        <NButton
          block
          quaternary
          size="small"
          @click="settingsStore.toggleTheme()"
        >
          <template #icon>
            <Moon v-if="settingsStore.settings.theme === 'light'" :size="16" />
            <Sun v-else :size="16" />
          </template>
          <span v-if="!collapsed">
            {{ settingsStore.settings.theme === 'light' ? '深色模式' : '浅色模式' }}
          </span>
        </NButton>
      </div>
    </NLayoutSider>

    <NLayoutContent
      class="h-screen overflow-y-auto"
      content-style="padding: 28px; min-height: 100%;"
      style="background: var(--pos-bg)"
    >
      <div class="mx-auto max-w-[1280px]">
        <slot />
      </div>
    </NLayoutContent>

    <NModal
      v-model:show="quickSearchOpen"
      preset="card"
      title="快捷导航 (Ctrl+K)"
      style="width: 420px"
      :mask-closable="true"
    >
      <div class="space-y-3">
        <NInput
          v-model:value="quickQuery"
          placeholder="输入模块名称（如 账户、设置、房贷）"
          autofocus
        />
        <div class="max-h-72 space-y-1 overflow-y-auto">
          <button
            v-for="item in quickMatches"
            :key="item.key"
            type="button"
            class="flex w-full items-center justify-between rounded-lg px-3 py-2 text-left text-sm transition hover:opacity-80"
            style="background: var(--pos-bg); color: var(--pos-text)"
            @click="() => { router.push(item.key); quickSearchOpen = false; }"
          >
            <span class="flex items-center gap-2">
              <component :is="item.icon" :size="16" />
              <span>{{ item.label }}</span>
            </span>
            <span class="text-xs" style="color: var(--pos-muted)">{{ item.group }}</span>
          </button>
        </div>
      </div>
    </NModal>
  </NLayout>
</template>

<style scoped>
.pos-compact-menu :deep(.n-menu-item) {
  height: 34px;
  margin-top: 2px;
}

.pos-compact-menu :deep(.n-menu-item-content) {
  height: 34px;
}
</style>
