<script setup lang="ts">
import { computed } from "vue";
import {
  CircleAlert,
  CircleCheck,
  Hash,
  LoaderCircle,
  Square,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";
import {
  formatElapsed,
  formatPercent,
  formatSpeed,
} from "@/utils/format";

const store = useHashStore();

const meta = computed(() => {
  switch (store.phase) {
    case "scanning":
      return { label: "扫描文件", tone: "info", icon: "loader" };
    case "running":
      return { label: "校验中", tone: "active", icon: "loader" };
    case "stopping":
      return { label: "正在停止", tone: "warning", icon: "loader" };
    case "completed":
      return { label: "校验完成", tone: "success", icon: "check" };
    case "failed":
      return { label: "存在失败项", tone: "danger", icon: "alert" };
    case "cancelled":
      return { label: "已停止", tone: "neutral", icon: "stop" };
    default:
      return { label: "准备就绪", tone: "neutral", icon: "hash" };
  }
});

const currentFile = computed(() => {
  if (store.activeFiles.length === 0) {
    return "";
  }
  const extra = store.activeFiles.length > 1 ? ` 等 ${store.activeFiles.length} 个文件` : "";
  return `${store.activeFiles[0]}${extra}`;
});

const detail = computed(() => {
  if (store.phase === "running" || store.phase === "stopping") {
    const speed = formatSpeed(store.speed);
    const elapsed = store.elapsedMs > 0 ? formatElapsed(store.elapsedMs) : "";
    return [speed !== "—" ? speed : "", elapsed].filter(Boolean).join(" · ");
  }
  if (store.phase === "scanning") {
    return "正在建立文件列表";
  }
  if (store.phase === "completed") {
    return `耗时 ${formatElapsed(store.elapsedMs)} · 结果已就绪`;
  }
  if (store.phase === "failed") {
    return "失败文件已单独标记，不影响其余结果";
  }
  if (store.phase === "cancelled") {
    return "未完成的文件已恢复为等待状态";
  }
  if (store.totalCount === 0) {
    return "添加文件后即可开始计算";
  }
  return "文件已就绪，等待开始";
});

const mismatchDisplay = computed(() =>
  store.referenceActive ? String(store.mismatchCount) : "—",
);
</script>

<template>
  <section class="stats-bar app-card" aria-label="全局进度与统计">
    <div class="progress-area">
      <div class="progress-head">
        <span class="phase-pill" :class="`tone-${meta.tone}`">
          <LoaderCircle v-if="meta.icon === 'loader'" class="spin" :size="11" :stroke-width="2.2" />
          <CircleCheck v-else-if="meta.icon === 'check'" :size="11" :stroke-width="2.2" />
          <CircleAlert v-else-if="meta.icon === 'alert'" :size="11" :stroke-width="2.2" />
          <Square v-else-if="meta.icon === 'stop'" :size="9" :stroke-width="2.2" fill="currentColor" />
          <Hash v-else :size="11" :stroke-width="2.2" />
          {{ meta.label }}
        </span>

        <span v-if="currentFile" class="current-file" :title="currentFile">
          {{ currentFile }}
        </span>
        <span v-else class="progress-detail">{{ detail }}</span>

        <span class="progress-percent mono">
          {{ formatPercent(store.progressPercent) }}
        </span>
      </div>

      <div
        class="progress-track"
        :class="{ 'is-active': store.running || store.scanning }"
        role="progressbar"
        :aria-valuenow="Math.round(store.progressPercent)"
        aria-valuemin="0"
        aria-valuemax="100">
        <div class="progress-fill" :style="{ width: `${store.progressPercent}%` }"></div>
      </div>

      <div v-if="currentFile" class="progress-foot">
        <span class="progress-detail">{{ detail }}</span>
        <span class="progress-sep"></span>
        <span class="progress-detail">{{ store.completedCount }} / {{ store.totalCount }} 个文件</span>
      </div>
    </div>

    <div class="stat-divider" aria-hidden="true"></div>

    <div class="stat-grid">
      <div class="stat-item">
        <span class="stat-label">总文件</span>
        <strong class="stat-value">{{ store.totalCount }}</strong>
      </div>
      <div class="stat-item">
        <span class="stat-label">已完成</span>
        <strong class="stat-value is-success">{{ store.completedCount }}</strong>
      </div>
      <div class="stat-item">
        <span class="stat-label">失败</span>
        <strong class="stat-value" :class="{ 'is-danger': store.failedCount > 0 }">
          {{ store.failedCount }}
        </strong>
      </div>
      <div class="stat-item">
        <span class="stat-label">不匹配</span>
        <strong class="stat-value" :class="{ 'is-danger': store.mismatchCount > 0 }">
          {{ mismatchDisplay }}
        </strong>
      </div>
    </div>
  </section>
</template>

<style scoped>
.stats-bar {
  display: flex;
  flex: none;
  align-items: stretch;
  min-height: 78px;
  padding: 12px 16px;
  gap: 18px;
}

.progress-area {
  display: flex;
  flex: 1;
  flex-direction: column;
  justify-content: center;
  min-width: 0;
}

.progress-head {
  display: flex;
  align-items: center;
  min-width: 0;
  gap: 8px;
}

.phase-pill {
  display: inline-flex;
  align-items: center;
  height: 21px;
  flex: none;
  padding: 0 7px;
  gap: 4px;
  border-radius: 5px;
  color: var(--text-secondary);
  background: var(--surface-sunken);
  font-size: 9.5px;
  font-weight: 650;
  letter-spacing: 0.01em;
}

.phase-pill.tone-active {
  color: var(--accent-strong);
  background: var(--accent-soft);
}

.phase-pill.tone-success {
  color: var(--success);
  background: var(--success-soft);
}

.phase-pill.tone-danger {
  color: var(--danger);
  background: var(--danger-soft);
}

.phase-pill.tone-warning {
  color: var(--warning);
  background: var(--warning-soft);
}

.phase-pill.tone-info {
  color: var(--info);
  background: var(--info-soft);
}

.current-file {
  min-width: 0;
  overflow: hidden;
  color: var(--text-secondary);
  font-size: 10.5px;
  font-weight: 500;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.progress-detail {
  overflow: hidden;
  color: var(--text-tertiary);
  font-size: 10px;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.progress-percent {
  flex: none;
  margin-left: auto;
  color: var(--text-secondary);
  font-size: 10.5px;
  font-weight: 600;
}

.progress-track {
  position: relative;
  height: 5px;
  margin-top: 8px;
  overflow: hidden;
  border-radius: 999px;
  background: var(--surface-sunken);
}

.progress-fill {
  position: relative;
  height: 100%;
  border-radius: inherit;
  background: linear-gradient(
    90deg,
    var(--accent-strong),
    var(--accent-bright)
  );
  transition: width 240ms var(--ease-out);
}

.is-active .progress-fill::after {
  position: absolute;
  inset: 0;
  content: "";
  background: linear-gradient(
    90deg,
    transparent,
    rgba(255, 255, 255, 0.32),
    transparent
  );
  animation: progress-sheen 1.8s ease-in-out infinite;
  transform: translateX(-100%);
}

.progress-foot {
  display: flex;
  align-items: center;
  margin-top: 5px;
  gap: 6px;
}

.progress-sep {
  width: 2px;
  height: 2px;
  border-radius: 50%;
  background: var(--text-tertiary);
  opacity: 0.55;
}

.stat-divider {
  width: 1px;
  flex: none;
  margin: 2px 0;
  background: var(--border);
}

.stat-grid {
  display: flex;
  flex: none;
  align-items: center;
  gap: 1px;
}

.stat-item {
  display: flex;
  flex-direction: column;
  justify-content: center;
  min-width: 62px;
  padding: 0 12px;
  gap: 2px;
}

.stat-label {
  color: var(--text-tertiary);
  font-size: 9.5px;
  font-weight: 500;
  letter-spacing: 0.03em;
}

.stat-value {
  font-family: var(--font-display);
  font-size: 19px;
  font-weight: 680;
  font-variant-numeric: tabular-nums;
  letter-spacing: -0.02em;
  line-height: 1.1;
}

.stat-value.is-success {
  color: var(--success);
}

.stat-value.is-danger {
  color: var(--danger);
}

@keyframes progress-sheen {
  0% {
    transform: translateX(-100%);
  }
  60%,
  100% {
    transform: translateX(100%);
  }
}

@media (max-width: 1100px) {
  .stats-bar {
    gap: 12px;
    padding: 11px 13px;
  }

  .stat-item {
    min-width: 52px;
    padding: 0 8px;
  }

  .stat-value {
    font-size: 17px;
  }
}

@media (max-width: 850px) {
  .stat-item:nth-child(1) {
    display: none;
  }

  .progress-foot {
    display: none;
  }
}
</style>
