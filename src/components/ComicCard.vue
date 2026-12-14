<script setup lang="ts">
import { NTag } from 'naive-ui'
import { CategoryRespData, CategorySubRespData, Comic, commands } from '../bindings.ts'
import { useStore } from '../store.ts'
import ComicCover from './ComicCover.vue'
import IconButton from './IconButton.vue'
import { PhDownloadSimple, PhFolderOpen } from '@phosphor-icons/vue'

export type ComicCardBadge = {
  text: string
  type?: 'default' | 'primary' | 'success' | 'warning' | 'error' | 'info'
}

const store = useStore()

const props = withDefaults(
  defineProps<{
    comicId: number
    comicTitle: string
    comicAuthor: string
    comicCategory?: CategoryRespData | null
    comicCategorySub?: CategorySubRespData | null
    comicDownloaded?: boolean
    comicDownloadDir?: string | null
    /** 库存页直接传整本漫画，避免再发一次请求 */
    comic?: Comic | null
    badges?: ComicCardBadge[]
    selectable?: boolean
    checked?: boolean
  }>(),
  {
    comicCategory: null,
    comicCategorySub: null,
    comicDownloaded: false,
    comicDownloadDir: null,
    comic: null,
    badges: () => [],
    selectable: false,
    checked: false,
  },
)

const emit = defineEmits<{
  (e: 'check'): void
  (e: 'contextmenu'): void
}>()

async function pickComic() {
  // 库存页传了整本漫画，直接用，省一次接口请求
  if (props.comic !== null && props.comic !== undefined) {
    store.pickedComic = props.comic
    store.currentTabName = 'chapter'
    return
  }

  const result = await commands.getComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.pickedComic = result.data
  store.currentTabName = 'chapter'
}

async function downloadComic() {
  const result = await commands.downloadComic(props.comicId)
  if (result.status === 'error') {
    console.error(result.error)
  }
}

async function showComicDownloadDirInFileManager() {
  if (props.comicDownloadDir === null || props.comicDownloadDir === undefined) {
    return
  }
  const result = await commands.showPathInFileManager(props.comicDownloadDir)
  if (result.status === 'error') {
    console.error(result.error)
  }
}
</script>

<template>
  <div
    class="comic-card ios-row"
    :class="{ 'comic-card--missing': comic?.localState === 'missing' }"
    @contextmenu="emit('contextmenu')">
    <div class="flex relative gap-3 p-3">
      <label v-if="selectable" class="check-hit" @click.stop>
        <input
          type="checkbox"
          class="w-4 h-4 cursor-pointer"
          :checked="checked"
          :aria-label="`选择 ${comicTitle}`"
          @change="emit('check')" />
      </label>

      <button
        type="button"
        class="cover-btn shrink-0"
        :aria-label="`查看《${comicTitle}》章节`"
        @click="pickComic">
        <ComicCover :comic-id="comicId" :download-dir="comicDownloadDir" :alt="`${comicTitle} 封面`" />
      </button>

      <div class="flex flex-col flex-1 min-w-0">
        <div class="min-w-0">
          <button type="button" class="title-btn" @click="pickComic">{{ comicTitle }}</button>
          <div class="meta meta-author text-ellipsis overflow-hidden whitespace-nowrap">
            {{ comicAuthor || '未知作者' }}
          </div>
          <div
            v-if="comicCategory !== null || comicCategorySub !== null"
            class="meta text-ellipsis overflow-hidden whitespace-nowrap">
            {{ comicCategory?.title }} {{ comicCategorySub?.title }}
          </div>

          <div v-if="badges.length > 0" class="flex flex-wrap gap-1 mt-1.5">
            <n-tag
              v-for="badge in badges"
              :key="badge.text"
              size="small"
              round
              :bordered="false"
              :type="badge.type ?? 'default'">
              {{ badge.text }}
            </n-tag>
          </div>
        </div>

        <div class="flex items-center mt-auto pt-1.5 -ml-1">
          <slot name="actions">
            <IconButton v-if="comicDownloaded" title="打开下载目录" @click="showComicDownloadDirInFileManager">
              <PhFolderOpen :size="22" />
            </IconButton>
            <IconButton class="ml-auto" title="一键下载所有章节" @click="downloadComic">
              <PhDownloadSimple :size="22" />
            </IconButton>
          </slot>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
/* inset grouped 里的一行：无卡片、无投影，靠父级白底分组 + 发丝线分隔 */
.comic-card {
  background: var(--app-card);
  transition: background-color 0.14s ease;
}

.comic-card--missing {
  opacity: 0.5;
}

.cover-btn {
  border: none;
  padding: 0;
  background: none;
  border-radius: 8px;
  cursor: pointer;
  display: block;
}

.cover-btn:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: 2px;
}

.title-btn {
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  border: none;
  background: none;
  padding: 0;
  margin: 0;
  text-align: left;
  font-family: inherit;
  font-size: 16px;
  line-height: 1.32;
  font-weight: 600;
  letter-spacing: -0.015em;
  color: var(--app-label);
  cursor: pointer;
  transition: color 0.14s ease;
}

.title-btn:hover {
  color: var(--app-tint-text);
}

.title-btn:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: 2px;
  border-radius: 4px;
}

.meta {
  font-size: 13px;
  line-height: 1.5;
  color: var(--app-label-2);
}

.meta-author {
  margin-top: 2px;
}

.check-hit {
  position: absolute;
  top: 10px;
  left: 10px;
  z-index: 2;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
  border-radius: 7px;
  background: var(--app-card);
  box-shadow: 0 0 0 0.5px var(--app-separator);
}

.check-hit input[type='checkbox'] {
  appearance: none;
  -webkit-appearance: none;
  width: 18px;
  height: 18px;
  margin: 0;
  border-radius: 5px;
  border: 1.5px solid var(--app-label-3);
  background: transparent;
  cursor: pointer;
  transition:
    background-color 0.12s ease,
    border-color 0.12s ease;
}

.check-hit input[type='checkbox']:checked {
  border-color: var(--app-tint);
  background-color: var(--app-tint);
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 18 18'%3E%3Cpath d='M4.2 9.4l3 3 6.6-7' fill='none' stroke='white' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
  background-size: 100% 100%;
}

.check-hit input[type='checkbox']:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: 2px;
}
</style>
