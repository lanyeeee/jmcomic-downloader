<script setup lang="tsx">
import { onMounted, onUnmounted, ref, watch } from 'vue'
import { commands } from './bindings.ts'
import { useMessage } from 'naive-ui'
import LoginDialog from './dialogs/LoginDialog.vue'
import SearchPane from './panes/SearchPane.vue'
import ChapterPane from './panes/ChapterPane/ChapterPane.vue'
import FavoritePane from './panes/FavoritePane.vue'
import AboutDialog from './dialogs/AboutDialog.vue'
import DownloadedPane from './panes/DownloadedPane/DownloadedPane.vue'
import { useStore } from './store.ts'
import LogDialog from './dialogs/LogDialog.vue'
import WeeklyPane from './panes/WeeklyPane.vue'
import AppRail from './components/AppRail.vue'
import TaskPanel from './components/TaskPanel.vue'
import { CurrentTabName } from './types.ts'

const store = useStore()

const message = useMessage()

const loginDialogShowing = ref<boolean>(false)
const aboutDialogShowing = ref<boolean>(false)
const logViewerShowing = ref<boolean>(false)

const TAB_ORDER: CurrentTabName[] = ['search', 'favorite', 'weekly', 'downloaded', 'chapter']

watch(
  () => store.config,
  async () => {
    if (store.config === undefined) {
      return
    }

    const result = await commands.saveConfig(store.config)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    message.success('保存配置成功')
  },
  { deep: true },
)

// 全局快捷键：⌘/Ctrl+1..5 切页，⌘/Ctrl+F 聚焦当前页搜索框，Esc 取消焦点
function handleKeydown(event: KeyboardEvent) {
  const withModifier = event.metaKey || event.ctrlKey

  if (!withModifier) {
    if (event.key === 'Escape') {
      ;(document.activeElement as HTMLElement | null)?.blur()
    }
    return
  }

  const tabIndex = ['1', '2', '3', '4', '5'].indexOf(event.key)
  if (tabIndex >= 0) {
    event.preventDefault()
    store.currentTabName = TAB_ORDER[tabIndex]
    return
  }

  if (event.key.toLowerCase() === 'f') {
    event.preventDefault()
    const input = document.querySelector<HTMLInputElement>('.pane-active input')
    input?.focus()
    input?.select()
  }
}

// 记住上次停留的页面（章节页依赖已选中的漫画，不参与恢复）
const LAST_TAB_KEY = 'jmcomic-last-tab'
watch(
  () => store.currentTabName,
  (tabName) => {
    localStorage.setItem(LAST_TAB_KEY, tabName)
  },
)

onMounted(async () => {
  const lastTab = localStorage.getItem(LAST_TAB_KEY) as CurrentTabName | null
  if (lastTab !== null && lastTab !== 'chapter' && TAB_ORDER.includes(lastTab)) {
    store.currentTabName = lastTab
  }

  // 屏蔽浏览器右键菜单
  document.oncontextmenu = (event) => {
    event.preventDefault()
  }
  window.addEventListener('keydown', handleKeydown)

  // 获取配置
  store.config = await commands.getConfig()
  // 如果username和password不为空，尝试登录
  if (store.config.username !== '' && store.config.password !== '') {
    const result = await commands.login(store.config.username, store.config.password)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
    store.userProfile = result.data
    message.success('自动登录成功')
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <div v-if="store.config !== undefined" class="h-screen flex overflow-hidden">
    <AppRail
      v-model:current="store.currentTabName"
      @login="loginDialogShowing = true"
      @logs="logViewerShowing = true"
      @about="aboutDialogShowing = true" />

    <div class="flex-1 min-w-0 h-full flex flex-col overflow-hidden">
      <div
        v-show="store.currentTabName === 'search'"
        class="pane h-full"
        :class="{ 'pane-active': store.currentTabName === 'search' }">
        <SearchPane />
      </div>
      <div
        v-show="store.currentTabName === 'favorite'"
        class="pane h-full"
        :class="{ 'pane-active': store.currentTabName === 'favorite' }">
        <FavoritePane />
      </div>
      <div
        v-show="store.currentTabName === 'weekly'"
        class="pane h-full"
        :class="{ 'pane-active': store.currentTabName === 'weekly' }">
        <WeeklyPane />
      </div>
      <div
        v-show="store.currentTabName === 'downloaded'"
        class="pane h-full"
        :class="{ 'pane-active': store.currentTabName === 'downloaded' }">
        <DownloadedPane />
      </div>
      <div
        v-show="store.currentTabName === 'chapter'"
        class="pane h-full"
        :class="{ 'pane-active': store.currentTabName === 'chapter' }">
        <ChapterPane />
      </div>
    </div>

    <TaskPanel />

    <LoginDialog v-model:showing="loginDialogShowing" />
    <AboutDialog v-model:showing="aboutDialogShowing" />
    <LogDialog v-model:showing="logViewerShowing" />
  </div>
</template>

<style scoped>
:global(.n-notification-main__header) {
  @apply break-words;
}

:global(.n-tabs-pane-wrapper) {
  @apply h-full;
}

:deep(.n-tabs-nav) {
  @apply px-2;
}
</style>
