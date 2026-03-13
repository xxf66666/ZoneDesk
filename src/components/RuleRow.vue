<script setup lang="ts">
import type { Rule } from "../api/tauri";
import { useZonesStore } from "../stores/zones";
import { useRulesStore } from "../stores/rules";

const props = defineProps<{
  rule: Rule;
  index: number;
  isFirst: boolean;
  isLast: boolean;
}>();

const zonesStore = useZonesStore();
const rulesStore = useRulesStore();

const zoneName =
  zonesStore.allZones.find((z) => z.id === props.rule.zone_id)?.name ??
  "Unknown";
</script>

<template>
  <div class="rule-row">
    <div class="rule-order">
      <button
        class="ghost"
        :disabled="isFirst"
        @click="rulesStore.moveRule(index, index - 1)"
      >
        ^
      </button>
      <button
        class="ghost"
        :disabled="isLast"
        @click="rulesStore.moveRule(index, index + 1)"
      >
        v
      </button>
    </div>
    <div class="rule-info">
      <span class="rule-match-type">{{ rule.match_type }}</span>
      <span class="rule-pattern">"{{ rule.pattern }}"</span>
      <span class="rule-arrow">-></span>
      <span class="rule-zone">{{ zoneName }}</span>
    </div>
    <button class="danger" @click="rulesStore.deleteRule(rule.id)">
      Delete
    </button>
  </div>
</template>

<style scoped>
.rule-row {
  display: flex;
  align-items: center;
  gap: 8px;
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 8px 12px;
  margin-bottom: 4px;
}
.rule-order {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.rule-order button {
  padding: 0 6px;
  font-size: 12px;
  line-height: 1;
}
.rule-info {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
}
.rule-match-type {
  background: var(--bg-tertiary);
  padding: 2px 6px;
  border-radius: var(--radius-sm);
  font-size: 11px;
  color: var(--accent);
}
.rule-pattern {
  font-family: monospace;
}
.rule-arrow {
  color: var(--text-muted);
}
.rule-zone {
  color: var(--success);
}
</style>
