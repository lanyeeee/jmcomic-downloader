<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { commands, FavoriteSort } from '../bindings.ts'
import { NButton, NPagination, NSelect, NTooltip, SelectProps, useMessage } from 'naive-ui'
import ComicCard from '../components/ComicCard.vue'
import { useStore } from '../store.ts'
import DownloadAllFavoriteButton from '../components/DownloadAllFavoriteButton.vue'

const store = useStore()

const message = useMessage()

const sortOptions: SelectProps['options'] = [
  { label: '收藏时间', value: 'FavoriteTime' },
  { label: '更新时间', value: 'UpdateTime' },
]

const sortSelected = ref<FavoriteSort>('FavoriteTime')
const pageSelected = ref<number>(1)
const folderIdSelected = ref<number>(0)

const favoritePageCount = computed(() => {
  const PAGE_SIZE = 20
  if (store.getFavoriteResult === undefined) {
    return 0
  }
  const total = store.getFavoriteResult.total
  return Math.ceil(total / PAGE_SIZE)
})
const folderOptions = computed<SelectProps['options']>(() => [
  { label: '全部', value: 0 },
  ...(store.getFavoriteResult?.folderList || []).map((folder) => ({
    label: folder.name,
    value: parseInt(folder.FID),
  })),
])

watch(
  () => store.userProfile,
  async () => {
    if (store.userProfile === undefined) {
      store.getFavoriteResult = undefined
      return
    }
    await getFavourite(0, 1, 'FavoriteTime')
  },
  { immediate: true },
)

async function getFavourite(folderId: number, page: number, sort: FavoriteSort) {
  console.log(folderId, page, sort)
  folderIdSelected.value = folderId
  sortSelected.value = sort
  pageSelected.value = page
  const result = await commands.getFavoriteFolder(folderId, page, sort)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  store.getFavoriteResult = result.data
}

async function syncFavoriteFolder() {
  const result = await commands.syncFavoriteFolder()
  if (result.status === 'error') {
    console.error(result.error)
    return
  }
  await getFavourite(0, 1, 'FavoriteTime')
  message.success('收藏夹已同步')
}
</script>

<template>
  <div class="h-full flex flex-col">
    <h1 class="ios-large-title">收藏夹</h1>

    <div v-if="store.getFavoriteResult !== undefined" class="flex flex-wrap items-center gap-2 box-border px-4 pb-3">
      <n-select
        class="w-40"
        v-model:value="folderIdSelected"
        :options="folderOptions"
        :show-checkmark="false"
        size="small"
        @update-value="getFavourite($event, 1, sortSelected)" />
      <n-select
        class="w-32"
        v-model:value="sortSelected"
        :options="sortOptions"
        :show-checkmark="false"
        size="small"
        @update-value="getFavourite(folderIdSelected, 1, $event)" />
      <download-all-favorite-button />
      <n-tooltip placement="top" trigger="hover">
        <span>已弃用，请改用</span>
        <span class="px-1 rounded" style="background: var(--app-fill)">本地库存</span>
        <span>中的</span>
        <span class="px-1 rounded" style="background: var(--app-fill)">更新库存</span>
        <span>按钮</span>
        <template #trigger>
          <n-button disabled class="ml-auto" size="small">更新漫画</n-button>
        </template>
      </n-tooltip>
      <n-button size="small" type="primary" secondary @click="syncFavoriteFolder">收藏不对点我</n-button>
    </div>

    <div v-if="store.getFavoriteResult !== undefined" class="flex-1 min-h-0 overflow-auto box-border px-4 pb-3">
      <div class="ios-group">
        <ComicCard
          v-for="comicInFavorite in store.getFavoriteResult?.list"
          :key="comicInFavorite.id"
          :comic-id="comicInFavorite.id"
          :comic-title="comicInFavorite.name"
          :comic-author="comicInFavorite.author"
          :comic-category="comicInFavorite.category"
          :comic-category-sub="comicInFavorite.categorySub"
          :comic-downloaded="comicInFavorite.isDownloaded"
          :comic-download-dir="comicInFavorite.comicDownloadDir" />
      </div>
    </div>
    <div v-else class="flex-1 flex items-center justify-center text-[15px] select-none" style="color: var(--app-label-2)">
      登录后查看你的收藏夹
    </div>

    <n-pagination
      v-if="favoritePageCount > 0"
      class="box-border px-4 py-2.5 mt-auto"
      :page-count="favoritePageCount"
      :page="pageSelected"
      @update:page="getFavourite(folderIdSelected, $event, sortSelected)" />
  </div>
</template>
