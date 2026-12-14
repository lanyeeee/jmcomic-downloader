<script setup lang="ts">
import { computed, ref } from 'vue'
import { NIcon, NTooltip } from 'naive-ui'
import { PhCaretLeft, PhCaretRight, PhDownloadSimple } from '@phosphor-icons/vue'
import ProgressesPane from '../panes/ProgressesPane/ProgressesPane.vue'
import { useStore } from '../store.ts'

const store = useStore()

const COLLAPSE_KEY = 'jmcomic-task-panel-collapsed'
// 只有在用户手动收起过的情况下才默认收起；窗口窄不再自动折叠，
// 否则一启动就看不到正在下载的章节
const collapsed = ref<boolean>(localStorage.getItem(COLLAPSE_KEY) === '1')

function toggle() {
  collapsed.value = !collapsed.value
  localStorage.setItem(COLLAPSE_KEY, collapsed.value ? '1' : '0')
}

const runningCount = computed(() => {
  let count = 0
  for (const progress of store.progresses.values()) {
    if (progress.state === 'Downloading' || progress.state === 'Pending') {
      count += 1
    }
  }
  return count
})

// 收起时也要能看到大致的下载进度，否则等于把状态藏起来了
const aggregatePercent = computed(() => {
  let downloaded = 0
  let total = 0
  for (const progress of store.progresses.values()) {
    if (progress.state !== 'Downloading' && progress.state !== 'Pending') {
      continue
    }
    downloaded += progress.downloadedImgCount
    total += progress.totalImgCount
  }
  if (total === 0) {
    return null
  }
  return Math.floor((downloaded / total) * 100)
})
</script>

<template>
  <!-- 收起态：一条窄条，保留任务图标与百分比 -->
  <div v-if="collapsed" class="task-rail w-11 shrink-0 h-full flex flex-col items-center py-2.5 gap-2">
    <n-tooltip placement="left" :delay="300">
      <template #trigger>
        <button type="button" class="panel-icon" aria-label="展开任务面板" @click="toggle">
          <n-icon :size="18">
            <PhCaretLeft />
          </n-icon>
        </button>
      </template>
      展开任务面板
    </n-tooltip>

    <n-tooltip placement="left" :delay="300">
      <template #trigger>
        <button type="button" class="panel-icon relative" aria-label="任务面板" @click="toggle">
          <n-icon :size="19">
            <PhDownloadSimple />
          </n-icon>
          <span v-if="runningCount > 0" class="count-badge">
            {{ runningCount > 99 ? '99+' : runningCount }}
          </span>
        </button>
      </template>
      {{ runningCount > 0 ? `${runningCount} 个任务进行中 · ${aggregatePercent ?? 0}%` : '暂无进行中的任务' }}
    </n-tooltip>

    <span v-if="aggregatePercent !== null" class="text-[11px] leading-none font-semibold tabular-nums" style="color: var(--app-tint-text)">
      {{ aggregatePercent }}%
    </span>
  </div>

  <!-- 展开态：导航层材质（半透明 + 模糊），内容保持不透明 -->
  <aside v-else class="task-panel w-[320px] shrink-0 h-full min-h-0 flex flex-col overflow-hidden">
    <div class="h-11 shrink-0 flex items-center gap-1.5 px-4 select-none" style="border-bottom: 0.5px solid var(--app-separator)">
      <span class="text-[15px] font-semibold tracking-tight" style="color: var(--app-label)">任务</span>
      <span v-if="runningCount > 0" class="text-[12px] tabular-nums" style="color: var(--app-label-2)">
        {{ runningCount }} 个进行中
      </span>
      <n-tooltip placement="left" :delay="300">
        <template #trigger>
          <button type="button" class="panel-icon ml-auto" aria-label="收起任务面板" @click="toggle">
            <n-icon :size="17">
              <PhCaretRight />
            </n-icon>
          </button>
        </template>
        收起任务面板
      </n-tooltip>
    </div>
    <div class="flex-1 min-h-0 overflow-hidden">
      <ProgressesPane />
    </div>
  </aside>
</template>

<style scoped>
.task-rail {
  background: var(--app-sidebar);
  backdrop-filter: saturate(180%) blur(20px);
  -webkit-backdrop-filter: saturate(180%) blur(20px);
  border-left: 0.5px solid var(--app-separator);
}

.task-panel {
  background: var(--app-bg);
  border-left: 0.5px solid var(--app-separator);
}

.panel-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--app-label-2);
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}

.panel-icon:hover {
  background: var(--app-hover);
  color: var(--app-label);
}

.count-badge {
  position: absolute;
  top: 1px;
  right: 1px;
  min-width: 16px;
  height: 16px;
  padding: 0 4px;
  border-radius: 999px;
  background: var(--app-red);
  color: #fff;
  font-size: 10px;
  font-weight: 600;
  line-height: 16px;
  text-align: center;
}
</style>
