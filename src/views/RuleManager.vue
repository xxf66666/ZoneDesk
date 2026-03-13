<script setup lang="ts">
import { ref } from "vue";
import { useRulesStore } from "../stores/rules";
import { useZonesStore } from "../stores/zones";
import type { Rule } from "../api/tauri";
import RuleRow from "../components/RuleRow.vue";

const rulesStore = useRulesStore();
const zonesStore = useZonesStore();

const showAdd = ref(false);
const newMatchType = ref<Rule["match_type"]>("Exe");
const newPattern = ref("");
const newZoneId = ref("");

async function addRule() {
  if (!newPattern.value || !newZoneId.value) return;
  await rulesStore.addRule({
    zone_id: newZoneId.value,
    match_type: newMatchType.value,
    pattern: newPattern.value,
  });
  showAdd.value = false;
  newPattern.value = "";
}
</script>

<template>
  <div class="rule-manager">
    <div class="section-header">
      <h3>Rules</h3>
      <button
        class="primary"
        v-if="zonesStore.allZones.length > 0 && !showAdd"
        @click="
          showAdd = true;
          newZoneId = zonesStore.allZones[0]?.id ?? '';
        "
      >
        + Add Rule
      </button>
    </div>

    <div v-if="showAdd" class="add-form">
      <div class="form-row">
        <label
          >Match by:
          <select v-model="newMatchType">
            <option value="Exe">Exe name</option>
            <option value="Title">Window title</option>
            <option value="Class">Window class</option>
          </select>
        </label>
        <label
          >Pattern:
          <input
            v-model="newPattern"
            placeholder="e.g. WindowsTerminal.exe or *Terminal*"
          />
        </label>
      </div>
      <div class="form-row">
        <label
          >Target zone:
          <select v-model="newZoneId">
            <option
              v-for="zone in zonesStore.allZones"
              :key="zone.id"
              :value="zone.id"
            >
              {{ zone.name }} ({{ zone.edge }})
            </option>
          </select>
        </label>
      </div>
      <div class="add-actions">
        <button
          class="primary"
          @click="addRule"
          :disabled="!newPattern || !newZoneId"
        >
          Create
        </button>
        <button class="ghost" @click="showAdd = false">Cancel</button>
      </div>
    </div>

    <RuleRow
      v-for="(rule, index) in rulesStore.rules"
      :key="rule.id"
      :rule="rule"
      :index="index"
      :isFirst="index === 0"
      :isLast="index === rulesStore.rules.length - 1"
    />

    <p v-if="rulesStore.rules.length === 0 && !showAdd" class="empty">
      No rules configured. Rules auto-assign windows to zones by exe name,
      title, or class.
    </p>

    <p v-if="zonesStore.allZones.length === 0" class="empty">
      Create a zone first before adding rules.
    </p>
  </div>
</template>

<style scoped>
.rule-manager {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.section-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}
.section-header h3 {
  font-size: 16px;
  font-weight: 600;
}
.add-form {
  background: var(--bg-secondary);
  border: 1px solid var(--accent);
  border-radius: var(--radius);
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.form-row {
  display: flex;
  gap: 12px;
}
.form-row label {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--text-secondary);
}
.form-row input,
.form-row select {
  flex: 1;
}
.add-actions {
  display: flex;
  gap: 8px;
}
.empty {
  color: var(--text-muted);
  text-align: center;
  padding: 32px 0;
}
</style>
