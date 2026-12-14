<script setup lang="ts">
import { onMounted, ref, computed, watch } from 'vue'
import { GetWeeklyInfoRespData, commands } from '../bindings.ts'
import { NSelect, NTabPane, NTabs, SelectProps } from 'naive-ui'
import ComicCard from '../components/ComicCard.vue'
import { useStore } from '../store.ts'

const store = useStore()

const weeklyInfo = ref<GetWeeklyInfoRespData>()

const selectedCategoryId = ref<string>('')
const currentWeeklyTypeId = ref<string>('')

const categoryOptions = computed<SelectProps['options']>(() =>
  weeklyInfo.value?.categories.map((category) => ({
    label: category.time,
    value: category.id,
  })),
)

onMounted(async () => {
  const result = await commands.getWeeklyInfo()
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  weeklyInfo.value = result.data

  selectedCategoryId.value = result.data.categories[0].id
  currentWeeklyTypeId.value = result.data.type[result.data.type.length - 1].id
})

watch(
  () => [selectedCategoryId.value, currentWeeklyTypeId.value],
  () => {
    store.getWeeklyResult = undefined
    getWeekly()
  },
)

async function getWeekly() {
  const result = await commands.getWeekly(selectedCategoryId.value, currentWeeklyTypeId.value)
  if (result.status === 'error') {
    console.error(result.error)
    return
  }

  store.getWeeklyResult = result.data
}
</script>

<template>
  <div v-if="weeklyInfo !== undefined" class="h-full flex flex-col">
    <h1 class="ios-large-title">每周必看</h1>

    <div v-if="categoryOptions !== undefined" class="px-4 pb-2">
      <n-select
        class="box-border"
        v-model:value="selectedCategoryId"
        :options="categoryOptions"
        :show-checkmark="false"
        size="small" />
    </div>
    <n-tabs
      class="flex-1 min-h-0 flex flex-col px-4 pb-3"
      v-model:value="currentWeeklyTypeId"
      type="line"
      size="small"
      pane-wrapper-style="min-height: 0; flex: 1;"
      pane-style="height: 100%; overflow: auto; padding: 0;">
      <n-tab-pane
        class="p-0!"
        v-for="weeklyType in weeklyInfo.type"
        :key="weeklyType.id"
        :name="weeklyType.id"
        :tab="weeklyType.title">
        <div v-if="store.getWeeklyResult !== undefined" class="ios-group box-border">
          <ComicCard
            v-for="comicInWeekly in store.getWeeklyResult.list"
            :key="comicInWeekly.id"
            :comic-id="comicInWeekly.id"
            :comic-title="comicInWeekly.name"
            :comic-author="comicInWeekly.author"
            :comic-category="comicInWeekly.category"
            :comic-category-sub="comicInWeekly.category_sub"
            :comic-downloaded="comicInWeekly.is_downloaded"
            :comic-download-dir="comicInWeekly.comic_download_dir" />
        </div>
        <div v-else class="flex items-center justify-center text-[15px] py-10 select-none" style="color: var(--app-label-2)">
          加载中…
        </div>
      </n-tab-pane>
    </n-tabs>
  </div>
  <div v-else class="h-full flex items-center justify-center text-[15px] select-none" style="color: var(--app-label-2)">
    加载每周必看…
  </div>
</template>
