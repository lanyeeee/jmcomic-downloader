<script setup lang="ts">
// This starter template is using Vue 3 <script setup> SFCs
// Check out https://vuejs.org/api/sfc-script-setup.html#script-setup
import { computed, onMounted, onUnmounted, ref } from 'vue'
import AppContent from './AppContent.vue'
import {
  darkTheme,
  GlobalThemeOverrides,
  NConfigProvider,
  NDialogProvider,
  NMessageProvider,
  NModalProvider,
  NNotificationProvider,
} from 'naive-ui'

// 设计语言：Apple HIG（iOS / macOS 语义色 + SF Pro + inset grouped + 单一 tint）
// 品牌橙 #FF7A00 保持不变，只作为交互 tint；其余颜色全部走系统语义色，深色模式自动跟随系统
const BRAND = '#FF7A00'
const BRAND_HOVER = '#FF9330'
const BRAND_PRESSED = '#D96200'
const FONT_FAMILY =
  '-apple-system, BlinkMacSystemFont, "SF Pro Text", "SF Pro Display", "SF Pro Rounded", "PingFang SC", "Helvetica Neue", "Microsoft YaHei", sans-serif'

const prefersDark = ref(false)
let mediaQuery: MediaQueryList | null = null
const onSchemeChange = (event: MediaQueryListEvent) => {
  prefersDark.value = event.matches
}

onMounted(() => {
  mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
  prefersDark.value = mediaQuery.matches
  mediaQuery.addEventListener('change', onSchemeChange)
})

onUnmounted(() => {
  mediaQuery?.removeEventListener('change', onSchemeChange)
})

const theme = computed(() => (prefersDark.value ? darkTheme : null))

const themeOverrides = computed<GlobalThemeOverrides>(() => {
  const d = prefersDark.value

  const c = d
    ? {
        bg: '#000000',
        card: '#1C1C1E',
        label: '#FFFFFF',
        label2: 'rgba(235, 235, 245, 0.6)',
        label3: 'rgba(235, 235, 245, 0.3)',
        separator: 'rgba(84, 84, 88, 0.6)',
        fill: 'rgba(120, 120, 128, 0.36)',
        fillHover: 'rgba(120, 120, 128, 0.46)',
        fillPressed: 'rgba(120, 120, 128, 0.52)',
        hover: 'rgba(120, 120, 128, 0.24)',
        tint: '#FF9F0A',
        tintHover: '#FFB340',
        tintPressed: '#E08600',
        tintRing: 'rgba(255, 159, 10, 0.35)',
        menu: '#2C2C2E',
      }
    : {
        bg: '#F2F2F7',
        card: '#FFFFFF',
        label: '#1C1C1E',
        label2: 'rgba(60, 60, 67, 0.6)',
        label3: 'rgba(60, 60, 67, 0.3)',
        separator: 'rgba(60, 60, 67, 0.18)',
        fill: 'rgba(120, 120, 128, 0.12)',
        fillHover: 'rgba(120, 120, 128, 0.18)',
        fillPressed: 'rgba(120, 120, 128, 0.24)',
        hover: 'rgba(120, 120, 128, 0.08)',
        tint: BRAND,
        tintHover: BRAND_HOVER,
        tintPressed: BRAND_PRESSED,
        tintRing: 'rgba(255, 122, 0, 0.3)',
        menu: '#FFFFFF',
      }

  return {
    common: {
      primaryColor: c.tint,
      primaryColorHover: c.tintHover,
      primaryColorPressed: c.tintPressed,
      primaryColorSuppl: c.tintHover,
      textColorBase: c.label,
      textColor1: c.label,
      textColor2: c.label,
      textColor3: c.label2,
      textColorDisabled: c.label3,
      placeholderColor: c.label3,
      borderColor: c.separator,
      dividerColor: c.separator,
      bodyColor: c.bg,
      cardColor: c.card,
      modalColor: c.card,
      popoverColor: c.card,
      hoverColor: c.hover,
      borderRadius: '10px',
      borderRadiusSmall: '8px',
      fontFamily: FONT_FAMILY,
      fontSize: '14px',
      fontSizeMedium: '14px',
      fontSizeSmall: '13px',
      heightMedium: '34px',
      heightSmall: '30px',
      boxShadow1: '0 1px 4px rgba(0, 0, 0, 0.08)',
      boxShadow2: '0 8px 28px rgba(0, 0, 0, 0.14)',
      boxShadow3: '0 14px 44px rgba(0, 0, 0, 0.18)',
    },
    Card: {
      borderRadius: '12px',
      color: c.card,
      borderColor: 'transparent',
      paddingMedium: '12px',
      paddingSmall: '10px',
    },
    Button: {
      borderRadiusTiny: '7px',
      borderRadiusSmall: '8px',
      borderRadiusMedium: '10px',
      fontWeight: '500',
      fontWeightStrong: '600',
      paddingSmall: '0 12px',
      paddingMedium: '0 16px',
      fontSizeSmall: '13px',
      fontSizeMedium: '14px',
      heightSmall: '30px',
      // 未指定 type 的按钮：iOS 风格的填充灰（secondarySystemFill），无边框
      color: c.fill,
      colorHover: c.fillHover,
      colorPressed: c.fillPressed,
      colorFocus: c.fill,
      textColor: c.label,
      textColorHover: c.label,
      textColorPressed: c.label,
      textColorFocus: c.label,
      border: '1px solid transparent',
      borderHover: '1px solid transparent',
      borderPressed: '1px solid transparent',
      borderFocus: '1px solid transparent',
      boxShadowFocus: `0 0 0 3px ${c.tintRing}`,
    },
    Input: {
      borderRadius: '10px',
      color: c.fill,
      colorFocus: c.fill,
      colorDisabled: c.fill,
      textColor: c.label,
      textColorFocus: c.label,
      placeholderColor: c.label3,
      placeholderColorFocus: c.label3,
      caretColor: c.tint,
      border: '1px solid transparent',
      borderHover: '1px solid transparent',
      borderFocus: `1px solid ${c.tint}`,
      boxShadowFocus: `0 0 0 3px ${c.tintRing}`,
      paddingSmall: '0 10px',
    },
    InputGroup: {
      borderRadius: '10px',
    },
    Select: {
      peers: {
        InternalSelection: {
          borderRadius: '10px',
          color: c.fill,
          colorActive: c.fill,
          colorDisabled: c.fill,
          textColor: c.label,
          textColorActive: c.label,
          placeholderColor: c.label3,
          border: '1px solid transparent',
          borderHover: '1px solid transparent',
          borderActive: '1px solid transparent',
          borderFocus: `1px solid ${c.tint}`,
          boxShadowActive: `0 0 0 3px ${c.tintRing}`,
          boxShadowFocus: `0 0 0 3px ${c.tintRing}`,
          boxShadowHover: 'none',
        },
        InternalSelectMenu: {
          color: c.menu,
          borderRadius: '12px',
          optionBorderRadius: '8px',
          optionColorHover: c.hover,
          optionColorActive: c.tint === BRAND ? 'rgba(255, 122, 0, 0.12)' : 'rgba(255, 159, 10, 0.18)',
          optionColorPending: c.hover,
          optionTextColorActive: c.label,
          optionTextColorHover: c.label,
          optionCheckMarkColor: c.tint,
        },
      },
    },
    Tag: {
      borderRadius: '999px',
      heightSmall: '20px',
      fontSizeSmall: '11px',
      paddingSmall: '0 8px',
      color: c.fill,
      textColor: c.label2,
      border: 'none',
    },
    Radio: {
      // iOS 分段控件：灰色轨道 + 白色滑块（naive 的键名是 buttonBorderColor* / buttonBoxShadow*）
      buttonColor: c.fill,
      buttonColorActive: d ? '#636366' : '#FFFFFF',
      buttonTextColor: c.label2,
      buttonTextColorActive: c.label,
      buttonTextColorHover: c.label,
      buttonBorderRadius: '7px',
      buttonBorderColor: 'transparent',
      buttonBorderColorActive: 'transparent',
      buttonBorderColorHover: 'transparent',
      buttonBoxShadow: 'inset 0 0 0 1px transparent',
      buttonBoxShadowHover: 'inset 0 0 0 1px transparent',
      buttonBoxShadowFocus: 'none',
      boxShadow: `inset 0 0 0 1px ${c.separator}`,
      boxShadowActive: `inset 0 0 0 1px ${c.tint}`,
      boxShadowFocus: `inset 0 0 0 1px ${c.tint}, 0 0 0 3px ${c.tintRing}`,
      boxShadowHover: `inset 0 0 0 1px ${c.tint}`,
      dotColorActive: c.tint,
    },
    Switch: {
      railBorderRadius: '999px',
      buttonBorderRadius: '999px',
      railColorActive: c.tint,
    },
    Pagination: {
      itemBorderRadius: '8px',
      itemFontSizeMedium: '13px',
      itemTextColor: c.label2,
      itemTextColorActive: c.label,
      itemColorActive: c.fill,
      itemColorHover: c.hover,
      itemColorActiveHover: c.fillHover,
    },
    Dropdown: {
      borderRadius: '12px',
      padding: '6px',
      optionBorderRadius: '7px',
      optionColorHover: c.hover,
      optionTextColorHover: c.label,
      optionHeightMedium: '32px',
    },
    Tabs: {
      tabBorderRadius: '8px',
      barColor: c.tint,
      tabTextColorActiveLine: c.tint,
      tabTextColorHoverLine: c.tint,
      tabFontWeightActive: '600',
      tabFontWeight: '500',
    },
    Progress: {
      railHeight: '5px',
      fillColor: c.tint,
    },
    Checkbox: {
      borderRadius: '5px',
      colorChecked: c.tint,
      borderChecked: `1px solid ${c.tint}`,
    },
    Dialog: {
      borderRadius: '16px',
    },
    Popover: {
      borderRadius: '12px',
    },
  } as GlobalThemeOverrides
})
</script>

<template>
  <n-config-provider :theme="theme" :theme-overrides="themeOverrides">
    <n-dialog-provider>
      <n-modal-provider>
        <n-notification-provider placement="bottom-right" :max="3">
          <n-message-provider>
            <app-content />
          </n-message-provider>
        </n-notification-provider>
      </n-modal-provider>
    </n-dialog-provider>
  </n-config-provider>
</template>

<style>
/* ───────────── Apple 语义色（浅色 / 深色自动切换） ───────────── */
:root {
  color-scheme: light;
  --app-bg: #f2f2f7; /* systemGroupedBackground */
  --app-card: #ffffff; /* secondarySystemGroupedBackground */
  --app-sidebar: rgba(249, 249, 249, 0.86);
  --app-label: #1c1c1e; /* label */
  --app-label-2: rgba(60, 60, 67, 0.6); /* secondaryLabel */
  --app-label-3: rgba(60, 60, 67, 0.3); /* tertiaryLabel */
  --app-separator: rgba(60, 60, 67, 0.18); /* separator（发丝线） */
  --app-fill: rgba(120, 120, 128, 0.12); /* secondarySystemFill */
  --app-fill-2: rgba(120, 120, 128, 0.2);
  --app-hover: rgba(120, 120, 128, 0.08);
  --app-tint: #ff7a00; /* 品牌橙：唯一 tint */
  --app-tint-text: #b34a00; /* 文本级 tint（白底 ≥ 4.5:1） */
  --app-tint-soft: rgba(255, 122, 0, 0.12);
  --app-tint-ring: rgba(255, 122, 0, 0.3);
  --app-red: #ff3b30;
  --app-green: #34c759;
  --app-shadow: 0 1px 3px rgba(0, 0, 0, 0.06);
  --app-shadow-lg: 0 8px 28px rgba(0, 0, 0, 0.12);
}

@media (prefers-color-scheme: dark) {
  :root {
    color-scheme: dark;
    --app-bg: #000000;
    --app-card: #1c1c1e;
    --app-sidebar: rgba(28, 28, 30, 0.8);
    --app-label: #ffffff;
    --app-label-2: rgba(235, 235, 245, 0.6);
    --app-label-3: rgba(235, 235, 245, 0.3);
    --app-separator: rgba(84, 84, 88, 0.55);
    --app-fill: rgba(120, 120, 128, 0.36);
    --app-fill-2: rgba(120, 120, 128, 0.48);
    --app-hover: rgba(120, 120, 128, 0.24);
    --app-tint: #ff9f0a;
    --app-tint-text: #ff9f0a;
    --app-tint-soft: rgba(255, 159, 10, 0.18);
    --app-tint-ring: rgba(255, 159, 10, 0.35);
    --app-red: #ff453a;
    --app-green: #30d158;
    --app-shadow: 0 1px 3px rgba(0, 0, 0, 0.4);
    --app-shadow-lg: 0 8px 28px rgba(0, 0, 0, 0.5);
  }
}

html,
body,
#app {
  height: 100%;
  margin: 0;
  background: var(--app-bg);
  font-family:
    -apple-system, BlinkMacSystemFont, 'SF Pro Text', 'SF Pro Display', 'PingFang SC',
    'Helvetica Neue', 'Microsoft YaHei', sans-serif;
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  color: var(--app-label);
  font-size: 14px;
  letter-spacing: -0.01em;
}

/* ───────────── 细滚动条（macOS overlay 风格） ───────────── */
::-webkit-scrollbar {
  width: 10px;
  height: 10px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: transparent;
  border-radius: 8px;
  border: 3px solid transparent;
  background-clip: padding-box;
}

*:hover > ::-webkit-scrollbar-thumb,
::-webkit-scrollbar-thumb:hover {
  background: rgba(120, 120, 128, 0.45);
  border: 3px solid transparent;
  background-clip: padding-box;
}

/* ───────────── 焦点环：键盘可达 ───────────── */
button:focus-visible,
[role='button']:focus-visible,
a:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: 2px;
}

/* ───────────── 共享样式工具类（inset grouped list） ───────────── */
.ios-group {
  background: var(--app-card);
  border-radius: 12px;
  overflow: hidden;
  box-shadow: 0 0 0 0.5px rgba(0, 0, 0, 0.04);
}

.ios-row {
  border-bottom: 0.5px solid var(--app-separator);
}

.ios-row:last-child {
  border-bottom: none;
}

.ios-large-title {
  font-size: 28px;
  line-height: 34px;
  font-weight: 700;
  letter-spacing: -0.03em;
  color: var(--app-label);
  padding: 10px 16px 6px;
}

.ios-secondary {
  color: var(--app-label-2);
}

.ios-tertiary {
  color: var(--app-label-3);
}

/* ───────────── naive-ui 细节贴合 HIG ───────────── */
.n-button {
  transition:
    background-color 0.16s ease,
    border-color 0.16s ease,
    color 0.16s ease,
    box-shadow 0.16s ease,
    transform 0.1s ease;
  -webkit-font-smoothing: antialiased;
}

.n-button:not(.n-button--disabled):active {
  transform: scale(0.98);
}

.n-icon svg {
  shape-rendering: geometricPrecision;
}

/* 去掉旧版渐变/彩色辉光，主按钮就是一块干净的 tint 填充 */
.n-button--primary-type:not(.n-button--disabled):not(.n-button--secondary):not(.n-button--tertiary):not(
    .n-button--quaternary
  ) {
  background-image: none;
  border-color: transparent;
  box-shadow: none;
}

.n-tabs .n-tabs-bar {
  height: 2px;
  border-radius: 2px;
}

.n-pagination .n-pagination-item {
  border: none;
}

.n-card {
  box-shadow: none !important;
}

/* 库存页框选选中态：tint 浅底 + 描边 */
.selected {
  background: var(--app-tint-soft) !important;
  box-shadow: 0 0 0 1.5px var(--app-tint) !important;
}
</style>
