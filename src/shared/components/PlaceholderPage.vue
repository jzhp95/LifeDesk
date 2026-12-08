<script setup lang="ts">
import { NButton, NCard, NEmpty, NTag } from 'naive-ui';
import { useRouter } from 'vue-router';

defineProps<{
  title: string;
  version: string;
  description: string;
}>();

const router = useRouter();
</script>

<template>
  <div class="space-y-4">
    <div class="flex items-center justify-between">
      <div>
        <div class="flex items-center gap-2">
          <h1 class="text-[26px] font-semibold leading-tight" style="color: var(--pos-text)">
            {{ title }}
          </h1>
          <NTag size="small" type="info" :bordered="false">计划版本 {{ version }}</NTag>
        </div>
        <p class="mt-1 text-xs" style="color: var(--pos-muted)">
          {{ description }}
        </p>
      </div>
    </div>

    <NCard size="medium">
      <NEmpty :description="`「${title}」模块将在 ${version} 实现，当前仅保留导航占位（不展示虚假业务数据）`">
        <template #extra>
          <div class="flex gap-2">
            <NButton @click="router.push('/')">返回总览</NButton>
            <NButton type="primary" @click="router.push('/accounts')">前往账户管理</NButton>
          </div>
        </template>
      </NEmpty>
    </NCard>
  </div>
</template>
