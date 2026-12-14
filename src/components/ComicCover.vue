<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { NIcon } from 'naive-ui'
import { PhImageBroken } from '@phosphor-icons/vue'
import { getLocalCover } from '../coverCache.ts'

/**
 * 统一封面：本地原图优先 → 各 CDN 主机原图依次回退 → 占位图标。
 * 固定 3/4 画框 + object-fit: contain，任何比例的封面（400×400 方图、400×741 长图）都完整显示、
 * 不裁切也不拉伸，留白由画框背景填充。
 */
const props = withDefaults(
  defineProps<{
    comicId: number
    /** 已下载漫画的目录，有就优先读本地 `cover.jpg`（离线可用、不受 CDN 限制） */
    downloadDir?: string | null
    /** 画框宽度（px），高度按 3:4 自动 */
    width?: number
    /** 图片 alt，传入后读屏可识别具体是哪本漫画 */
    alt?: string
  }>(),
  {
    downloadDir: null,
    width: 72,
    alt: '',
  },
)

const COVER_HOSTS: readonly string[] = [
  'cdn-msp3.18comic.vip',
  'cdn-msp2.18comic.vip',
  'cdn-msp1.18comic.vip',
  'cdn-msp2.jmapiproxy2.cc',
]

const localSrc = ref<string | null>(null)
const networkHostIndex = ref(0)
/** 每次换漫画/换目录自增，晚到的本地封面结果不会覆盖新图片 */
let loadToken = 0

const coverSrc = computed<string | null>(() => {
  if (localSrc.value !== null) {
    return localSrc.value
  }
  const host = COVER_HOSTS[networkHostIndex.value]
  return host === undefined ? null : `https://${host}/media/albums/${props.comicId}.jpg`
})

async function loadLocalCover() {
  const token = ++loadToken
  localSrc.value = null
  networkHostIndex.value = 0

  const dir = props.downloadDir
  if (dir === undefined || dir === null || dir === '') {
    return
  }

  const src = await getLocalCover(dir)
  if (token !== loadToken) {
    return
  }
  localSrc.value = src
}

watch(
  () => [props.comicId, props.downloadDir] as const,
  () => {
    void loadLocalCover()
  },
  { immediate: true },
)

function handleCoverError() {
  if (localSrc.value !== null) {
    // 本地文件坏了/解不出来（比如被 CDN 写进 HTML）：放弃本地，改走网络原图
    localSrc.value = null
    return
  }
  // 当前 CDN 主机失败，换下一个主机；全部失败后 coverSrc 变 null，显示占位图标
  networkHostIndex.value += 1
}
</script>

<template>
  <span class="comic-cover" :style="{ width: `${width}px` }">
    <img
      v-if="coverSrc !== null"
      class="comic-cover-img"
      :src="coverSrc"
      :alt="alt"
      loading="lazy"
      decoding="async"
      referrerpolicy="no-referrer"
      draggable="false"
      @error="handleCoverError" />
    <n-icon v-else :size="26" class="comic-cover-placeholder" aria-hidden="true">
      <PhImageBroken />
    </n-icon>
  </span>
</template>

<style scoped>
.comic-cover {
  display: flex;
  align-items: center;
  justify-content: center;
  aspect-ratio: 3 / 4;
  border-radius: 8px;
  overflow: hidden;
  background: var(--app-fill);
  box-shadow: 0 0 0 0.5px rgba(0, 0, 0, 0.08);
}

.comic-cover-img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.comic-cover-placeholder {
  color: var(--app-label-3);
}
</style>
