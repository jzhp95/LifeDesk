import { describe, expect, it, vi } from 'vitest';
import { mount } from '@vue/test-utils';
import { createPinia } from 'pinia';
import { createMemoryHistory, createRouter } from 'vue-router';
import DashboardPage from './DashboardPage.vue';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn((cmd: string) => {
    if (cmd === 'get_settings') {
      return Promise.resolve({
        theme: 'light',
        baseCurrency: 'CNY',
        timezone: 'Asia/Shanghai',
        dataRoot: '',
        appVersion: '0.1.0',
      });
    }
    if (cmd === 'get_monthly_finance_summary') {
      return Promise.resolve({
        yearMonth: '2026-12',
        currency: 'CNY',
        incomeMinor: 0,
        expenseMinor: 0,
        surplusMinor: 0,
        entryCount: 0,
      });
    }
    return Promise.resolve([]);
  }),
}));

describe('DashboardPage empty state', () => {
  it('displays 未录入 instead of fabricating 0 when no data exists', async () => {
    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/', component: DashboardPage },
        { path: '/accounts', component: { template: '<div />' } },
        { path: '/assets', component: { template: '<div />' } },
        { path: '/finance', component: { template: '<div />' } },
        { path: '/tasks', component: { template: '<div />' } },
      ],
    });
    await router.push('/');
    await router.isReady();

    const wrapper = mount(DashboardPage, {
      global: {
        plugins: [createPinia(), router],
      },
    });

    expect(wrapper.text()).toContain('未录入');
    expect(wrapper.text()).toContain('尚无历史净资产快照');
  });
});
