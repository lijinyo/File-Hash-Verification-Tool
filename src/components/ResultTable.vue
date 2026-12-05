<script setup lang="ts">
import {
  computed,
  onBeforeUnmount,
  onMounted,
  ref,
  watch,
} from "vue";
import {
  ArrowDown,
  ArrowUp,
  ArrowUpDown,
  Check,
  Copy,
  FileSearch,
  Trash2,
  UploadCloud,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";
import type { HashFileItem, HashStatus } from "@/types";
import { formatBytes } from "@/utils/format";

const store = useHashStore();

const ROW_HEIGHT = 58;
const HEADER_HEIGHT = 38;
const OVERSCAN = 6;

const scrollEl = ref<HTMLDivElement | null>(null);
const viewportHeight = ref(320);
const scrollTop = ref(0);
const copiedKey = ref("");

let resizeObserver: ResizeObserver | null = null;
let copyTimer: number | undefined;

const rows = computed(() => store.filteredFiles);

const bodyOffset = computed(() =>
  Math.max(0, scrollTop.value - HEADER_HEIGHT),
);

const startIndex = computed(() =>
  Math.max(0, Math.floor(bodyOffset.value / ROW_HEIGHT) - OVERSCAN),
);

const endIndex = computed(() =>
  Math.min(
    rows.value.length,
    Math.ceil((bodyOffset.value + viewportHeight.value) / ROW_HEIGHT) + OVERSCAN,
  ),
);

const visibleRows = computed(() =>
  rows.value.slice(startIndex.value, endIndex.value).map((file, offset) => ({
    file,
    top: (startIndex.value + offset) * ROW_HEIGHT,
  })),
);

const statusMeta: Record<
  HashStatus,
  { label: string; tone: string; defaultValue: string }
> = {
  pending: { label: "等待", tone: "pending", defaultValue: "尚未开始校验" },
  processing: { label: "计算中", tone: "processing", defaultValue: "正在计算哈希" },
  success: { label: "成功", tone: "success", defaultValue: "校验成功" },
  error: { label: "失败", tone: "error", defaultValue: "处理失败" },
};

function measure(): void {
  viewportHeight.value = scrollEl.value?.clientHeight ?? 320;
}

function onScroll(event: Event): void {
  const target = event.currentTarget as HTMLElement;
  scrollTop.value = target.scrollTop;
}

function resetScroll(): void {
  scrollTop.value = 0;
  if (scrollEl.value) {
    scrollEl.value.scrollTop = 0;
  }
}

function statusOf(file: HashFileItem) {
  return statusMeta[file.status];
}

function rowTone(file: HashFileItem): string {
  if (file.status !== "success" || !store.referenceActive) {
    return "";
  }
  const matched = store.matchOf(file);
  if (matched === true) {
    return "is-match";
  }
  if (matched === false) {
    return "is-mismatch";
  }
  return "";
}

function hashTone(file: HashFileItem, kind: "md5" | "sha256"): string {
  if (
    file.status !== "success" ||
    !store.referenceActive ||
    store.reference.kind !== kind
  ) {
    return "";
  }
  return store.matchOf(file) === true ? "is-hit" : "is-miss";
}

function matchLabel(file: HashFileItem): "匹配" | "不匹配" | null {
  const matched = store.matchOf(file);
  if (matched === true) {
    return "匹配";
  }
  if (matched === false) {
    return "不匹配";
  }
  return null;
}

function isSorted(key: "name" | "size"): boolean {
  return store.sortKey === key;
}

async function copyHash(
  file: HashFileItem,
  type: "md5" | "sha256",
): Promise<void> {
  const value = type === "md5" ? file.md5 : file.sha256;
  const label = type === "md5" ? "MD5" : "SHA256";
  const key = `${file.id}:${type}`;
  const ok = await store.copyHash(value, label);
  if (!ok) {
    return;
  }

  copiedKey.value = key;
  if (copyTimer !== undefined) {
    window.clearTimeout(copyTimer);
  }
  copyTimer = window.setTimeout(() => {
    if (copiedKey.value === key) {
      copiedKey.value = "";
    }
  }, 1400);
}

function removeRow(file: HashFileItem): void {
  if (store.running || store.scanning) {
    return;
  }
  store.removeFile(file.id);
}

function showAllRows(): void {
  store.setFilter("all");
}

watch(
  [() => store.filter, () => store.sortKey, () => store.sortDirection],
  resetScroll,
  { flush: "post" },
);

// 删除文件后若滚动位置超出内容高度，回收到有效范围，避免出现空白表格。
watch(
  () => rows.value.length,
  () => {
    const element = scrollEl.value;
    if (!element) {
      return;
    }
    const maxScroll = Math.max(0, element.scrollHeight - element.clientHeight);
    if (element.scrollTop > maxScroll) {
      element.scrollTop = maxScroll;
      scrollTop.value = maxScroll;
    }
  },
  { flush: "post" },
);

onMounted(() => {
  measure();
  if (typeof ResizeObserver !== "undefined") {
    resizeObserver = new ResizeObserver(measure);
    if (scrollEl.value) {
      resizeObserver.observe(scrollEl.value);
    }
  } else {
    window.addEventListener("resize", measure);
  }
});

onBeforeUnmount(() => {
  resizeObserver?.disconnect();
  window.removeEventListener("resize", measure);
  if (copyTimer !== undefined) {
    window.clearTimeout(copyTimer);
  }
});
</script>

<template>
  <div class="table-shell">
    <div ref="scrollEl" class="table-scroll" role="table" aria-label="文件哈希校验结果" @scroll.passive="onScroll">
      <div class="table-canvas">
        <div class="table-head table-grid" role="rowgroup">
          <div class="cell cell-seq" role="columnheader">序号</div>
          <div class="cell cell-name" role="columnheader">
            <button class="sort-button" type="button" :class="{ 'is-sorted': isSorted('name') }" @click="store.setSort('name')">
              文件名
              <ArrowUp v-if="isSorted('name') && store.sortDirection === 'asc'" :size="11" :stroke-width="2.2" />
              <ArrowDown v-else-if="isSorted('name')" :size="11" :stroke-width="2.2" />
              <ArrowUpDown v-else :size="11" :stroke-width="1.8" />
            </button>
          </div>
          <div class="cell cell-size" role="columnheader">
            <button class="sort-button is-right" type="button" :class="{ 'is-sorted': isSorted('size') }" @click="store.setSort('size')">
              大小
              <ArrowUp v-if="isSorted('size') && store.sortDirection === 'asc'" :size="11" :stroke-width="2.2" />
              <ArrowDown v-else-if="isSorted('size')" :size="11" :stroke-width="2.2" />
              <ArrowUpDown v-else :size="11" :stroke-width="1.8" />
            </button>
          </div>
          <div class="cell cell-hash" role="columnheader">MD5</div>
          <div class="cell cell-hash" role="columnheader">SHA256</div>
          <div class="cell cell-status" role="columnheader">处理状态</div>
          <div class="cell cell-actions" role="columnheader">操作</div>
        </div>

        <div class="table-body" role="rowgroup" :style="{ height: `${rows.length * ROW_HEIGHT}px` }">
          <div
            v-for="item in visibleRows"
            :key="item.file.id"
            class="table-row table-grid"
            :class="rowTone(item.file)"
            role="row"
            :style="{ transform: `translateY(${item.top}px)` }">
            <div class="cell cell-seq" role="cell">
              <span class="seq-number">
                {{
                String(item.file.seq).padStart(2, "0")
                }}
              </span>
            </div>

            <div class="cell cell-name" role="cell">
              <div class="file-name" :title="item.file.name">
                {{ item.file.name }}
              </div>
              <div class="file-path" :title="item.file.path">
                {{ item.file.path }}
              </div>
            </div>

            <div class="cell cell-size" role="cell">
              {{ formatBytes(item.file.size) }}
            </div>

            <div class="cell cell-hash" role="cell">
              <span class="hash-text mono" :class="hashTone(item.file, 'md5')" :title="item.file.md5 || '尚未生成 MD5'">
                {{ item.file.md5 || "—" }}
              </span>
            </div>

            <div class="cell cell-hash" role="cell">
              <span class="hash-text mono" :class="hashTone(item.file, 'sha256')" :title="item.file.sha256 || '尚未生成 SHA256'">
                {{ item.file.sha256 || "—" }}
              </span>
            </div>

            <div class="cell cell-status" role="cell">
              <div class="status-stack">
                <span class="status-pill" :class="`tone-${statusOf(item.file).tone}`" :title="item.file.error || statusOf(item.file).defaultValue">
                  <span v-if="item.file.status === 'processing'" class="status-spinner"></span>
                  {{ statusOf(item.file).label }}
                </span>
                <span
                  v-if="matchLabel(item.file)"
                  class="match-pill"
                  :class="{
                    'is-hit': matchLabel(item.file) === '匹配',
                    'is-miss': matchLabel(item.file) === '不匹配',
                  }">
                  {{ matchLabel(item.file) }}
                </span>
              </div>
            </div>

            <div class="cell cell-actions" role="cell">
              <button class="copy-button" type="button" title="复制 MD5" :disabled="!item.file.md5" @click="copyHash(item.file, 'md5')">
                <Check v-if="copiedKey === `${item.file.id}:md5`" :size="11" :stroke-width="2.4" />
                <Copy v-else :size="11" :stroke-width="2" />
                <span>MD5</span>
              </button>
              <button
                class="copy-button is-sha"
                type="button"
                title="复制 SHA256"
                :disabled="!item.file.sha256"
                @click="copyHash(item.file, 'sha256')">
                <Check v-if="copiedKey === `${item.file.id}:sha256`" :size="11" :stroke-width="2.4" />
                <Copy v-else :size="11" :stroke-width="2" />
                <span>SHA256</span>
              </button>
              <button
                class="remove-button"
                type="button"
                title="从列表中移除"
                aria-label="从列表中移除"
                :disabled="store.running || store.scanning"
                @click="removeRow(item.file)">
                <Trash2 :size="13" :stroke-width="1.8" />
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <div v-if="rows.length === 0" class="empty-state">
      <template v-if="store.totalCount === 0">
        <div class="empty-icon">
          <UploadCloud :size="26" :stroke-width="1.5" />
        </div>
        <div class="empty-title">还没有待校验文件</div>
        <div class="empty-desc">拖拽文件或文件夹到窗口，或通过上方按钮添加文件</div>
        <button class="btn btn-primary btn-sm empty-action" type="button" @click="store.pickFiles()">选择文件</button>
      </template>
      <template v-else>
        <div class="empty-icon">
          <FileSearch :size="25" :stroke-width="1.5" />
        </div>
        <div class="empty-title">当前筛选下没有结果</div>
        <div class="empty-desc">可以切换到其他筛选条件，查看已完成的校验结果</div>
        <button class="btn btn-sm empty-action" type="button" @click="showAllRows">查看全部结果</button>
      </template>
    </div>
  </div>
</template>

<style scoped>
.table-shell {
  position: relative;
  width: 100%;
  height: 100%;
}

.table-scroll {
  width: 100%;
  height: 100%;
  overflow: auto;
  overflow-anchor: none;
  overscroll-behavior: contain;
}

.table-canvas {
  min-width: 1028px;
}

.table-grid {
  display: grid;
  grid-template-columns:
    48px minmax(220px, 1.4fr) 84px minmax(190px, 1fr)
    minmax(220px, 1.15fr) 104px 154px;
  align-items: center;
}

.table-head {
  position: sticky;
  top: 0;
  z-index: 4;
  height: 38px;
  border-bottom: 1px solid var(--border);
  color: var(--text-tertiary);
  background: var(--surface);
  backdrop-filter: blur(10px);
}

.cell {
  min-width: 0;
  padding: 0 9px;
}

.table-head .cell {
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.025em;
}

.cell-seq {
  padding-left: 14px;
  color: var(--text-tertiary);
}

.cell-size {
  text-align: right;
  font-family: var(--font-mono);
  font-size: 10.5px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.cell-hash {
  overflow: hidden;
}

.cell-status {
  text-align: center;
}

.cell-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  padding-right: 12px;
  gap: 3px;
}

.sort-button {
  display: inline-flex;
  align-items: center;
  padding: 0;
  gap: 4px;
  color: inherit;
  background: transparent;
  font-size: inherit;
  font-weight: inherit;
  letter-spacing: inherit;
  cursor: pointer;
  transition: color 150ms ease;
}

.sort-button:hover {
  color: var(--text);
}

.sort-button.is-sorted {
  color: var(--text-secondary);
}

.sort-button.is-right {
  justify-content: flex-end;
  margin-left: auto;
}

.sort-button svg {
  opacity: 0.55;
}

.sort-button.is-sorted svg {
  color: var(--accent);
  opacity: 1;
}

.table-body {
  position: relative;
  width: 100%;
}

.table-row {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 58px;
  border-bottom: 1px solid var(--border);
  background: var(--surface);
  transition:
    background 140ms ease,
    box-shadow 140ms ease;
  will-change: transform;
}

.table-row:hover {
  z-index: 1;
  background: var(--surface-muted);
}

.table-row.is-match {
  box-shadow: inset 2px 0 0 var(--accent);
}

.table-row.is-mismatch {
  background: var(--danger-soft);
  box-shadow: inset 2px 0 0 var(--danger);
}

.table-row.is-mismatch:hover {
  background: rgba(204, 75, 75, 0.14);
}

.seq-number {
  color: var(--text-tertiary);
  font-family: var(--font-mono);
  font-size: 10px;
  font-variant-numeric: tabular-nums;
  opacity: 0.78;
}

.cell-name {
  padding-left: 8px;
}

.file-name {
  overflow: hidden;
  color: var(--text);
  font-size: 12px;
  font-weight: 600;
  line-height: 1.4;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.file-path {
  margin-top: 2px;
  overflow: hidden;
  color: var(--text-tertiary);
  font-size: 10px;
  line-height: 1.35;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hash-text {
  display: block;
  overflow: hidden;
  padding: 4px 6px;
  margin: 0 -6px;
  border-radius: 5px;
  color: var(--text-secondary);
  font-size: 10px;
  letter-spacing: -0.015em;
  line-height: 1.5;
  text-overflow: ellipsis;
  white-space: nowrap;
  transition:
    color 140ms ease,
    background 140ms ease;
}

.hash-text.is-hit {
  color: var(--accent-strong);
  background: var(--accent-soft);
}

.hash-text.is-miss {
  color: var(--danger-strong);
  background: rgba(204, 75, 75, 0.13);
}

.status-stack {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
}

.status-pill {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 19px;
  min-width: 48px;
  padding: 0 7px;
  gap: 4px;
  border-radius: 5px;
  font-size: 9.5px;
  font-weight: 600;
  line-height: 1;
  white-space: nowrap;
}

.status-pill.tone-pending {
  color: var(--text-tertiary);
  background: var(--surface-sunken);
}

.status-pill.tone-processing {
  color: var(--info);
  background: var(--info-soft);
}

.status-pill.tone-success {
  color: var(--success);
  background: var(--success-soft);
}

.status-pill.tone-error {
  color: var(--danger);
  background: var(--danger-soft);
}

.status-spinner {
  width: 8px;
  height: 8px;
  border: 1.2px solid currentColor;
  border-right-color: transparent;
  border-radius: 50%;
  animation: spin 0.7s linear infinite;
}

.match-pill {
  font-size: 9px;
  font-weight: 600;
  line-height: 1.1;
}

.match-pill.is-hit {
  color: var(--success);
}

.match-pill.is-miss {
  color: var(--danger);
}

.copy-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 41px;
  height: 24px;
  padding: 0;
  gap: 3px;
  border: 1px solid var(--border);
  border-radius: 5px;
  color: var(--text-secondary);
  background: var(--surface);
  font-size: 9px;
  font-weight: 600;
  cursor: pointer;
  transition:
    color 140ms ease,
    border-color 140ms ease,
    background 140ms ease;
}

.copy-button:hover:not(:disabled) {
  color: var(--accent-strong);
  border-color: var(--accent-line);
  background: var(--accent-softer);
}

.copy-button.is-sha {
  width: 59px;
}

.copy-button:disabled {
  cursor: not-allowed;
  opacity: 0.36;
}

.remove-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 25px;
  height: 24px;
  padding: 0;
  border: 1px solid transparent;
  border-radius: 5px;
  color: var(--text-secondary);
  background: transparent;
  cursor: pointer;
  transition:
    color 140ms ease,
    border-color 140ms ease,
    background 140ms ease;
}

.remove-button:hover:not(:disabled) {
  color: var(--danger);
  border-color: rgba(204, 75, 75, 0.18);
  background: var(--danger-soft);
}

.remove-button:disabled {
  cursor: not-allowed;
  opacity: 0.26;
}

.empty-state {
  position: absolute;
  inset: 38px 0 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 22px;
  background: var(--surface);
  text-align: center;
}

.empty-icon {
  display: grid;
  width: 50px;
  height: 50px;
  margin-bottom: 11px;
  border: 1px solid var(--border);
  border-radius: 15px;
  color: var(--text-tertiary);
  background: var(--surface-muted);
  box-shadow: var(--shadow-xs);
  place-items: center;
}

.empty-title {
  font-family: var(--font-display);
  font-size: 12.5px;
  font-weight: 650;
}

.empty-desc {
  max-width: 360px;
  margin-top: 4px;
  color: var(--text-tertiary);
  font-size: 10.5px;
  line-height: 1.6;
}

.empty-action {
  margin-top: 13px;
}

@media (max-width: 1100px) {
  .table-grid {
    grid-template-columns:
      44px minmax(200px, 1.4fr) 78px minmax(170px, 1fr)
      minmax(200px, 1.1fr) 98px 150px;
  }

  .table-canvas {
    min-width: 968px;
  }

  .cell {
    padding: 0 7px;
  }

  .copy-button {
    width: 39px;
  }

  .copy-button.is-sha {
    width: 57px;
  }
}
</style>
