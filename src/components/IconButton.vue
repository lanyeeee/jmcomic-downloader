<script setup lang="ts">
defineProps<{
  title?: string
  onClick?: (e: MouseEvent) => void
}>()
</script>

<template>
  <button type="button" :title="title" :aria-label="title" class="icon-btn" @click="onClick">
    <slot />
  </button>
</template>

<style scoped>
.icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 32px;
  height: 32px;
  padding: 0;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--app-label-2);
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}

.icon-btn:hover {
  background: var(--app-fill);
  color: var(--app-tint-text);
}

.icon-btn:focus-visible {
  outline: 2px solid var(--app-tint);
  outline-offset: 2px;
}

.icon-btn:active {
  background: var(--app-fill-2);
}
</style>
