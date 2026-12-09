import { createRouter, createWebHashHistory, type RouteRecordRaw } from 'vue-router';
import DashboardPage from '@/features/dashboard/DashboardPage.vue';
import AccountsPage from '@/features/accounts/AccountsPage.vue';
import FinancePage from '@/features/finance/FinancePage.vue';
import CardsPage from '@/features/cards/CardsPage.vue';
import InvestmentsPage from '@/features/investments/InvestmentsPage.vue';
import AssetsPage from '@/features/assets/AssetsPage.vue';
import LoansPage from '@/features/loans/LoansPage.vue';
import HousingPage from '@/features/housing/HousingPage.vue';
import TasksPage from '@/features/tasks/TasksPage.vue';
import CalendarPage from '@/features/calendar/CalendarPage.vue';
import SubscriptionsPage from '@/features/subscriptions/SubscriptionsPage.vue';
import TaxPage from '@/features/tax/TaxPage.vue';
import VehiclesPage from '@/features/vehicles/VehiclesPage.vue';
import HealthPage from '@/features/health/HealthPage.vue';
import SettingsPage from '@/features/settings/SettingsPage.vue';

const routes: RouteRecordRaw[] = [
  { path: '/', name: 'dashboard', component: DashboardPage },
  { path: '/accounts', name: 'accounts', component: AccountsPage },
  { path: '/settings', name: 'settings', component: SettingsPage },
  { path: '/finance', name: 'finance', component: FinancePage },
  { path: '/cards', name: 'cards', component: CardsPage },
  { path: '/investments', name: 'investments', component: InvestmentsPage },
  { path: '/assets', name: 'assets', component: AssetsPage },
  { path: '/loans', name: 'loans', component: LoansPage },
  { path: '/housing', name: 'housing', component: HousingPage },
  { path: '/tasks', name: 'tasks', component: TasksPage },
  { path: '/calendar', name: 'calendar', component: CalendarPage },
  { path: '/subscriptions', name: 'subscriptions', component: SubscriptionsPage },
  { path: '/tax', name: 'tax', component: TaxPage },
  { path: '/vehicles', name: 'vehicles', component: VehiclesPage },
  { path: '/health', name: 'health', component: HealthPage },
];

export const router = createRouter({
  history: createWebHashHistory(),
  routes,
});
