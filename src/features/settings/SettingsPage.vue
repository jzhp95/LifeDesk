<script setup lang="ts">
import { computed, h, onMounted, reactive, ref, watch } from 'vue';
import {
  NAlert,
  NButton,
  NCard,
  NDataTable,
  NForm,
  NFormItem,
  NInput,
  NModal,
  NRadioButton,
  NRadioGroup,
  NSpace,
  NSwitch,
  NTag,
  useMessage,
  type DataTableColumns,
} from 'naive-ui';
import { useSettingsStore } from './store';
import {
  invokeCommand,
  type AutomationStatusDto,
  type BackupSummaryDto,
  type ReadonlyReportDto,
  type ThemeMode,
} from '@/shared/types/ipc';

const message = useMessage();
const settingsStore = useSettingsStore();

const form = reactive<{
  theme: ThemeMode;
  baseCurrency: string;
  timezone: string;
}>({
  theme: 'light',
  baseCurrency: 'CNY',
  timezone: 'Asia/Shanghai',
});

const saving = ref(false);
const restoreTarget = ref<BackupSummaryDto | null>(null);
const restoreConfirmText = ref('');
const automationStatus = ref<AutomationStatusDto>({ networkEnabled: false, recentJobs: [] });
const readonlyReport = ref<ReadonlyReportDto | null>(null);

watch(
  () => settingsStore.settings,
  (val) => {
    form.theme = val.theme;
    form.baseCurrency = val.baseCurrency;
    form.timezone = val.timezone;
  },
  { immediate: true, deep: true },
);

onMounted(async () => {
  await settingsStore.load();
  await settingsStore.loadBackups();
  automationStatus.value = await invokeCommand<AutomationStatusDto>('get_automation_status');
});

async function handleToggleNetwork(enabled: boolean): Promise<void> {
  try {
    const res = await invokeCommand<boolean>('set_network_enabled', { enabled });
    automationStatus.value.networkEnabled = res;
    message.success(res ? '已启用可选联网能力' : '已禁用联网，应用保持纯离线运行');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '更新联网设置失败');
  }
}

async function handleGenerateReport(): Promise<void> {
  try {
    readonlyReport.value = await invokeCommand<ReadonlyReportDto>('generate_readonly_report', {
      yearMonth: new Date().toISOString().slice(0, 7),
      currency: settingsStore.settings.baseCurrency || 'CNY',
    });
  } catch (err) {
    message.error(err instanceof Error ? err.message : '生成只读报告失败');
  }
}

async function handleSaveSettings(): Promise<void> {
  saving.value = true;
  try {
    await settingsStore.update({
      theme: form.theme,
      baseCurrency: form.baseCurrency,
      timezone: form.timezone,
    });
    message.success('设置已保存并生效');
  } catch (err) {
    message.error(err instanceof Error ? err.message : '保存设置失败');
  } finally {
    saving.value = false;
  }
}

async function handleCreateBackup(): Promise<void> {
  try {
    const created = await settingsStore.runBackup();
    message.success(`备份已创建：${created.name}`);
  } catch (err) {
    message.error(err instanceof Error ? err.message : '创建备份失败');
  }
}

function openRestoreModal(backup: BackupSummaryDto): void {
  restoreTarget.value = backup;
  restoreConfirmText.value = '';
}

async function confirmRestore(): Promise<void> {
  if (!restoreTarget.value) return;
  if (restoreConfirmText.value.trim() !== '确认恢复') {
    message.warning('请输入“确认恢复”以继续');
    return;
  }
  try {
    await settingsStore.runRestore(restoreTarget.value.name);
    message.success('已安全恢复备份数据');
    restoreTarget.value = null;
  } catch (err) {
    message.error(err instanceof Error ? err.message : '恢复失败');
  }
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

const backupColumns = computed<DataTableColumns<BackupSummaryDto>>(() => [
  {
    title: '备份名称',
    key: 'name',
    render: (row) => row.name,
  },
  {
    title: '创建时间',
    key: 'createdAt',
    render: (row) => row.createdAt.replace('T', ' ').slice(0, 19),
  },
  {
    title: '数据库 SHA-256',
    key: 'dbSha256',
    render: (row) => `${row.dbSha256.slice(0, 12)}...`,
  },
  {
    title: '大小 / 附件',
    key: 'totalSizeBytes',
    render: (row) => `${formatBytes(row.totalSizeBytes)} / ${row.attachmentsCount} 附件`,
  },
  {
    title: '操作',
    key: 'actions',
    width: 120,
    render: (row) =>
      h(
        NButton,
        {
          size: 'small',
          type: 'warning',
          secondary: true,
          onClick: () => openRestoreModal(row),
        },
        { default: () => '恢复' },
      ),
  },
]);
</script>

<template>
  <div class="space-y-4">
    <div>
      <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
        设置与数据安全
      </h1>
      <p class="mt-1 text-xs" style="color: var(--pos-muted)">
        本地外观、基础口径以及 SQLite 一致性备份与恢复
      </p>
    </div>

    <div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
      <NCard title="基础设置" size="medium">
        <NForm label-placement="top">
          <NFormItem label="界面主题">
            <NRadioGroup v-model:value="form.theme">
              <NRadioButton value="light">浅色主题</NRadioButton>
              <NRadioButton value="dark">深色主题</NRadioButton>
            </NRadioGroup>
          </NFormItem>

          <NFormItem label="基准币种（ISO 4217 三位代码）">
            <NInput v-model:value="form.baseCurrency" placeholder="例如 CNY" maxlength="3" />
          </NFormItem>

          <NFormItem label="业务时区">
            <NInput v-model:value="form.timezone" placeholder="例如 Asia/Shanghai" />
          </NFormItem>

          <NFormItem label="本地数据根目录（只读展示）">
            <NInput :value="settingsStore.settings.dataRoot || '待初始化'" readonly />
          </NFormItem>

          <NSpace>
            <NButton type="primary" :loading="saving" @click="handleSaveSettings">
              保存设置
            </NButton>
            <NTag :bordered="false">版本 {{ settingsStore.settings.appVersion }}</NTag>
          </NSpace>
        </NForm>
      </NCard>

      <NCard title="一致性备份" size="medium">
        <template #header-extra>
          <NButton
            type="primary"
            size="small"
            :loading="settingsStore.backingUp"
            @click="handleCreateBackup"
          >
            立即创建备份
          </NButton>
        </template>

        <NAlert type="info" :bordered="false" class="mb-4">
          备份使用 SQLite 一致性快照并自动校验完整性、外键约束及 SHA-256；建议定期将备份目录另存至离线存储介质。
        </NAlert>

        <NDataTable
          :columns="backupColumns"
          :data="settingsStore.backups"
          :bordered="false"
          size="small"
          :max-height="300"
        />
      </NCard>
    </div>

    <NCard title="可选自动化与只读分析边界 (v0.5)" size="medium">
      <div class="space-y-4">
        <div class="flex flex-wrap items-center justify-between gap-3">
          <div>
            <div class="text-sm font-medium">允许可选联网功能（默认关闭）</div>
            <div class="text-xs" style="color: var(--pos-muted)">
              关闭时所有核心功能纯离线运行；外部行情失败不会覆盖已有有效行情。
            </div>
          </div>
          <NSwitch
            :value="automationStatus.networkEnabled"
            @update:value="handleToggleNetwork"
          />
        </div>

        <div class="flex items-center gap-2">
          <NButton size="small" secondary @click="handleGenerateReport">
            生成本月只读摘要报告
          </NButton>
        </div>

        <pre
          v-if="readonlyReport"
          class="overflow-x-auto rounded-lg p-3 text-xs"
          style="background: var(--pos-bg); border: 1px solid var(--pos-line)"
        >{{ readonlyReport.markdown }}</pre>
      </div>
    </NCard>

    <NModal
      :show="restoreTarget !== null"
      preset="card"
      title="确认恢复备份"
      style="width: 460px"
      :mask-closable="true"
      @update:show="(val) => { if (!val) restoreTarget = null; }"
    >
      <div class="space-y-3">
        <NAlert type="warning" :bordered="false">
          恢复操作将使用备份 <strong>{{ restoreTarget?.name }}</strong> 替换当前活动数据库与附件。系统会在替换前自动保留当前数据保护副本，若校验失败将自动回滚。
        </NAlert>
        <p class="text-xs" style="color: var(--pos-muted)">
          请输入 <code>确认恢复</code> 以执行此操作：
        </p>
        <NInput v-model:value="restoreConfirmText" placeholder="请输入：确认恢复" />
        <div class="flex justify-end gap-2 pt-2">
          <NButton @click="restoreTarget = null">取消</NButton>
          <NButton
            type="error"
            :loading="settingsStore.restoring"
            @click="confirmRestore"
          >
            执行恢复
          </NButton>
        </div>
      </div>
    </NModal>
  </div>
</template>
