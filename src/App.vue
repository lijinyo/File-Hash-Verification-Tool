<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { isTauri } from "@tauri-apps/api/core";
import type { UnlistenFn } from "@tauri-apps/api/event";
import { FileStack, UploadCloud } from "@lucide/vue";

import AppHeader from "@/components/AppHeader.vue";
import DropZone from "@/components/DropZone.vue";
import ReferencePanel from "@/components/ReferencePanel.vue";
import ResultsPanel from "@/components/ResultsPanel.vue";
import StatsBar from "@/components/StatsBar.vue";
import ToastHost from "@/components/ToastHost.vue";
import ToolbarBar from "@/components/ToolbarBar.vue";
import { useToast } from "@/composables/useToast";
import { useHashStore } from "@/stores/hashStore";
import { errorMessage } from "@/utils/format";

const store = useHashStore();
const toast = useToast();

const dragActive = ref(false);
let unlistenDragDrop: UnlistenFn | undefined;

const dragBlocked = computed(() => store.running || store.scanning);

onMounted(async () => {
  await store.initialize();

  if (!isTauri()) {
    return;
  }

  try {
    unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
      const payload = event.payload;
      if (payload.type === "enter" || payload.type === "over") {
        dragActive.value = true;
        return;
      }

      if (payload.type === "drop") {
        dragActive.value = false;
        if (dragBlocked.value) {
          toast.warning("校验进行中，暂时无法添加新文件");
          return;
        }
        if (payload.paths.length > 0) {
          void store.addPaths(payload.paths);
        }
        return;
      }

      dragActive.value = false;
    });
  } catch (error) {
    toast.error(`拖拽监听初始化失败：${errorMessage(error)}`);
  }
});

onBeforeUnmount(() => {
  unlistenDragDrop?.();
});
</script>

<template>
  <div class="app-root">
    <div class="ambient ambient-one" aria-hidden="true"></div>
    <div class="ambient ambient-two" aria-hidden="true"></div>

    <AppHeader />

    <main class="workspace">
      <ToolbarBar />
      <DropZone />
      <ReferencePanel />
      <StatsBar />
      <ResultsPanel />
    </main>

    <Transition name="drag-fade">
      <div v-if="dragActive" class="drag-overlay" :class="{ 'is-blocked': dragBlocked }">
        <div class="drag-overlay-card">
          <div class="drag-overlay-icon">
            <FileStack v-if="dragBlocked" :size="34" :stroke-width="1.7" />
            <UploadCloud v-else :size="36" :stroke-width="1.6" />
          </div>
          <div class="drag-overlay-title">
            {{ dragBlocked ? "校验进行中" : "松开鼠标，添加文件" }}
          </div>
          <div class="drag-overlay-sub">
            {{
              dragBlocked
                ? "请等待当前校验结束，或先停止任务"
                : "支持文件与文件夹，重复文件会自动去重"
            }}
          </div>
        </div>
      </div>
    </Transition>

    <ToastHost />
  </div>
</template>

<style scoped>
.app-root {
  position: relative;
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  overflow: hidden;
  isolation: isolate;
}

.ambient {
  position: absolute;
  z-index: -1;
  border-radius: 50%;
  pointer-events: none;
  filter: blur(2px);
  opacity: 0.65;
}

.ambient-one {
  top: -220px;
  right: -100px;
  width: 580px;
  height: 420px;
  background: radial-gradient(
    circle,
    rgba(26, 175, 121, 0.13) 0%,
    rgba(26, 175, 121, 0.035) 45%,
    transparent 70%
  );
}

.ambient-two {
  bottom: -280px;
  left: -180px;
  width: 620px;
  height: 500px;
  background: radial-gradient(
    circle,
    rgba(132, 161, 112, 0.1) 0%,
    transparent 68%
  );
}

.workspace {
  display: flex;
  flex: 1;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  max-width: 1680px;
  min-height: 0;
  margin: 0 auto;
  padding: 14px 20px 16px;
}

.drag-overlay {
  position: fixed;
  z-index: 1000;
  inset: 0;
  display: grid;
  padding: 22px;
  background: rgba(8, 28, 20, 0.32);
  backdrop-filter: blur(7px);
  place-items: center;
  pointer-events: none;
}

.drag-overlay.is-blocked {
  background: rgba(31, 30, 27, 0.42);
}

.drag-overlay-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: min(480px, 82vw);
  padding: 42px 36px 38px;
  border: 1.5px dashed var(--accent);
  border-radius: 26px;
  color: var(--text);
  background: var(--surface);
  box-shadow: var(--shadow-md);
  animation: overlay-pop 200ms var(--ease-out);
}

.is-blocked .drag-overlay-card {
  border-color: var(--text-tertiary);
}

.drag-overlay-icon {
  display: grid;
  width: 82px;
  height: 82px;
  margin-bottom: 18px;
  border-radius: 24px;
  color: var(--accent);
  background: var(--accent-soft);
  place-items: center;
}

.is-blocked .drag-overlay-icon {
  color: var(--text-tertiary);
  background: var(--surface-sunken);
}

.drag-overlay-title {
  font-family: var(--font-display);
  font-size: 20px;
  font-weight: 700;
  letter-spacing: -0.01em;
}

.drag-overlay-sub {
  margin-top: 7px;
  color: var(--text-secondary);
  font-size: 13px;
}

.drag-fade-enter-active,
.drag-fade-leave-active {
  transition: opacity 150ms ease;
}

.drag-fade-enter-from,
.drag-fade-leave-to {
  opacity: 0;
}

@keyframes overlay-pop {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
  to {
    opacity: 1;
    transform: scale(1);
  }
}

@media (max-width: 1100px) {
  .workspace {
    padding: 12px 14px 14px;
    gap: 10px;
  }
}
</style>
