<script setup lang="ts">
import { ref } from "vue";
import type { Zone } from "../api/tauri";
import { useZonesStore } from "../stores/zones";

const props = defineProps<{ zone: Zone }>();
const store = useZonesStore();

const editing = ref(false);
const editName = ref(props.zone.name);
const editSize = ref(props.zone.size);

async function toggleEnabled() {
  await store.updateZone(props.zone.id, { enabled: !props.zone.enabled });
}

async function saveEdit() {
  await store.updateZone(props.zone.id, {
    name: editName.value,
    size: editSize.value,
  });
  editing.value = false;
}

async function remove() {
  await store.deleteZone(props.zone.id);
}
</script>

<template>
  <div class="zone-card" :class="{ disabled: !zone.enabled }">
    <div class="zone-header">
      <div class="color-dot" :style="{ backgroundColor: zone.color }"></div>
      <template v-if="!editing">
        <span class="zone-name">{{ zone.name }}</span>
        <span class="zone-edge">({{ zone.edge }})</span>
      </template>
      <template v-else>
        <input
          v-model="editName"
          class="name-input"
          @keyup.enter="saveEdit"
        />
      </template>
      <div class="zone-actions">
        <div
          class="toggle"
          :class="{ active: zone.enabled }"
          @click="toggleEnabled"
        ></div>
        <button class="ghost" @click="editing = !editing">
          {{ editing ? "Cancel" : "Edit" }}
        </button>
        <button class="danger" @click="remove">Delete</button>
      </div>
    </div>
    <div v-if="editing" class="zone-edit">
      <label>
        Size: {{ editSize }}px
        <input
          type="range"
          v-model.number="editSize"
          min="100"
          max="2000"
          step="10"
        />
      </label>
      <button class="primary" @click="saveEdit">Save</button>
    </div>
    <div v-else class="zone-info">
      <span>{{ zone.size }}px</span>
    </div>
  </div>
</template>

<style scoped>
.zone-card {
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 12px;
  margin-bottom: 8px;
}
.zone-card.disabled {
  opacity: 0.5;
}
.zone-header {
  display: flex;
  align-items: center;
  gap: 8px;
}
.color-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  flex-shrink: 0;
}
.zone-name {
  font-weight: 600;
}
.zone-edge {
  color: var(--text-muted);
  font-size: 12px;
}
.zone-actions {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 6px;
}
.name-input {
  width: 120px;
}
.zone-edit {
  margin-top: 10px;
  display: flex;
  align-items: center;
  gap: 12px;
}
.zone-edit label {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: var(--text-secondary);
}
.zone-edit input[type="range"] {
  flex: 1;
}
.zone-info {
  margin-top: 6px;
  font-size: 12px;
  color: var(--text-muted);
}
</style>
