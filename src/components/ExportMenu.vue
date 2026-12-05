<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from "vue";
import {
  ChevronDown,
  Download,
  FileSpreadsheet,
  FileText,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";
import type { ExportFormat } from "@/types";

const store = useHashStore();

const open = ref(false);
const onlyFiltered = ref(false);
const exporting = ref<ExportFormat | null>(null);
const root = ref<HTMLElement | null>(null);

const disabled = computed(
  () => store.totalCount === 0 || store.running || store.scanning,
);

const availableCount = computed(() =>
  onlyFiltered.value
    ? store.filteredFiles.length
    : store.totalCount,
);

const filterLabel = computed(() => {
  const labels: Record<string, string> = {
    all: "全部",
    success: "成功",
    error: "失败",
    mismatch: "不匹配",
  };
  return labels[store.filter] ?? "全部";
});

function onDocumentPointerDown(event: PointerEvent): void {
  if (!open.value) {
    return;
  }
  const target = event.target as Node | null;
  if (target && root.value && !root.value.contains(target)) {
    open.value = false;
  }
}

async function runExport(format: ExportFormat): Promise<void> {
  if (exporting.value) {
    return;
  }
  exporting.value = format;
  open.value = false;
  try {
    await store.exportManifest(format, onlyFiltered.value);
  } finally {
    exporting.value = null;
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
  <div ref="root" class="export-root">
    <button class="btn" type="button" :disabled="disabled" :aria-expanded="open" @click="open = !open">
      <Download :size="15" :stroke-width="2" />
      <span>导出清单</span>
      <ChevronDown :size="13" :stroke-width="2" class="chevron" :class="{ 'is-open': open }" />
    </button>

    <Transition name="menu">
      <div v-if="open" class="export-menu" role="menu">
        <div class="export-menu-head">
          <div class="export-menu-title">导出校验清单</div>
          <div class="export-menu-sub">包含路径、大小、哈希与校验时间</div>
        </div>

        <button class="scope-switch" type="button" role="switch" :aria-checked="onlyFiltered" @click="onlyFiltered = !onlyFiltered">
          <span class="switch-copy">
            <span>仅导出当前筛选</span>
            <small>当前筛选：{{ filterLabel }}（{{ store.filteredFiles.length }}）</small>
          </span>
          <span class="switch-track" :class="{ 'is-on': onlyFiltered }">
            <span class="switch-knob"></span>
          </span>
        </button>

        <div class="export-actions">
          <button class="export-option" type="button" :disabled="availableCount === 0 || exporting !== null" @click="runExport('txt')">
            <span class="file-icon txt">
              <FileText :size="17" :stroke-width="1.8" />
            </span>
            <span class="option-copy">
              <strong>纯文本 TXT</strong>
              <small>便于阅读与人工核验</small>
            </span>
          </button>

          <button class="export-option" type="button" :disabled="availableCount === 0 || exporting !== null" @click="runExport('csv')">
            <span class="file-icon csv">
              <FileSpreadsheet :size="17" :stroke-width="1.8" />
            </span>
            <span class="option-copy">
              <strong>CSV 表格</strong>
              <small>支持 Excel 直接打开</small>
            </span>
          </button>
        </div>

        <div class="export-count">
          将导出
          <strong>{{ availableCount }}</strong>
          条记录
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.export-root {
  position: relative;
}

.chevron {
  margin-left: -1px;
  opacity: 0.65;
  transition: transform 160ms ease;
}

.chevron.is-open {
  transform: rotate(180deg);
}

.export-menu {
  position: absolute;
  top: calc(100% + 9px);
  right: 0;
  z-index: 40;
  width: 286px;
  padding: 8px;
  border: 1px solid var(--border);
  border-radius: 14px;
  background: var(--surface-raised);
  box-shadow: var(--shadow-md);
  transform-origin: top right;
}

.export-menu-head {
  padding: 8px 9px 10px;
}

.export-menu-title {
  font-family: var(--font-display);
  font-size: 13px;
  font-weight: 700;
}

.export-menu-sub {
  margin-top: 2px;
  color: var(--text-tertiary);
  font-size: 10.5px;
}

.scope-switch {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  padding: 9px;
  border-radius: 9px;
  text-align: left;
  background: var(--surface-muted);
  cursor: pointer;
  transition: background 150ms ease;
}

.scope-switch:hover {
  background: var(--surface-hover);
}

.switch-copy {
  display: flex;
  flex-direction: column;
  font-size: 11.5px;
  font-weight: 600;
}

.switch-copy small {
  margin-top: 1px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 400;
}

.switch-track {
  position: relative;
  width: 30px;
  height: 17px;
  flex: none;
  border-radius: 999px;
  background: var(--border-strong);
  transition: background 160ms ease;
}

.switch-track.is-on {
  background: var(--accent);
}

.switch-knob {
  position: absolute;
  top: 2px;
  left: 2px;
  width: 13px;
  height: 13px;
  border-radius: 50%;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.18);
  transition: transform 180ms var(--ease-out);
}

.switch-track.is-on .switch-knob {
  transform: translateX(13px);
}

.export-actions {
  display: flex;
  flex-direction: column;
  gap: 3px;
  margin-top: 5px;
}

.export-option {
  display: flex;
  align-items: center;
  width: 100%;
  padding: 8px 9px;
  gap: 10px;
  border-radius: 9px;
  text-align: left;
  background: transparent;
  cursor: pointer;
  transition: background 150ms ease;
}

.export-option:hover:not(:disabled) {
  background: var(--surface-hover);
}

.export-option:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.file-icon {
  display: grid;
  width: 32px;
  height: 32px;
  flex: none;
  border-radius: 9px;
  place-items: center;
}

.file-icon.txt {
  color: var(--info);
  background: var(--info-soft);
}

.file-icon.csv {
  color: var(--accent);
  background: var(--accent-soft);
}

.option-copy {
  display: flex;
  flex-direction: column;
}

.option-copy strong {
  font-size: 11.5px;
  font-weight: 600;
}

.option-copy small {
  color: var(--text-tertiary);
  font-size: 10px;
}

.export-count {
  margin-top: 5px;
  padding: 7px 9px 4px;
  border-top: 1px solid var(--border);
  color: var(--text-tertiary);
  font-size: 10.5px;
  text-align: right;
}

.export-count strong {
  color: var(--text-secondary);
}

.menu-enter-active,
.menu-leave-active {
  transition:
    opacity 140ms ease,
    transform 170ms var(--ease-out);
}

.menu-enter-from,
.menu-leave-to {
  opacity: 0;
  transform: translateY(-4px) scale(0.98);
}
</style>
