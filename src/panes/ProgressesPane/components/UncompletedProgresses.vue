<script setup lang="tsx">
import { ProgressData } from '../../../types.ts'
import { ref, watchEffect, computed, nextTick, useTemplateRef, defineComponent, PropType } from 'vue'
import { PartialSelectionOptions, SelectionArea, SelectionEvent } from '@viselect/vue'
import { commands } from '../../../bindings.ts'
import { DropdownOption, NButton, NDropdown, NIcon, NProgress, ProgressProps } from 'naive-ui'
import { useStore } from '../../../store.ts'
import {
  PhPause,
  PhChecks,
  PhTrash,
  PhCaretRight,
  PhCloudArrowDown,
  PhClock,
  PhWarningCircle,
} from '@phosphor-icons/vue'

const store = useStore()

const selectionOptions: PartialSelectionOptions = {
  selectables: '.selectable',
  features: { deselectOnBlur: true },
  boundaries: '.uncompleted-progresses-selection-container',
}
const selectionAreaRef = useTemplateRef('selectionAreaRef')
const selectedIds = ref<Set<number>>(new Set())
const selectableRefs = useTemplateRef('selectableRefs')

const uncompletedProgresses = computed<[number, ProgressData][]>(() =>
  Array.from(store.progresses.entries())
    .filter(([, { state }]) => state !== 'Completed')
    .sort((a, b) => b[1].totalImgCount - a[1].totalImgCount),
)

type GroupKey = 'failed' | 'downloading' | 'pending' | 'paused'

const groupDefs: { key: GroupKey; label: string; state: string }[] = [
  { key: 'failed', label: '失败', state: 'Failed' },
  { key: 'downloading', label: '下载中', state: 'Downloading' },
  { key: 'pending', label: '排队中', state: 'Pending' },
  { key: 'paused', label: '已暂停', state: 'Paused' },
]

// 按状态分组，失败的一组排在最前面，方便直接重试
const groupedProgresses = computed(() =>
  groupDefs.map((def) => ({
    ...def,
    items: uncompletedProgresses.value.filter(([, progress]) => progress.state === def.state),
  })),
)

async function retryGroup(items: [number, ProgressData][]) {
  for (const [chapterId, progress] of items) {
    const result = await commands.createDownloadTask(progress.comic, chapterId)
    if (result.status === 'error') {
      console.error(result.error)
    }
  }
}

watchEffect(() => {
  // 只保留未完成的章节id
  const uncompletedIds = new Set(uncompletedProgresses.value.map(([chapterId]) => chapterId))
  for (const id of selectedIds.value) {
    if (!uncompletedIds.has(id)) {
      selectedIds.value.delete(id)
    }
  }
})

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

const dropdownX = ref<number>(0)
const dropdownY = ref<number>(0)
const dropdownShowing = ref<boolean>(false)
const dropdownOptions: DropdownOption[] = [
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
        if (selectionAreaRef.value === undefined || selectableRefs.value === null) {
          dropdownShowing.value = false
          return
        }
        const selection = selectionAreaRef.value?.selection
        if (selection === undefined) {
          dropdownShowing.value = false
          return
        }
        selection.select(selectableRefs.value.map((ref) => ref?.$el))
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '继续',
    key: 'resume',
    icon: () => (
      <NIcon size="20">
        <PhCaretRight />
      </NIcon>
    ),
    props: {
      onClick: () => {
        selectedIds.value.forEach(async (chapterId) => {
          const result = await commands.resumeDownloadTask(chapterId)
          if (result.status === 'error') {
            console.error(result.error)
          }
        })
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '暂停',
    key: 'pause',
    icon: () => (
      <NIcon size="20">
        <PhPause />
      </NIcon>
    ),
    props: {
      onClick: () => {
        selectedIds.value.forEach(async (chapterId) => {
          const progressData = store.progresses.get(chapterId)
          if (progressData === undefined) {
            return
          }
          const { state } = progressData
          if (state === 'Completed' || state === 'Failed') {
            return
          }

          const result = await commands.pauseDownloadTask(chapterId)
          if (result.status === 'error') {
            console.error(result.error)
          }
        })
        dropdownShowing.value = false
      },
    },
  },
  {
    label: '删除',
    key: 'cancel',
    icon: () => (
      <NIcon size="20">
        <PhTrash />
      </NIcon>
    ),
    props: {
      onClick: () => {
        selectedIds.value.forEach(async (chapterId) => {
          const result = await commands.deleteDownloadTask(chapterId)
          if (result.status === 'error') {
            console.error(result.error)
          }
        })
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

const UncompletedProgress = defineComponent({
  name: 'UncompletedProgress',
  props: {
    p: {
      type: Object as PropType<ProgressData>,
      required: true,
    },
  },
  setup(props) {
    async function onDoubleClick() {
      const chapterId = props.p.chapterInfo.chapterId
      if (props.p.state === 'Downloading' || props.p.state === 'Pending') {
        const result = await commands.pauseDownloadTask(chapterId)
        if (result.status === 'error') {
          console.error(result.error)
        }
      } else if (props.p.state === 'Paused') {
        const result = await commands.resumeDownloadTask(chapterId)
        if (result.status === 'error') {
          console.error(result.error)
        }
      } else {
        const progressData = store.progresses.get(chapterId)
        if (progressData === undefined) {
          return
        }
        const { comic } = progressData
        const result = await commands.createDownloadTask(comic, chapterId)
        if (result.status === 'error') {
          console.error(result.error)
        }
      }
    }

    function onContextMenu() {
      const chapterId = props.p.chapterInfo.chapterId
      if (selectedIds.value.has(chapterId)) {
        return
      }
      selectedIds.value.clear()
      selectedIds.value.add(chapterId)
    }

    const progressStatus = computed<ProgressProps['status']>(() => {
      if (props.p.state === 'Completed') {
        return 'success'
      } else if (props.p.state === 'Paused') {
        return 'warning'
      } else if (props.p.state === 'Failed') {
        return 'error'
      } else {
        return 'default'
      }
    })

    const colorClass = computed<string>(() => {
      if (props.p.state === 'Downloading') {
        return 'text-blue-500'
      } else if (props.p.state === 'Pending') {
        return 'text-gray-500'
      } else if (props.p.state === 'Paused') {
        return 'text-yellow-500'
      } else if (props.p.state === 'Failed') {
        return 'text-red-500'
      } else if (props.p.state === 'Completed') {
        return 'text-green-500'
      }

      return ''
    })

    const ProgressContent = () => {
      if (Number.isNaN(props.p.percentage)) {
        return <div class="ml-auto">{props.p.indicator}</div>
      }

      return (
        <NProgress
          class={colorClass.value}
          status={progressStatus.value}
          percentage={props.p.percentage}
          processing={props.p.state === 'Downloading'}>
          {props.p.indicator}
        </NProgress>
      )
    }

    return () => (
      <div
        class={[
          'selectable p-3 mb-2 rounded-[12px] bg-[var(--app-card)]',
          selectedIds.value.has(props.p.chapterInfo.chapterId) ? 'selected' : 'hover:bg-[var(--app-hover)]',
        ]}
        onDblclick={onDoubleClick}
        onContextmenu={onContextMenu}>
        <div class="grid grid-cols-[1fr_1fr]">
          <div class="text-ellipsis whitespace-nowrap overflow-hidden" title={props.p.comic.name}>
            {props.p.comic.name}
          </div>
          <div class="text-ellipsis whitespace-nowrap overflow-hidden" title={props.p.chapterInfo.chapterTitle}>
            {props.p.chapterInfo.chapterTitle}
          </div>
        </div>
        <div class={`flex items-center mt-1 ${colorClass.value}`}>
          <NIcon class={[colorClass.value, 'mr-2']} size={20}>
            {props.p.state === 'Downloading' && <PhCloudArrowDown />}
            {props.p.state === 'Pending' && <PhClock />}
            {props.p.state === 'Paused' && <PhPause />}
            {props.p.state === 'Failed' && <PhWarningCircle />}
          </NIcon>
          <ProgressContent />
        </div>
      </div>
    )
  },
})
</script>

<template>
  <div class="uncompleted-progresses-selection-container h-full flex flex-col px-2" @contextmenu="showDropdown">
    <SelectionArea ref="selectionAreaRef" :options="selectionOptions" @move="updateSelectedIds" @start="unselectAll" />
    <span class="ml-auto select-none">左键拖动进行框选，右键打开菜单，双击暂停/继续</span>
    <div v-if="uncompletedProgresses.length === 0" class="flex-1 flex items-center justify-center text-[15px]" style="color: var(--app-label-2)">
      暂无进行中的任务
    </div>
    <div class="h-full select-none">
      <template v-for="group in groupedProgresses" :key="group.key">
        <div
          v-if="group.items.length > 0"
          class="flex items-center gap-2 px-1 pt-2 pb-1 sticky top-0 z-1" style="background: var(--app-bg)">
          <span class="text-sm font-medium">{{ group.label }}</span>
          <span class="text-xs tabular-nums" style="color: var(--app-label-3)">{{ group.items.length }}</span>
          <n-button
            v-if="group.key === 'failed'"
            class="ml-auto"
            size="tiny"
            type="primary"
            tertiary
            @click="retryGroup(group.items)">
            全部重试
          </n-button>
        </div>
        <UncompletedProgress
          v-for="[chapterId, p] in group.items"
          :key="chapterId"
          ref="selectableRefs"
          :data-key="chapterId"
          :p="p" />
      </template>
    </div>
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
.uncompleted-progresses-selection-container {
  @apply select-none overflow-auto;
}

.uncompleted-progresses-selection-container .selected {
  @apply bg-[rgb(204,232,255)];
}

:global(.selection-area) {
  @apply bg-[rgba(46,115,252,0.5)];
}
</style>
