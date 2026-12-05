<script setup lang="ts">
import { computed } from "vue";
import {
  CircleAlert,
  CircleCheck,
  Fingerprint,
  X,
} from "@lucide/vue";
import { useHashStore } from "@/stores/hashStore";

const store = useHashStore();

const badge = computed(() => {
  switch (store.referenceKind) {
    case "md5":
      return { label: "MD5", tone: "valid" };
    case "sha256":
      return { label: "SHA256", tone: "valid" };
    case "invalid":
      return { label: "格式不符", tone: "invalid" };
    default:
      return { label: "自动识别", tone: "idle" };
  }
});

const summaryTone = computed(() => {
  if (store.referenceKind === "invalid") {
    return "danger";
  }
  if (!store.referenceActive) {
    return "idle";
  }
  if (store.mismatchCount > 0) {
    return "danger";
  }
  if (store.matchedCount > 0 && store.completedCount === store.matchedCount) {
    return "success";
  }
  return "info";
});

const summaryIcon = computed(() => summaryTone.value);
</script>

<template>
  <section class="reference-panel app-card" aria-label="哈希比对">
    <div class="ref-label">
      <span class="ref-icon">
        <Fingerprint :size="17" :stroke-width="1.8" />
      </span>
      <span class="ref-label-copy">
        <strong>哈希比对</strong>
        <small>粘贴参考值自动识别算法</small>
      </span>
    </div>

    <div
      class="ref-input-wrap"
      :class="{
        'is-valid': badge.tone === 'valid',
        'is-invalid': badge.tone === 'invalid',
      }">
      <input
        v-model="store.referenceInput"
        class="ref-input mono"
        type="text"
        autocomplete="off"
        autocapitalize="off"
        spellcheck="false"
        aria-label="参考哈希值"
        placeholder="粘贴 MD5（32 位）或 SHA256（64 位）参考值…" />
      <span class="ref-badge" :class="`tone-${badge.tone}`">
        {{ badge.label }}
      </span>
      <button
        v-if="store.referenceInput"
        class="ref-clear"
        type="button"
        title="清空参考值"
        aria-label="清空参考值"
        @click="store.referenceInput = ''">
        <X :size="13" :stroke-width="2" />
      </button>
    </div>

    <div class="ref-summary" :class="`tone-${summaryTone}`">
      <CircleAlert v-if="summaryIcon === 'danger'" :size="14" :stroke-width="2" />
      <CircleCheck v-else-if="summaryIcon === 'success'" :size="14" :stroke-width="2" />
      <Fingerprint v-else :size="14" :stroke-width="1.8" />
      <span>{{ store.matchSummary }}</span>
      <span v-if="store.referenceActive && store.completedCount > 0" class="ref-match-count">
        {{ store.matchedCount }} / {{ store.completedCount }}
      </span>
    </div>
  </section>
</template>

<style scoped>
.reference-panel {
  display: flex;
  flex: none;
  align-items: center;
  min-height: 54px;
  padding: 0 14px;
  gap: 14px;
}

.ref-label {
  display: flex;
  flex: none;
  align-items: center;
  gap: 8px;
}

.ref-icon {
  display: grid;
  width: 30px;
  height: 30px;
  border-radius: 8px;
  color: var(--text-secondary);
  background: var(--surface-sunken);
  place-items: center;
}

.ref-label-copy {
  display: flex;
  flex-direction: column;
  white-space: nowrap;
}

.ref-label-copy strong {
  font-size: 11.5px;
  font-weight: 650;
}

.ref-label-copy small {
  margin-top: 1px;
  color: var(--text-tertiary);
  font-size: 9.5px;
}

.ref-input-wrap {
  display: flex;
  flex: 1;
  align-items: center;
  height: 34px;
  min-width: 160px;
  padding: 0 6px 0 10px;
  gap: 7px;
  border: 1px solid var(--border);
  border-radius: 9px;
  background: var(--surface-muted);
  transition:
    border-color 160ms ease,
    background 160ms ease,
    box-shadow 160ms ease;
}

.ref-input-wrap:focus-within {
  border-color: var(--border-focus);
  background: var(--surface);
  box-shadow: 0 0 0 3px var(--accent-softer);
}

.ref-input-wrap.is-valid {
  border-color: var(--accent-line);
  background: var(--accent-softer);
}

.ref-input-wrap.is-invalid {
  border-color: rgba(204, 75, 75, 0.35);
  background: var(--danger-soft);
}

.ref-input {
  width: 100%;
  min-width: 0;
  height: 100%;
  padding: 0;
  border: 0;
  outline: none;
  color: var(--text);
  background: transparent;
  font-size: 11px;
  letter-spacing: 0.015em;
}

.ref-input::placeholder {
  color: var(--text-tertiary);
  font-family: var(--font-sans);
  font-size: 10.5px;
  letter-spacing: 0;
}

.ref-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 21px;
  min-width: 50px;
  flex: none;
  padding: 0 6px;
  border-radius: 5px;
  font-family: var(--font-mono);
  font-size: 9px;
  font-weight: 600;
  letter-spacing: 0.02em;
}

.ref-badge.tone-idle {
  color: var(--text-tertiary);
  background: var(--surface-sunken);
  font-family: var(--font-sans);
  font-weight: 500;
}

.ref-badge.tone-valid {
  color: var(--accent-strong);
  background: var(--accent-soft);
}

.ref-badge.tone-invalid {
  color: var(--danger);
  background: var(--danger-soft);
  font-family: var(--font-sans);
  font-weight: 600;
}

.ref-clear {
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

.ref-clear:hover {
  color: var(--text);
  background: var(--surface-hover);
}

.ref-summary {
  display: flex;
  flex: none;
  align-items: center;
  max-width: 230px;
  gap: 5px;
  color: var(--text-tertiary);
  font-size: 10.5px;
  white-space: nowrap;
}

.ref-summary.tone-success {
  color: var(--success);
}

.ref-summary.tone-danger {
  color: var(--danger);
}

.ref-summary.tone-info {
  color: var(--info);
}

.ref-match-count {
  padding-left: 5px;
  border-left: 1px solid currentColor;
  font-family: var(--font-mono);
  font-size: 9px;
  opacity: 0.7;
}

@media (max-width: 1050px) {
  .ref-label-copy small {
    display: none;
  }

  .ref-summary {
    display: none;
  }
}

@media (max-width: 760px) {
  .ref-label {
    display: none;
  }

  .reference-panel {
    padding: 0 8px;
  }
}
</style>
