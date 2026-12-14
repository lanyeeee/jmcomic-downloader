<script setup lang="tsx">
import { Comic, ComicRegion, commands } from '../../bindings.ts'
import { computed, nextTick, ref, watch, watchEffect, useTemplateRef } from 'vue'
import ComicCard, { ComicCardBadge } from '../../components/ComicCard.vue'
import IconButton from '../../components/IconButton.vue'
import { PhFilePdf, PhFileZip } from '@phosphor-icons/vue'
import { open } from '@tauri-apps/plugin-dialog'
import { PhFolderOpen } from '@phosphor-icons/vue'
import { useStore } from '../../store.ts'
import {
  DropdownOption,
  NButton,
  NDropdown,
  NIcon,
  NInput,
  NInputGroup,
  NInputGroupLabel,
  NPagination,
  NRadioButton,
  NRadioGroup,
  NSelect,
  SelectProps,
  useDialog,
} from 'naive-ui'
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { PhChecks, PhCheck, PhX, PhMagnifyingGlass } from '@phosphor-icons/vue'
import UpdateDownloadedComicsButton from './components/UpdateDownloadedComicsButton.vue'

const store = useStore()
const dialog = useDialog()

const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.downloaded-pane-selection-container',
}
const selectedIds = ref<Set<number>>(new Set())
const checkedIds = ref<Set<number>>(new Set())
const { dropdownX, dropdownY, dropdownShowing, dropdownOptions, showDropdown } = useDropdown()
const selectionAreaRef = useTemplateRef('selectionAreaRef')

const PAGE_SIZE = 20
// 当前页码
const currentPage = ref<number>(1)
// 搜索关键词，匹配标题、作者、标签、作品、角色和ID
const keyword = ref<string>('')
// 导出状态筛选
type ExportFilter = 'all' | 'exported' | 'unexported' | 'cbz' | 'pdf' | 'missing' | 'partial'
const exportFilter = ref<ExportFilter>('all')
const exportFilterOptions: SelectProps['options'] = [
  { label: '全部', value: 'all' },
  { label: '已导出', value: 'exported' },
  { label: '未导出', value: 'unexported' },
  { label: '已导出 CBZ', value: 'cbz' },
  { label: '已导出 PDF', value: 'pdf' },
  { label: '本地已移走', value: 'missing' },
  { label: '本地缺章', value: 'partial' },
]

// 本地文件已被移走的本数
const missingCount = computed<number>(() => store.downloadedComics.filter((comic) => comic.localState === 'missing').length)

function matchKeyword(comic: Comic, lowerCaseKeyword: string): boolean {
  if (lowerCaseKeyword === '') {
    return true
  }

  if (String(comic.id).includes(lowerCaseKeyword)) {
    return true
  }

  const fields: string[] = [comic.name, ...comic.author, ...comic.tags, ...comic.works, ...comic.actors]

  return fields.some((field) => field.toLowerCase().includes(lowerCaseKeyword))
}

function matchExportFilter(comic: Comic): boolean {
  if (exportFilter.value === 'all') {
    return true
  }

  if (exportFilter.value === 'missing') {
    return comic.localState === 'missing'
  }
  if (exportFilter.value === 'partial') {
    return comic.localState === 'partial'
  }

  const status = comic.exportStatus
  if (status === undefined || status === null || status.downloadedChapters <= 0) {
    return exportFilter.value === 'unexported'
  }

  const { downloadedChapters: total, pdfExportedChapters: pdf, cbzExportedChapters: cbz } = status

  switch (exportFilter.value) {
    case 'exported':
      return pdf > 0 || cbz > 0
    case 'unexported':
      return pdf === 0 && cbz === 0
    case 'cbz':
      return cbz > 0
    case 'pdf':
      return pdf > 0
    default:
      return total > 0
  }
}

// 漫画种类分区
const REGION_ORDER: Record<ComicRegion, number> = { japanese: 0, korean: 1, american: 2, other: 3 }
const regionFilter = ref<'all' | ComicRegion>('all')

// 各分区的数量，用于分区按钮上的角标
const regionCounts = computed<Record<ComicRegion, number>>(() => {
  const counts: Record<ComicRegion, number> = { japanese: 0, korean: 0, american: 0, other: 0 }
  for (const comic of store.downloadedComics) {
    counts[comic.region ?? 'other'] += 1
  }
  return counts
})

const regionOptions = computed(() => [
  { label: '全部', value: 'all' as const, count: store.downloadedComics.length },
  { label: '日漫', value: 'japanese' as const, count: regionCounts.value.japanese },
  { label: '韩漫', value: 'korean' as const, count: regionCounts.value.korean },
  { label: '美漫', value: 'american' as const, count: regionCounts.value.american },
  { label: '其他', value: 'other' as const, count: regionCounts.value.other },
])

function matchRegion(comic: Comic): boolean {
  if (regionFilter.value === 'all') {
    return true
  }
  return (comic.region ?? 'other') === regionFilter.value
}

// 搜索、分区和导出状态筛选后的漫画
const filteredComics = computed<Comic[]>(() => {
  const lowerCaseKeyword = keyword.value.trim().toLowerCase()
  const filtered = store.downloadedComics.filter(
    (comic) => matchKeyword(comic, lowerCaseKeyword) && matchExportFilter(comic) && matchRegion(comic),
  )

  if (regionFilter.value !== 'all') {
    return filtered
  }

  // 全部视图下按分区排一下，让同类的排在一起；sort 是稳定的，区内仍按更新时间倒序
  return [...filtered].sort((a, b) => REGION_ORDER[a.region ?? 'other'] - REGION_ORDER[b.region ?? 'other'])
})
// 总页数
const pageCount = computed<number>(() => {
  if (filteredComics.value.length === 0) {
    return 1
  }
  return Math.ceil(filteredComics.value.length / PAGE_SIZE)
})
// 当前页的漫画
const currentPageComics = computed<Comic[]>(() => {
  const start = (currentPage.value - 1) * PAGE_SIZE
  const end = start + PAGE_SIZE
  return filteredComics.value.slice(start, end)
})

// 搜索条件变化时回到第一页并清空选择
watch([keyword, exportFilter, regionFilter], () => {
  currentPage.value = 1
  selectedIds.value.clear()
  checkedIds.value.clear()
  selectionAreaRef.value?.selection?.clearSelection()
})
// 确保当前页码不超过总页数
watchEffect(() => {
  if (currentPage.value > pageCount.value) {
    currentPage.value = pageCount.value
  }
})

watch(currentPage, () => {
  selectedIds.value.clear()
  checkedIds.value.clear()
  selectionAreaRef.value?.selection?.clearSelection()
  selectionAreaRef.value?.$el.scrollTo({ top: 0, behavior: 'instant' })
})

// 监听标签页变化，更新下载的漫画列表
watch(
  () => store.currentTabName,
  async () => {
    if (store.currentTabName !== 'downloaded') {
      return
    }

    await store.reloadDownloadedComics()
  },
  { immediate: true },
)

async function selectExportDir() {
  if (store.config === undefined) {
    return
  }

  const selectedDirPath = await open({ directory: true })
  if (selectedDirPath === null) {
    return
  }

  store.config.exportDir = selectedDirPath
}

async function showExportDirInFileManager() {
  if (store.config === undefined) {
    return
  }
  const result = await commands.showPathInFileManager(store.config.exportDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

function extractIds(elements: Element[]): number[] {
  return elements
    .map((element) => element.getAttribute('data-key'))
    .filter(Boolean)
    .map(Number)
}

function updateSelectedIds({
  store: {
    changed: { added, removed },
  },
}: SelectionEvent) {
  extractIds(added).forEach((id) => selectedIds.value.add(id))
  extractIds(removed).forEach((id) => selectedIds.value.delete(id))
}

function unselectAll({ event, selection }: SelectionEvent) {
  if (!event?.ctrlKey && !event?.metaKey) {
    selection.clearSelection()
    selectedIds.value.clear()
  }
}

function handleCheckboxClick(comic: Comic) {
  if (checkedIds.value.has(comic.id)) {
    checkedIds.value.delete(comic.id)
  } else {
    checkedIds.value.add(comic.id)
  }
}

function handleContextMenu(comic: Comic) {
  if (selectedIds.value.has(comic.id)) {
    return
  }

  selectedIds.value.clear()
  selectedIds.value.add(comic.id)
}

async function exportCbz() {
  if (checkedIds.value.size === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  const comics = filteredComics.value.filter((comic) => checkedIds.value.has(comic.id))
  for (const comic of comics) {
    const result = await commands.exportCbz(comic)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
  }
  // 导出完成后刷新库存，让导出状态标签跟着更新
  await store.reloadDownloadedComics()
}

async function exportPdf() {
  if (checkedIds.value.size === 0) {
    return
  }

  store.progressesPaneTabName = 'export'
  const comics = filteredComics.value.filter((comic) => checkedIds.value.has(comic.id))
  for (const comic of comics) {
    const result = await commands.exportPdf(comic)
    if (result.status === 'error') {
      console.error(result.error)
      return
    }
  }
  // 导出完成后刷新库存，让导出状态标签跟着更新
  await store.reloadDownloadedComics()
}

function badgesOf(comic: Comic): ComicCardBadge[] {
  const badges: ComicCardBadge[] = []

  if (comic.region === 'japanese') {
    badges.push({ text: '日漫', type: 'info' })
  } else if (comic.region === 'korean') {
    badges.push({ text: '韩漫', type: 'primary' })
  } else if (comic.region === 'american') {
    badges.push({ text: '美漫', type: 'default' })
  } else {
    badges.push({ text: '其他', type: 'default' })
  }

  const status = comic.exportStatus
  if (status !== undefined && status !== null && status.downloadedChapters > 0) {
    const total = status.downloadedChapters
    if (status.cbzExportedChapters > 0) {
      badges.push(
        status.cbzExportedChapters >= total
          ? { text: 'CBZ 已导出', type: 'success' }
          : { text: `CBZ ${status.cbzExportedChapters}/${total}`, type: 'warning' },
      )
    }
    if (status.pdfExportedChapters > 0) {
      badges.push(
        status.pdfExportedChapters >= total
          ? { text: 'PDF 已导出', type: 'success' }
          : { text: `PDF ${status.pdfExportedChapters}/${total}`, type: 'warning' },
      )
    }
    if (status.cbzExportedChapters === 0 && status.pdfExportedChapters === 0) {
      badges.push({ text: '未导出', type: 'default' })
    }
  }

  if (comic.localState === 'missing') {
    badges.push({ text: '本地已移走', type: 'error' })
  } else if (comic.localState === 'partial') {
    badges.push({ text: `缺 ${comic.missingChapters ?? 0} 章`, type: 'warning' })
  }

  return badges
}

async function showComicDownloadDirInFileManager(comic: Comic) {
  if (comic.comicDownloadDir === undefined || comic.comicDownloadDir === null) {
    return
  }
  const result = await commands.showPathInFileManager(comic.comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function exportOneCbz(comic: Comic) {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportCbz(comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  await store.reloadDownloadedComics()
}

async function exportOnePdf(comic: Comic) {
  store.progressesPaneTabName = 'export'
  const result = await commands.exportPdf(comic)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  await store.reloadDownloadedComics()
}

function clearChecked() {
  checkedIds.value.clear()
}

async function cleanMissingComics() {
  const ids = store.downloadedComics.filter((comic) => comic.localState === 'missing').map((comic) => comic.id)
  if (ids.length === 0) {
    return
  }

  dialog.warning({
    title: '清理已移走的条目',
    content: `将从库存索引中移除 ${ids.length} 本漫画的记录，不会删除磁盘上的任何文件。之后如果再把文件放回来，点「更新库存」会重新登记。`,
    positiveText: '清理',
    negativeText: '取消',
    onPositiveClick: async () => {
      const result = await commands.removeComicsFromIndex(ids)
      if (result.status === 'error') {
        console.error(result.error)
        return
      }
      await store.reloadDownloadedComics()
    },
  })
}

function useDropdown() {
  const dropdownX = ref<number>(0)
  const dropdownY = ref<number>(0)
  const dropdownShowing = ref<boolean>(false)
  const dropdownOptions: DropdownOption[] = [
    {
      label: '勾选',
      key: 'check',
      icon: () => (
        <NIcon size="20">
          <PhCheck />
        </NIcon>
      ),
      props: {
        onClick: () => {
          selectedIds.value.forEach((id) => checkedIds.value.add(id))
          dropdownShowing.value = false
        },
      },
    },
    {
      label: '取消勾选',
      key: 'uncheck',
      icon: () => (
        <NIcon size="20">
          <PhX />
        </NIcon>
      ),
      props: {
        onClick: () => {
          selectedIds.value.forEach((id) => checkedIds.value.delete(id))
          dropdownShowing.value = false
        },
      },
    },
    {
      label: '全选',
      key: 'select-all',
      icon: () => (
        <NIcon size="20">
          <PhChecks />
        </NIcon>
      ),
      props: {
        onClick: () => {
          currentPageComics.value.forEach((comic) => selectedIds.value.add(comic.id))
          dropdownShowing.value = false
        },
      },
    },
  ]

  async function showDropdown(e: MouseEvent) {
    dropdownShowing.value = false
    await nextTick()
    dropdownShowing.value = true
    dropdownX.value = e.clientX
    dropdownY.value = e.clientY
  }

  return {
    dropdownX,
    dropdownY,
    dropdownShowing,
    dropdownOptions,
    showDropdown,
  }
}
</script>

<template>
  <div v-if="store.config !== undefined" class="h-full flex flex-col">
    <h1 class="ios-large-title">本地库存</h1>

    <div class="flex flex-wrap gap-2 box-border px-4 pb-2">
      <n-input-group class="min-w-0 flex-1 basis-56">
        <n-input-group-label size="small">导出目录</n-input-group-label>
        <n-input v-model:value="store.config.exportDir" size="small" readonly @click="selectExportDir" />
        <n-button class="w-10" size="small" aria-label="在访达中打开导出目录" @click="showExportDirInFileManager">
          <template #icon>
            <n-icon size="18">
              <PhFolderOpen />
            </n-icon>
          </template>
        </n-button>
      </n-input-group>
      <update-downloaded-comics-button />
    </div>

    <div class="flex gap-2 items-center box-border px-4 pb-2 select-none overflow-x-auto">
      <n-radio-group v-model:value="regionFilter" size="small">
        <n-radio-button v-for="option in regionOptions" :key="option.value" :value="option.value">
          {{ option.label }}
          <span class="ml-1 tabular-nums" style="color: var(--app-label-3)">{{ option.count }}</span>
        </n-radio-button>
      </n-radio-group>
    </div>

    <div class="flex flex-wrap gap-2 items-center box-border px-4 pb-2 select-none">
      <n-input class="min-w-0 flex-1 basis-48" v-model:value="keyword" size="small" clearable placeholder="搜索本地库存：标题 / 作者 / 标签 / ID">
        <template #prefix>
          <n-icon size="17" style="color: var(--app-label-3)">
            <PhMagnifyingGlass />
          </n-icon>
        </template>
      </n-input>
      <n-select
        class="w-36 shrink-0"
        size="small"
        v-model:value="exportFilter"
        :options="exportFilterOptions"
        :show-checkmark="false" />
      <span class="text-[13px] whitespace-nowrap shrink-0 tabular-nums" style="color: var(--app-label-2)">
        共 {{ store.downloadedComics.length }} 本 · 当前 {{ filteredComics.length }} 本
      </span>
      <n-button
        v-if="missingCount > 0"
        class="shrink-0"
        size="small"
        type="warning"
        tertiary
        @click="cleanMissingComics">
        清理已移走 {{ missingCount }}
      </n-button>
    </div>

    <div class="px-4 pb-2 select-none text-[12px] leading-[1.5]" style="color: var(--app-label-3)">
      左键拖动框选，右键打开菜单；勾选后底部出现批量操作条
    </div>

    <SelectionArea ref="selectionAreaRef" :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />

    <div
      class="flex-1 min-h-0 overflow-auto box-border px-4 pb-2 downloaded-pane-selection-container"
      @contextmenu="showDropdown">
      <div
        v-if="filteredComics.length === 0"
        class="h-full flex items-center justify-center text-[15px] select-none"
        style="color: var(--app-label-2)">
        {{
          store.downloadedComicsLoading && store.downloadedComics.length === 0
            ? '正在扫描本地库存…'
            : '没有匹配的本地库存'
        }}
      </div>
      <div v-else class="ios-group">
        <ComicCard
          v-for="comic in currentPageComics"
          :key="comic.id"
          :data-key="comic.id"
          :class="['selectable', selectedIds.has(comic.id) ? 'selected' : '']"
          :comic-id="comic.id"
          :comic-title="comic.name"
          :comic-author="comic.author.join(', ')"
          :comic-downloaded="true"
          :comic-download-dir="comic.comicDownloadDir ?? null"
          :comic="comic"
          :badges="badgesOf(comic)"
          selectable
          :checked="checkedIds.has(comic.id)"
          @check="handleCheckboxClick(comic)"
          @contextmenu="handleContextMenu(comic)">
          <template #actions>
            <IconButton
              v-if="comic.localState !== 'missing'"
              title="打开下载目录"
              @click="showComicDownloadDirInFileManager(comic)">
              <PhFolderOpen :size="22" />
            </IconButton>
            <IconButton class="ml-auto" title="导出 cbz" @click="exportOneCbz(comic)">
              <PhFileZip :size="22" />
            </IconButton>
            <IconButton title="导出 pdf" @click="exportOnePdf(comic)">
              <PhFilePdf :size="22" />
            </IconButton>
          </template>
        </ComicCard>
      </div>
    </div>

    <div
      v-if="checkedIds.size > 0"
      class="mx-4 mb-2 px-3.5 py-2 rounded-[12px] flex items-center gap-2 select-none"
      style="background: var(--app-card); box-shadow: var(--app-shadow-lg)">
      <span class="text-[14px] font-medium tabular-nums">已选 {{ checkedIds.size }} 项</span>
      <n-button class="ml-auto" size="small" type="primary" @click="exportCbz">导出 CBZ</n-button>
      <n-button size="small" type="primary" @click="exportPdf">导出 PDF</n-button>
      <n-button size="small" quaternary @click="clearChecked">取消</n-button>
    </div>

    <n-pagination
      v-if="pageCount > 0"
      class="box-border px-4 py-2.5 mt-auto"
      :page-count="pageCount"
      :page="currentPage"
      @update:page="currentPage = $event" />

    <n-dropdown
      placement="bottom-start"
      trigger="manual"
      :x="dropdownX"
      :y="dropdownY"
      :options="dropdownOptions"
      :show="dropdownShowing"
      :on-clickoutside="() => (dropdownShowing = false)" />
  </div>
</template>

<style scoped>
.downloaded-pane-selection-container {
  @apply select-none overflow-auto;
}

/* 选中态由全局 .selected 提供：tint 浅底 + 描边 */
.downloaded-pane-selection-container .selected {
  background: var(--app-tint-soft) !important;
  box-shadow: 0 0 0 1.5px var(--app-tint) !important;
}
</style>
