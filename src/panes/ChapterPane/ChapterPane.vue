<script setup lang="ts">
import { ref, watch } from 'vue'
import { commands } from '../../bindings.ts'
import { useStore } from '../../store.ts'
import { PhFolderOpen } from '@phosphor-icons/vue'
import ComicCover from '../../components/ComicCover.vue'
import IconButton from '../../components/IconButton.vue'
import ChapterDownloadPanel from './components/ChapterDownloadPanel.vue'
import ChapterExportPanel from './components/ChapterExportPanel.vue'

export type ChapterPaneMode = 'download' | 'export'

const store = useStore()

const chapterPaneMode = ref<ChapterPaneMode>('download')

watch(
  () => store.pickedComic,
  () => {
    chapterPaneMode.value = 'download'
  },
)

async function reloadPickedComic() {
  if (store.pickedComic === undefined) {
    return
  }

  const result = await commands.getComic(store.pickedComic.id)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  store.pickedComic = result.data
}

async function showComicDownloadDirInFileManager() {
  if (store.pickedComic === undefined) {
    return
  }

  const comicDownloadDir = store.pickedComic.comicDownloadDir
  if (comicDownloadDir === undefined || comicDownloadDir === null) {
    console.error('comicDownloadDir的值为undefined或null')
    return
  }

  const result = await commands.showPathInFileManager(comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <div class="h-full flex flex-col box-border">
    <h1 class="ios-large-title">章节</h1>

    <div
      v-if="store.pickedComic === undefined"
      class="flex-1 flex items-center justify-center text-[15px] select-none"
      style="color: var(--app-label-2)">
      先选一本漫画：搜索、收藏夹、每周必看或本地库存
    </div>

    <template v-else>
      <!-- 漫画信息：inset grouped 卡片 -->
      <div class="mx-4 mb-2 ios-group shrink-0">
        <div class="flex gap-3 p-3">
          <ComicCover
            class="shrink-0"
            :comic-id="store.pickedComic.id"
            :download-dir="store.pickedComic.comicDownloadDir"
            :width="64"
            :alt="`${store.pickedComic.name} 封面`" />
          <div class="flex flex-col flex-1 min-w-0">
            <span class="font-semibold text-[17px] leading-[1.3] tracking-[-0.015em] line-clamp-2" style="color: var(--app-label)">
              {{ store.pickedComic.name }}
            </span>
            <span class="text-[13px] leading-[1.5] mt-0.5 truncate" style="color: var(--app-label-2)">
              {{ store.pickedComic.author }}
            </span>
            <span class="text-[12px] leading-[1.5] truncate" style="color: var(--app-label-3)">
              {{ store.pickedComic.tags }}
            </span>
            <IconButton
              v-if="store.pickedComic.isDownloaded"
              class="mt-1 -ml-1.5"
              title="打开下载目录"
              @click="showComicDownloadDirInFileManager">
              <PhFolderOpen :size="22" />
            </IconButton>
          </div>
        </div>
      </div>

      <ChapterDownloadPanel
        v-if="chapterPaneMode === 'download'"
        v-model:chapter-pane-mode="chapterPaneMode"
        :reload="reloadPickedComic" />
      <ChapterExportPanel v-else v-model:chapter-pane-mode="chapterPaneMode" :reload="reloadPickedComic" />
    </template>
  </div>
</template>
