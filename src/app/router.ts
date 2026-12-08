import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router';
import DashboardPage from '@/features/dashboard/DashboardPage.vue';
import AccountsPage from '@/features/accounts/AccountsPage.vue';
import SettingsPage from '@/features/settings/SettingsPage.vue';
import PlaceholderPage from '@/shared/components/PlaceholderPage.vue';

const routes: RouteRecordRaw[] = [
  { path: '/', name: 'dashboard', component: DashboardPage },
  { path: '/accounts', name: 'accounts', component: AccountsPage },
  { path: '/settings', name: 'settings', component: SettingsPage },
  {
    path: '/finance',
    name: 'finance',
    component: PlaceholderPage,
    props: { title: '财务', version: 'v0.2', description: '复式记账收支、转账、预算与导入导出' },
  },
  {
    path: '/cards',
    name: 'cards',
    component: PlaceholderPage,
    props: { title: '信用卡', version: 'v0.3', description: '账单日/还款日、额度与年费权益管理' },
  },
  {
    path: '/investments',
    name: 'investments',
    component: PlaceholderPage,
    props: { title: '投资', version: 'v0.3', description: '标的持仓、交易费用、分红与定投计划' },
  },
  {
    path: '/assets',
    name: 'assets',
    component: PlaceholderPage,
    props: { title: '资产', version: 'v0.3', description: '房产、车辆、实物资产与负债估值历史' },
  },
  {
    path: '/loans',
    name: 'loans',
    component: PlaceholderPage,
    props: { title: '房贷', version: 'v0.3', description: '等额本金/本息模拟、实还核对与提前还款' },
  },
  {
    path: '/housing',
    name: 'housing',
    component: PlaceholderPage,
    props: { title: '公积金', version: 'v0.3', description: '缴存、提取、结息与周期计划' },
  },
  {
    path: '/tasks',
    name: 'tasks',
    component: PlaceholderPage,
    props: { title: '待办', version: 'v0.2', description: '优先级、子任务、截止提醒与重复任务' },
  },
  {
    path: '/calendar',
    name: 'calendar',
    component: PlaceholderPage,
    props: { title: '日历', version: 'v0.2', description: '月/周视图与跨模块事项聚合' },
  },
  {
    path: '/subscriptions',
    name: 'subscriptions',
    component: PlaceholderPage,
    props: { title: '订阅', version: 'v0.4', description: '周期订阅成本、自动续费状态与提醒' },
  },
  {
    path: '/tax',
    name: 'tax',
    component: PlaceholderPage,
    props: { title: '个税', version: 'v0.4', description: '工资奖金、专项扣除与年度政策模拟' },
  },
  {
    path: '/vehicles',
    name: 'vehicles',
    component: PlaceholderPage,
    props: { title: '车辆', version: 'v0.4', description: '加油、里程、维保、保险与年检记录' },
  },
  {
    path: '/health',
    name: 'health',
    component: PlaceholderPage,
    props: { title: '健康', version: 'v0.4', description: '体重、运动与自定义健康指标趋势' },
  },
];

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
});
