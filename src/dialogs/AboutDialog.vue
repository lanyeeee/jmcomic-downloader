<script setup lang="ts">
import { getVersion } from '@tauri-apps/api/app'
import { ref, onMounted } from 'vue'
import { NA, NDialog, NModal } from 'naive-ui'
import icon from '../../src-tauri/icons/128x128.png'

const showing = defineModel<boolean>('showing', { required: true })
const version = ref('')

onMounted(async () => {
  version.value = await getVersion()
})
</script>

<template>
  <n-modal v-model:show="showing">
    <n-dialog :showIcon="false" @close="showing = false">
      <div class="flex flex-col items-center gap-4">
        <img :src="icon" alt="icon" class="w-24 h-24 rounded-[22px]" />
        <div class="text-center text-[13px] leading-relaxed" style="color: var(--app-label-2)">
          <div>
            如果本项目对你有帮助，欢迎到
            <n-a href="https://github.com/lanyeeee/jmcomic-downloader" target="_blank">GitHub</n-a>
            点个 Star 支持。
          </div>
          <div class="mt-0.5">你的支持是持续更新维护的动力。</div>
        </div>

        <div class="ios-group w-full mt-1">
          <div class="ios-row flex items-center justify-between px-4 h-11">
            <span class="text-[14px]" style="color: var(--app-label-2)">软件版本</span>
            <span class="text-[14px] font-medium tabular-nums" style="color: var(--app-label)">v{{ version }}</span>
          </div>
          <div class="ios-row flex items-center justify-between px-4 h-11">
            <span class="text-[14px]" style="color: var(--app-label-2)">开源地址</span>
            <n-a href="https://github.com/lanyeeee/jmcomic-downloader" target="_blank">GitHub</n-a>
          </div>
          <div class="ios-row flex items-center justify-between px-4 h-11">
            <span class="text-[14px]" style="color: var(--app-label-2)">问题反馈</span>
            <n-a href="https://github.com/lanyeeee/jmcomic-downloader/issues" target="_blank">GitHub Issues</n-a>
          </div>
        </div>

        <div class="flex flex-col text-[12px] leading-[1.6] items-center" style="color: var(--app-label-3)">
          <div>
            Copyright © 2024-2026
            <n-a href="https://github.com/lanyeeee" target="_blank">lanyeeee</n-a>
          </div>
          <div>
            Released under
            <n-a href="https://github.com/lanyeeee/jmcomic-downloader/blob/main/LICENSE" target="_blank">MIT License</n-a>
          </div>
        </div>
      </div>
    </n-dialog>
  </n-modal>
</template>
