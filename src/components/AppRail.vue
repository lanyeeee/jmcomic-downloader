<script setup lang="ts">
import { computed } from 'vue'
import { CurrentTabName } from '../types.ts'
import { NAvatar, NIcon, NTooltip } from 'naive-ui'
import {
  PhMagnifyingGlass,
  PhHeart,
  PhCalendarBlank,
  PhFolderOpen,
  PhListDashes,
  PhClockCounterClockwise,
  PhInfo,
  PhUser,
  PhBookOpen,
} from '@phosphor-icons/vue'
import { useStore } from '../store.ts'

defineProps<{
  current: CurrentTabName
}>()

const emit = defineEmits<{
  (e: 'update:current', value: CurrentTabName): void
  (e: 'login'): void
  (e: 'logs'): void
  (e: 'about'): void
}>()

const store = useStore()

const navItems = [
  { name: 'search' as const, label: '搜索', shortcut: '⌘1', icon: PhMagnifyingGlass },
  { name: 'favorite' as const, label: '收藏夹', shortcut: '⌘2', icon: PhHeart },
  { name: 'weekly' as const, label: '每周必看', shortcut: '⌘3', icon: PhCalendarBlank },
  { name: 'downloaded' as const, label: '本地库存', shortcut: '⌘4', icon: PhFolderOpen },
  { name: 'chapter' as const, label: '章节详情', shortcut: '⌘5', icon: PhListDashes },
]

const runningCount = computed(() => {
  let count = 0
  for (const progress of store.progresses.values()) {
    if (progress.state === 'Downloading' || progress.state === 'Pending') {
      count += 1
    }
  }
  return count
})

function select(name: CurrentTabName) {
  emit('update:current', name)
}
</script>

<template>
  <nav class="sidebar shrink-0 h-full flex flex-col select-none">
    <div class="brand flex items-center gap-2.5 px-4 pt-4 pb-3">
      <div
        class="brand-glyph w-8 h-8 rounded-[9px] flex items-center justify-center shrink-0"
        style="background: var(--app-tint); color: #fff">
        <n-icon :size="18">
          <PhBookOpen />
        </n-icon>
      </div>
      <div class="brand-text min-w-0">
        <div class="brand-name text-[15px] font-semibold leading-tight truncate">禁漫下载器</div>
        <div class="brand-sub text-[11px] leading-tight" style="color: var(--app-label-3)">JMComic</div>
      </div>
    </div>

    <div class="section-title px-5 pt-2 pb-1.5 text-[11px] font-semibold tracking-wide" style="color: var(--app-label-2)">
      浏览
    </div>

    <div class="flex flex-col gap-0.5 px-2.5">
      <n-tooltip v-for="item in navItems" :key="item.name" placement="right" :delay="400">
        <template #trigger>
          <button
            type="button"
            class="nav-item"
            :class="{ 'nav-item--active': current === item.name }"
            :aria-current="current === item.name ? 'page' : undefined"
            @click="select(item.name)">
            <n-icon :size="19" class="nav-icon shrink-0">
              <component :is="item.icon" />
            </n-icon>
            <span class="nav-label flex-1 text-left truncate">{{ item.label }}</span>
            <span v-if="item.name === 'downloaded' && runningCount > 0" class="nav-badge">
              {{ runningCount > 99 ? '99+' : runningCount }}
            </span>
            <span v-else class="nav-shortcut text-[11px]" style="color: var(--app-label-3)">{{ item.shortcut }}</span>
          </button>
        </template>
        {{ item.label }} <span class="opacity-60 ml-1">{{ item.shortcut }}</span>
      </n-tooltip>
    </div>

    <div class="mt-auto pt-3 px-2.5 pb-3" style="border-top: 0.5px solid var(--app-separator)">
      <n-tooltip placement="right" :delay="400">
        <template #trigger>
          <button type="button" class="nav-item" @click="emit('login')">
            <n-avatar
              v-if="store.userProfile !== undefined"
              round
              :size="22"
              class="nav-avatar shrink-0"
              :src="store.userProfile.photo"
              fallback-src="https://cdn-msp.18comic.vip/templates/frontend/airav/img/title-png/more-ms-jm.webp?v=2" />
            <n-icon v-else :size="19" class="nav-icon shrink-0">
              <PhUser />
            </n-icon>
            <span class="nav-label flex-1 text-left truncate">{{ store.userProfile?.username ?? '登录' }}</span>
          </button>
        </template>
        {{ store.userProfile?.username ?? '登录' }}
      </n-tooltip>

      <n-tooltip placement="right" :delay="400">
        <template #trigger>
          <button type="button" class="nav-item" @click="emit('logs')">
            <n-icon :size="19" class="nav-icon shrink-0">
              <PhClockCounterClockwise />
            </n-icon>
            <span class="nav-label flex-1 text-left truncate">日志</span>
          </button>
        </template>
        日志
      </n-tooltip>

      <n-tooltip placement="right" :delay="400">
        <template #trigger>
          <button type="button" class="nav-item" @click="emit('about')">
            <n-icon :size="19" class="nav-icon shrink-0">
              <PhInfo />
            </n-icon>
            <span class="nav-label flex-1 text-left truncate">关于</span>
          </button>
        </template>
        关于
      </n-tooltip>
    </div>
  </nav>
</template>

<style scoped>
/* macOS / iPadOS 侧边栏：导航层用半透明材质，内容层保持不透明 */
.sidebar {
  width: 208px;
  background: var(--app-sidebar);
  backdrop-filter: saturate(180%) blur(20px);
  -webkit-backdrop-filter: saturate(180%) blur(20px);
  border-right: 0.5px solid var(--app-separator);
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  height: 34px;
  padding: 0 10px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--app-label);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}

.nav-item:hover {
  background: var(--app-hover);
}

.nav-item:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: -2px;
}

.nav-item:active {
  background: var(--app-fill);
}

.nav-icon {
  color: var(--app-label-2);
  transition: color 0.14s ease;
}

.nav-item--active {
  background: var(--app-tint-soft);
}

.nav-item--active .nav-icon,
.nav-item--active .nav-label {
  color: var(--app-tint-text);
}

.nav-item--active .nav-icon {
  color: var(--app-tint);
}

.nav-badge {
  min-width: 18px;
  height: 18px;
  padding: 0 5px;
  border-radius: 999px;
  background: var(--app-red);
  color: #fff;
  font-size: 11px;
  font-weight: 600;
  line-height: 18px;
  text-align: center;
}

/* 窄窗口退化为图标栏（类似 macOS 侧边栏自动收起） */
@media (max-width: 1024px) {
  .sidebar {
    width: 64px;
  }

  .brand {
    justify-content: center;
    padding-left: 0;
    padding-right: 0;
  }

  .brand-text,
  .section-title,
  .nav-label,
  .nav-shortcut {
    display: none;
  }

  .nav-item {
    justify-content: center;
    padding: 0;
  }

  .nav-badge {
    position: absolute;
    top: -2px;
    right: -2px;
    min-width: 15px;
    height: 15px;
    font-size: 10px;
    line-height: 15px;
  }

  .nav-item {
    position: relative;
  }
}
</style>
