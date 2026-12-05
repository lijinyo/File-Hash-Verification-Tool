<script setup lang="ts">
import {
  CircleAlert,
  CircleCheck,
  Info,
  TriangleAlert,
  X,
} from "@lucide/vue";
import { useToast } from "@/composables/useToast";
import type { ToastKind } from "@/types";

const { toasts, dismiss } = useToast();

const iconMap = {
  success: CircleCheck,
  error: CircleAlert,
  warning: TriangleAlert,
  info: Info,
} satisfies Record<ToastKind, typeof CircleCheck>;
</script>

<template>
  <div class="toast-host" aria-live="polite" aria-atomic="false">
    <TransitionGroup name="toast" tag="div" class="toast-stack">
      <div v-for="toast in toasts" :key="toast.id" class="toast-item" :class="`tone-${toast.kind}`" role="status">
        <span class="toast-icon">
          <component :is="iconMap[toast.kind]" :size="15" :stroke-width="2" />
        </span>
        <span class="toast-message">{{ toast.message }}</span>
        <button class="toast-close" type="button" aria-label="关闭提示" @click="dismiss(toast.id)">
          <X :size="12" :stroke-width="2" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>

<style scoped>
.toast-host {
  position: fixed;
  z-index: 1200;
  right: 20px;
  bottom: 20px;
  width: min(360px, calc(100vw - 40px));
  pointer-events: none;
}

.toast-stack {
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 8px;
}

.toast-item {
  display: flex;
  align-items: flex-start;
  width: fit-content;
  max-width: 100%;
  min-width: 230px;
  padding: 10px 9px 10px 11px;
  gap: 8px;
  border: 1px solid var(--border);
  border-radius: 11px;
  color: var(--text);
  background: var(--surface-raised);
  box-shadow: var(--shadow-md);
  font-size: 11.5px;
  line-height: 1.5;
  pointer-events: auto;
}

.toast-icon {
  display: grid;
  width: 20px;
  height: 20px;
  flex: none;
  margin-top: 1px;
  border-radius: 6px;
  place-items: center;
}

.tone-success .toast-icon {
  color: var(--success);
  background: var(--success-soft);
}

.tone-error .toast-icon {
  color: var(--danger);
  background: var(--danger-soft);
}

.tone-warning .toast-icon {
  color: var(--warning);
  background: var(--warning-soft);
}

.tone-info .toast-icon {
  color: var(--info);
  background: var(--info-soft);
}

.toast-message {
  flex: 1;
  min-width: 0;
  padding-top: 1px;
  overflow-wrap: anywhere;
}

.toast-close {
  display: grid;
  width: 20px;
  height: 20px;
  flex: none;
  padding: 0;
  border-radius: 5px;
  color: var(--text-tertiary);
  background: transparent;
  cursor: pointer;
  place-items: center;
}

.toast-close:hover {
  color: var(--text);
  background: var(--surface-hover);
}

.toast-enter-active,
.toast-leave-active {
  transition:
    opacity 180ms ease,
    transform 220ms var(--ease-out);
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(8px) scale(0.97);
}

.toast-move {
  transition: transform 220ms var(--ease-out);
}

@media (max-width: 640px) {
  .toast-host {
    right: 12px;
    bottom: 12px;
    width: calc(100vw - 24px);
  }
}
</style>
