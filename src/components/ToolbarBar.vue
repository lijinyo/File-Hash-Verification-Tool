<script setup lang="ts">
import { computed } from "vue";
import {
  Eraser,
  FolderOpen,
  FilePlus2,
  LoaderCircle,
  Play,
  Square,
} from "@lucide/vue";
import ExportMenu from "@/components/ExportMenu.vue";
import { useHashStore } from "@/stores/hashStore";

const store = useHashStore();

const busy = computed(() => store.running || store.scanning);

const startDisabled = computed(
  () => store.totalCount === 0 || store.running || store.scanning,
);

const clearDisabled = computed(
  () => store.totalCount === 0 || store.running || store.scanning,
);

const stopDisabled = computed(() => !store.running || store.stopping);
</script>

<template>
  <section class="toolbar app-card" aria-label="文件操作栏">
    <div class="toolbar-group">
      <button class="btn" type="button" :disabled="busy" @click="store.pickFiles()">
        <FilePlus2 :size="15" :stroke-width="2" />
        <span>选择文件</span>
      </button>

      <button class="btn" type="button" :disabled="busy" @click="store.pickFolder()">
        <FolderOpen :size="15" :stroke-width="2" />
        <span>选择文件夹</span>
      </button>

      <span class="toolbar-divider"></span>

      <button class="btn btn-primary start-btn" type="button" :disabled="startDisabled" @click="store.startHashing()">
        <LoaderCircle v-if="store.running" class="spin" :size="15" :stroke-width="2.2" />
        <Play v-else :size="14" :stroke-width="2.4" fill="currentColor" />
        <span>{{ store.running ? "校验中…" : "开始校验" }}</span>
      </button>

      <button class="btn btn-danger" type="button" :disabled="stopDisabled" @click="store.stopHashing()">
        <LoaderCircle v-if="store.stopping" class="spin" :size="14" :stroke-width="2.2" />
        <Square v-else :size="12" :stroke-width="2.2" fill="currentColor" />
        <span>{{ store.stopping ? "正在停止" : "停止" }}</span>
      </button>

      <span v-if="store.scanning" class="scanning-hint">
        <LoaderCircle class="spin" :size="13" :stroke-width="2" />
        正在扫描目录…
      </span>
    </div>

    <div class="toolbar-spacer"></div>

    <div class="toolbar-group right">
      <ExportMenu />

      <button class="btn btn-ghost clear-btn" type="button" :disabled="clearDisabled" @click="store.clearFiles()">
        <Eraser :size="15" :stroke-width="1.9" />
        <span>清空</span>
      </button>
    </div>
  </section>
</template>

<style scoped>
.toolbar {
  display: flex;
  flex: none;
  align-items: center;
  height: 54px;
  padding: 0 12px;
  gap: 10px;
}

.toolbar-group {
  display: flex;
  align-items: center;
  gap: 5px;
}

.toolbar-divider {
  width: 1px;
  height: 20px;
  margin: 0 5px;
  background: var(--border);
}

.start-btn {
  min-width: 104px;
  margin-left: 1px;
}

.start-btn svg {
  opacity: 0.95;
}

.scanning-hint {
  display: inline-flex;
  align-items: center;
  margin-left: 5px;
  gap: 5px;
  color: var(--text-tertiary);
  font-size: 10.5px;
  white-space: nowrap;
}

.toolbar-spacer {
  flex: 1;
}

.right {
  gap: 3px;
}

.clear-btn {
  color: var(--text-tertiary);
}

.clear-btn:hover:not(:disabled) {
  color: var(--danger);
  background: var(--danger-soft);
}

@media (max-width: 1100px) {
  .toolbar {
    padding: 0 9px;
    gap: 6px;
  }

  .toolbar-group {
    gap: 3px;
  }

  .btn {
    padding: 0 10px;
  }

  .scanning-hint {
    display: none;
  }
}

@media (max-width: 880px) {
  .toolbar-group .btn span {
    display: none;
  }

  .start-btn {
    min-width: 40px;
  }

  .btn {
    width: 36px;
    padding: 0;
  }
}
</style>
