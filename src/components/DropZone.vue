<script setup lang="ts">
import { computed } from "vue";
import {
  FileStack,
  LoaderCircle,
  LockKeyhole,
  Sparkles,
  UploadCloud,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";
import { formatBytes } from "@/utils/format";

const store = useHashStore();

const disabled = computed(() => store.running || store.scanning);

const title = computed(() => {
  if (store.scanning) {
    return "正在扫描所选路径…";
  }
  if (store.totalCount > 0) {
    return `已添加 ${store.totalCount} 个文件`;
  }
  return "拖拽文件或文件夹到窗口";
});

const subtitle = computed(() => {
  if (store.scanning) {
    return "正在递归读取目录，并自动过滤不可读取项";
  }
  if (store.totalCount > 0) {
    return "继续拖拽或点击此处添加更多文件，重复文件会自动去重";
  }
  return "支持递归扫描子目录，自动跳过软链接、目录与无权限文件";
});

function onActivate(): void {
  if (disabled.value) {
    return;
  }
  void store.pickFiles();
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === "Enter" || event.key === " ") {
    event.preventDefault();
    onActivate();
  }
}
</script>

<template>
  <section
    class="drop-zone"
    :class="{ 'is-disabled': disabled, 'has-files': store.totalCount > 0 }"
    role="button"
    :tabindex="disabled ? -1 : 0"
    :aria-disabled="disabled"
    aria-label="添加要校验的文件或文件夹"
    @click="onActivate"
    @keydown="onKeydown">
    <div class="drop-icon">
      <LoaderCircle v-if="store.scanning" class="spin" :size="22" :stroke-width="1.9" />
      <FileStack v-else-if="store.totalCount > 0" :size="22" :stroke-width="1.65" />
      <UploadCloud v-else :size="23" :stroke-width="1.65" />
    </div>

    <div class="drop-copy">
      <div class="drop-title">
        {{ title }}
        <span v-if="store.totalCount > 0" class="size-chip">
          {{ formatBytes(store.totalSize) }}
        </span>
      </div>
      <div class="drop-subtitle">{{ subtitle }}</div>
    </div>

    <div class="drop-features">
      <span class="feature">
        <LockKeyhole :size="12" :stroke-width="1.9" />
        本地处理
      </span>
      <span class="feature">
        <Sparkles :size="12" :stroke-width="1.9" />
        流式读取
      </span>
      <span class="feature algorithm">MD5 + SHA256</span>
    </div>
  </section>
</template>

<style scoped>
.drop-zone {
  position: relative;
  display: flex;
  flex: none;
  align-items: center;
  min-height: 78px;
  padding: 0 20px;
  gap: 14px;
  overflow: hidden;
  border: 1px dashed var(--border-strong);
  border-radius: var(--radius-lg);
  background:
    linear-gradient(115deg, var(--accent-softer), transparent 38%),
    var(--surface);
  cursor: pointer;
  transition:
    border-color 180ms ease,
    background 180ms ease,
    box-shadow 180ms ease;
}

.drop-zone::after {
  position: absolute;
  right: -28px;
  bottom: -66px;
  width: 210px;
  height: 160px;
  border-radius: 50%;
  content: "";
  background: radial-gradient(
    circle,
    var(--accent-soft) 0%,
    transparent 68%
  );
  pointer-events: none;
}

.drop-zone:hover:not(.is-disabled) {
  border-color: var(--accent);
  background:
    linear-gradient(115deg, var(--accent-soft), transparent 42%),
    var(--surface);
  box-shadow: inset 0 0 0 1px var(--accent-softer);
}

.drop-zone:focus-visible {
  outline-offset: -3px;
}

.drop-zone.is-disabled {
  cursor: default;
}

.drop-zone.has-files {
  border-style: solid;
  border-color: var(--border);
}

.drop-icon {
  display: grid;
  width: 44px;
  height: 44px;
  flex: none;
  border: 1px solid var(--accent-line);
  border-radius: 13px;
  color: var(--accent);
  background: var(--surface);
  box-shadow: var(--shadow-xs);
  place-items: center;
}

.has-files .drop-icon {
  color: var(--accent-strong);
  background: var(--accent-soft);
}

.drop-copy {
  min-width: 0;
}

.drop-title {
  display: flex;
  align-items: center;
  gap: 8px;
  font-family: var(--font-display);
  font-size: 13.5px;
  font-weight: 650;
  line-height: 1.4;
}

.size-chip {
  padding: 1px 7px;
  border-radius: 999px;
  color: var(--accent-strong);
  background: var(--accent-soft);
  font-family: var(--font-mono);
  font-size: 10px;
  font-weight: 600;
}

.drop-subtitle {
  margin-top: 3px;
  overflow: hidden;
  color: var(--text-tertiary);
  font-size: 11px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.drop-features {
  position: relative;
  z-index: 1;
  display: flex;
  flex: none;
  align-items: center;
  margin-left: auto;
  gap: 6px;
}

.feature {
  display: inline-flex;
  align-items: center;
  height: 24px;
  padding: 0 8px;
  gap: 4px;
  border: 1px solid var(--border);
  border-radius: 6px;
  color: var(--text-tertiary);
  background: var(--surface-muted);
  font-size: 9.5px;
  font-weight: 500;
  letter-spacing: 0.01em;
  white-space: nowrap;
}

.feature.algorithm {
  color: var(--text-secondary);
  border-color: var(--border);
  font-family: var(--font-mono);
  font-size: 9px;
}

@media (max-width: 1080px) {
  .drop-features {
    display: none;
  }
}

@media (max-width: 720px) {
  .drop-zone {
    padding: 0 14px;
  }

  .drop-title {
    font-size: 12.5px;
  }

  .size-chip {
    display: none;
  }
}
</style>
