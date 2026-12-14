<script setup lang="ts">
import { useTemplateRef } from 'vue'
import { InputProps, NInput } from 'naive-ui'

// Apple 风格：填充式输入框 + 占位文字（HIG 不采用浮动标签，占位符在输入时消失）
const props = withDefaults(
  defineProps<{
    label: string
    size?: InputProps['size']
    type?: InputProps['type']
    clearable?: InputProps['clearable']
  }>(),
  {
    size: 'medium',
    type: 'text',
    clearable: false,
  },
)

const value = defineModel<InputProps['value']>('value', { required: true })

const NInputRef = useTemplateRef('NInputRef')

defineExpose({ NInputRef })
</script>

<template>
  <n-input
    ref="NInputRef"
    :size="props.size"
    :type="props.type"
    :clearable="props.clearable"
    :placeholder="props.label"
    v-model:value="value" />
</template>
