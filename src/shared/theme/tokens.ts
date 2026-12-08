import type { GlobalThemeOverrides } from 'naive-ui';
import type { ThemeMode } from '@/shared/types/ipc';

export const DESIGN_TOKENS = {
  light: {
    bg: '#f6f8fb',
    sidebar: '#ffffff',
    card: '#ffffff',
    text: '#182336',
    muted: '#66758a',
    line: '#e5eaf1',
    primary: '#345be7',
    primarySoft: '#eef2ff',
    positive: '#16815b',
    negative: '#c24143',
  },
  dark: {
    bg: '#111723',
    sidebar: '#171f2d',
    card: '#1b2433',
    text: '#e8eef8',
    muted: '#a0adc2',
    line: '#303c50',
    primary: '#90a6ff',
    primarySoft: '#293859',
    positive: '#66d6a1',
    negative: '#ff9898',
  },
  font: {
    family: 'Segoe UI, Microsoft YaHei UI, PingFang SC, sans-serif',
    body: 14,
    caption: 12,
    heading: 28,
  },
  layout: {
    sidebar: 224,
    collapsed: 64,
    padding: 28,
    gap: 16,
    radius: 12,
  },
} as const;

export function getNaiveThemeOverrides(mode: ThemeMode): GlobalThemeOverrides {
  const palette = DESIGN_TOKENS[mode];
  return {
    common: {
      fontFamily: DESIGN_TOKENS.font.family,
      fontSize: `${DESIGN_TOKENS.font.body}px`,
      borderRadius: `${DESIGN_TOKENS.layout.radius}px`,
      primaryColor: palette.primary,
      primaryColorHover: palette.primary,
      primaryColorPressed: palette.primary,
      primaryColorSuppl: palette.primarySoft,
      bodyColor: palette.bg,
      cardColor: palette.card,
      modalColor: palette.card,
      popoverColor: palette.card,
      tableColor: palette.card,
      textColorBase: palette.text,
      textColor1: palette.text,
      textColor2: palette.text,
      textColor3: palette.muted,
      borderColor: palette.line,
      dividerColor: palette.line,
      successColor: palette.positive,
      errorColor: palette.negative,
    },
    Card: {
      borderRadius: `${DESIGN_TOKENS.layout.radius}px`,
      borderColor: palette.line,
      paddingMedium: '20px',
    },
  };
}

export function applyThemeCssVars(mode: ThemeMode): void {
  const palette = DESIGN_TOKENS[mode];
  const root = document.documentElement;
  root.dataset.theme = mode;
  root.style.setProperty('--pos-bg', palette.bg);
  root.style.setProperty('--pos-sidebar', palette.sidebar);
  root.style.setProperty('--pos-card', palette.card);
  root.style.setProperty('--pos-text', palette.text);
  root.style.setProperty('--pos-muted', palette.muted);
  root.style.setProperty('--pos-line', palette.line);
  root.style.setProperty('--pos-primary', palette.primary);
  root.style.setProperty('--pos-primary-soft', palette.primarySoft);
  root.style.setProperty('--pos-positive', palette.positive);
  root.style.setProperty('--pos-negative', palette.negative);
}
