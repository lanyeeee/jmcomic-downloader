import { defineStore } from 'pinia'
import { CurrentTabName, ProgressData, ProgressesPaneTabName } from './types.ts'
import {
  Comic,
  commands,
  Config,
  GetFavoriteResult,
  GetUserProfileRespData,
  GetWeeklyResult,
  SearchResult,
} from './bindings.ts'
import { ref } from 'vue'

export const useStore = defineStore('store', () => {
  const config = ref<Config>()
  const userProfile = ref<GetUserProfileRespData>()
  const pickedComic = ref<Comic>()
  const currentTabName = ref<CurrentTabName>('search')
  const progresses = ref<Map<number, ProgressData>>(new Map())
  const getFavoriteResult = ref<GetFavoriteResult>()
  const searchResult = ref<SearchResult>()
  const progressesPaneTabName = ref<ProgressesPaneTabName>('uncompleted')
  const getWeeklyResult = ref<GetWeeklyResult>()
  const downloadedComics = ref<Comic[]>([])
  const downloadedComicsLoading = ref(false)

  // 重新扫描本地库存，导出状态等派生字段会一起刷新
  async function reloadDownloadedComics() {
    downloadedComicsLoading.value = true
    try {
      downloadedComics.value = await commands.getDownloadedComics()
    } finally {
      downloadedComicsLoading.value = false
    }
  }

  return {
    config,
    userProfile,
    pickedComic,
    currentTabName,
    progresses,
    getFavoriteResult,
    searchResult,
    progressesPaneTabName,
    getWeeklyResult,
    downloadedComics,
    downloadedComicsLoading,
    reloadDownloadedComics,
  }
})
