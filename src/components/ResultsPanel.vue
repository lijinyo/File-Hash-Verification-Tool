<script setup lang="ts">
import { computed } from "vue";
import { ListFilter } from "@lucide/vue";
import ResultTable from "@/components/ResultTable.vue";
import { useHashStore } from "@/stores/hashStore";
import type { FilterMode } from "@/types";

const store = useHashStore();

interface FilterTab {
  key: FilterMode;
  label: string;
  count: number;
  disabled: boolean;
  title: string;
}

const tabs = computed<FilterTab[]>(() => [
  {
    key: "all",
    label: "全部",
    count: store.filterCounts.all,
    disabled: false,
    title: "显示全部结果",
  },
  {
    key: "success",
    label: "成功",
    count: store.filterCounts.success,
    disabled: false,
    title: "仅显示校验成功的文件",
  },
  {
    key: "error",
    label: "失败",
    count: store.filterCounts.error,
    disabled: false,
    title: "仅显示校验失败的文件",
  },
  {
    key: "mismatch",
    label: "不匹配",
    count: store.filterCounts.mismatch,
    disabled: !store.referenceActive,
    title: store.referenceActive
      ? "仅显示与参考哈希不一致的文件"
      : "粘贴参考哈希后可筛选",
  },
]);

function selectFilter(tab: FilterTab): void {
  if (tab.disabled) {
    return;
  }
  store.setFilter(tab.key);
}
</script>

<template>
  <section class="results-panel app-card" aria-label="校验结果">
    <header class="panel-header">
      <div class="panel-title-wrap">
        <span class="panel-title">校验结果</span>
        <span class="panel-count">{{ store.totalCount }}</span>
      </div>

      <div class="filter-tabs" role="tablist" aria-label="结果筛选">
        <span class="filter-hint">
          <ListFilter :size="12" :stroke-width="2" />
        </span>
        <button
          v-for="tab in tabs"
          :key="tab.key"
          class="filter-tab"
          :class="{ 'is-active': store.filter === tab.key }"
          type="button"
          role="tab"
          :aria-selected="store.filter === tab.key"
          :disabled="tab.disabled"
          :title="tab.title"
          @click="selectFilter(tab)">
          <span>{{ tab.label }}</span>
          <span class="tab-count">{{ tab.count }}</span>
        </button>
      </div>
    </header>

    <div class="table-wrap">
      <ResultTable />
    </div>

    <footer class="panel-footer">
      <span>
        显示 {{ store.filteredFiles.length }} / {{ store.totalCount }} 项
        <template v-if="store.filter !== 'all'">· 当前为筛选视图</template>
      </span>
      <span class="footer-tip">点击表头可按文件名、大小排序 · 支持千级文件流畅滚动</span>
    </footer>
  </section>
</template>

<style scoped>
.results-panel {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-height: 244px;
  overflow: hidden;
}

.panel-header {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  height: 50px;
  padding: 0 12px 0 16px;
  gap: 12px;
  border-bottom: 1px solid var(--border);
}

.panel-title-wrap {
  display: flex;
  align-items: center;
  min-width: 0;
  gap: 8px;
  white-space: nowrap;
}

.panel-title {
  font-family: var(--font-display);
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.005em;
}

.panel-count {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 21px;
  height: 18px;
  padding: 0 5px;
  border-radius: 5px;
  color: var(--text-tertiary);
  background: var(--surface-sunken);
  font-family: var(--font-mono);
  font-size: 9.5px;
  font-weight: 600;
}

.filter-tabs {
  display: flex;
  align-items: center;
  padding: 3px;
  gap: 2px;
  border: 1px solid var(--border);
  border-radius: 9px;
  background: var(--surface-muted);
}

.filter-hint {
  display: grid;
  width: 21px;
  height: 22px;
  color: var(--text-tertiary);
  place-items: center;
}

.filter-tab {
  display: inline-flex;
  align-items: center;
  height: 24px;
  padding: 0 8px;
  gap: 5px;
  border-radius: 6px;
  color: var(--text-tertiary);
  background: transparent;
  font-size: 10.5px;
  font-weight: 550;
  cursor: pointer;
  transition:
    color 150ms ease,
    background 150ms ease,
    box-shadow 150ms ease;
}

.filter-tab:hover:not(:disabled):not(.is-active) {
  color: var(--text-secondary);
  background: var(--surface-hover);
}

.filter-tab.is-active {
  color: var(--text);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
}

.filter-tab:disabled {
  cursor: not-allowed;
  opacity: 0.38;
}

.tab-count {
  font-family: var(--font-mono);
  font-size: 9px;
  opacity: 0.62;
}

.table-wrap {
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.panel-footer {
  display: flex;
  flex: none;
  align-items: center;
  justify-content: space-between;
  height: 28px;
  padding: 0 16px;
  gap: 16px;
  border-top: 1px solid var(--border);
  color: var(--text-tertiary);
  background: var(--surface-muted);
  font-size: 10px;
}

.footer-tip {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  opacity: 0.85;
}

@media (max-width: 820px) {
  .filter-hint {
    display: none;
  }

  .filter-tab {
    padding: 0 6px;
  }

  .footer-tip {
    display: none;
  }
}
</style>
