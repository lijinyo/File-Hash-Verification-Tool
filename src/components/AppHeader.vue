<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import {
  Hash,
  Moon,
  Settings2,
  ShieldCheck,
  Sun,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";

const store = useHashStore();

const settingsOpen = ref(false);
const settingsRoot = ref<HTMLElement | null>(null);

const autoConcurrencyLabel = computed(
  () => `自动（${store.runtimeInfo.defaultConcurrency} 线程）`,
);

const bufferChoices = [
  { value: 8192, label: "8 KB" },
  { value: 16384, label: "16 KB" },
  { value: 65536, label: "64 KB" },
  { value: 262144, label: "256 KB" },
  { value: 1048576, label: "1 MB" },
];

const concurrencyChoices = computed(() => [
  { value: 0, label: autoConcurrencyLabel.value },
  ...store.concurrencyOptions.map((value) => ({
    value,
    label: `${value} 线程`,
  })),
]);

function onDocumentPointerDown(event: PointerEvent): void {
  if (!settingsOpen.value) {
    return;
  }
  const target = event.target as Node | null;
  if (target && settingsRoot.value && !settingsRoot.value.contains(target)) {
    settingsOpen.value = false;
  }
}

onMounted(() => {
  document.addEventListener("pointerdown", onDocumentPointerDown);
});

onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onDocumentPointerDown);
});
</script>

<template>
  <header class="app-header">
    <div class="brand">
      <div class="brand-mark" aria-hidden="true">
        <Hash :size="22" :stroke-width="2.35" />
      </div>
      <div class="brand-copy">
        <div class="brand-line">
          <span class="brand-name">智验助手</span>
          <span class="brand-version">v0.1.0</span>
        </div>
        <div class="brand-sub">
          <span>文件哈希校验</span>
          <span class="sub-dot"></span>
          <span>HASH VERIFY</span>
        </div>
      </div>
    </div>

    <div class="header-actions">
      <div class="privacy-badge">
        <ShieldCheck :size="14" :stroke-width="2" />
        <span>本地计算 · 文件不上传</span>
      </div>

      <div ref="settingsRoot" class="settings-root">
        <button
          class="icon-btn"
          type="button"
          title="计算设置"
          aria-label="计算设置"
          :aria-expanded="settingsOpen"
          @click="settingsOpen = !settingsOpen">
          <Settings2 :size="18" :stroke-width="1.9" />
        </button>

        <Transition name="popover">
          <div v-if="settingsOpen" class="settings-popover" role="dialog" aria-label="计算设置">
            <div class="popover-head">
              <div>
                <div class="popover-title">计算设置</div>
                <div class="popover-sub">调整下一轮校验的资源占用</div>
              </div>
              <span class="cpu-chip">{{ store.runtimeInfo.cpuCores }} 核 CPU</span>
            </div>

            <label class="setting-row">
              <span class="setting-label">
                <span>并发线程</span>
                <small>并行处理的文件数量</small>
              </span>
              <select v-model.number="store.concurrencyMode" class="setting-select" :disabled="store.running">
                <option v-for="choice in concurrencyChoices" :key="choice.value" :value="choice.value">
                  {{ choice.label }}
                </option>
              </select>
            </label>

            <label class="setting-row">
              <span class="setting-label">
                <span>读取缓冲区</span>
                <small>单次流式读取的块大小</small>
              </span>
              <select v-model.number="store.bufferSize" class="setting-select" :disabled="store.running">
                <option v-for="choice in bufferChoices" :key="choice.value" :value="choice.value">
                  {{ choice.label }}
                </option>
              </select>
            </label>

            <p class="popover-note">默认并发数会依据 CPU 核心数自动调整，校验过程中不可修改。</p>
          </div>
        </Transition>
      </div>

      <span class="header-divider"></span>

      <button
        class="icon-btn"
        type="button"
        :title="store.theme === 'light' ? '切换至深色模式' : '切换至浅色模式'"
        :aria-label="store.theme === 'light' ? '切换至深色模式' : '切换至浅色模式'"
        @click="store.toggleTheme()">
        <Moon v-if="store.theme === 'light'" :size="18" :stroke-width="1.9" />
        <Sun v-else :size="18" :stroke-width="1.9" />
      </button>
    </div>
  </header>
</template>

<style scoped>
.app-header {
  position: relative;
  z-index: 20;
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  height: 64px;
  padding: 0 22px;
  border-bottom: 1px solid var(--border);
  background: var(--header-bg);
  backdrop-filter: blur(18px) saturate(1.2);
}

.brand {
  display: flex;
  align-items: center;
  min-width: 0;
  gap: 11px;
}

.brand-mark {
  display: grid;
  width: 38px;
  height: 38px;
  flex: none;
  border-radius: 12px;
  color: #ffffff;
  background:
    linear-gradient(145deg, rgba(255, 255, 255, 0.2), transparent 46%),
    linear-gradient(135deg, #20b985 0%, #0a8058 100%);
  box-shadow:
    0 4px 12px rgba(10, 128, 88, 0.2),
    inset 0 1px 0 rgba(255, 255, 255, 0.24);
  place-items: center;
}

.brand-copy {
  min-width: 0;
}

.brand-line {
  display: flex;
  align-items: center;
  gap: 8px;
}

.brand-name {
  font-family: var(--font-display);
  font-size: 16px;
  font-weight: 700;
  letter-spacing: 0.015em;
  line-height: 1.25;
}

.brand-version {
  padding: 1px 5px;
  border: 1px solid var(--border);
  border-radius: 5px;
  color: var(--text-tertiary);
  background: var(--surface-muted);
  font-family: var(--font-mono);
  font-size: 9px;
  font-weight: 600;
  line-height: 1.45;
}

.brand-sub {
  display: flex;
  align-items: center;
  gap: 6px;
  margin-top: 2px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.055em;
  text-transform: uppercase;
}

.sub-dot {
  width: 3px;
  height: 3px;
  border-radius: 50%;
  background: var(--border-strong);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 5px;
}

.privacy-badge {
  display: inline-flex;
  align-items: center;
  height: 28px;
  margin-right: 7px;
  padding: 0 10px;
  gap: 6px;
  border: 1px solid var(--accent-line);
  border-radius: 999px;
  color: var(--accent-strong);
  background: var(--accent-softer);
  font-size: 11px;
  font-weight: 600;
}

:root[data-theme="dark"] .privacy-badge {
  color: var(--accent);
}

.header-divider {
  width: 1px;
  height: 18px;
  margin: 0 3px;
  background: var(--border);
}

.settings-root {
  position: relative;
}

.settings-popover {
  position: absolute;
  top: calc(100% + 10px);
  right: 0;
  z-index: 50;
  width: 330px;
  padding: 16px;
  border: 1px solid var(--border);
  border-radius: 16px;
  background: var(--surface-raised);
  box-shadow: var(--shadow-md);
  transform-origin: top right;
}

.popover-head {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  margin-bottom: 14px;
  gap: 12px;
}

.popover-title {
  font-family: var(--font-display);
  font-size: 14px;
  font-weight: 700;
}

.popover-sub {
  margin-top: 2px;
  color: var(--text-tertiary);
  font-size: 11px;
}

.cpu-chip {
  flex: none;
  padding: 2px 7px;
  border-radius: 6px;
  color: var(--text-secondary);
  background: var(--surface-sunken);
  font-size: 10px;
  font-weight: 600;
}

.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 0;
  border-top: 1px solid var(--border);
  gap: 12px;
}

.setting-label {
  display: flex;
  flex-direction: column;
  font-size: 12px;
  font-weight: 600;
}

.setting-label small {
  margin-top: 2px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 400;
}

.setting-select {
  width: 128px;
  height: 30px;
  padding: 0 8px;
  border: 1px solid var(--border);
  border-radius: 8px;
  color: var(--text);
  background: var(--surface);
  font-size: 11.5px;
  cursor: pointer;
}

.setting-select:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}

.popover-note {
  margin: 10px 0 0;
  padding-top: 10px;
  border-top: 1px solid var(--border);
  color: var(--text-tertiary);
  font-size: 10.5px;
  line-height: 1.55;
}

.popover-enter-active,
.popover-leave-active {
  transition:
    opacity 150ms ease,
    transform 180ms var(--ease-out);
}

.popover-enter-from,
.popover-leave-to {
  opacity: 0;
  transform: translateY(-4px) scale(0.97);
}

@media (max-width: 900px) {
  .privacy-badge {
    display: none;
  }
}

@media (max-width: 720px) {
  .app-header {
    padding: 0 14px;
  }

  .brand-sub,
  .brand-version {
    display: none;
  }
}
</style>
