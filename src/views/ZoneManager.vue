<script setup lang="ts">
import { ref } from "vue";
import { useZonesStore } from "../stores/zones";
import type { Zone } from "../api/tauri";
import ScreenPreview from "../components/ScreenPreview.vue";
import ZoneCard from "../components/ZoneCard.vue";
import WindowPicker from "../components/WindowPicker.vue";

const store = useZonesStore();
const showAdd = ref(false);
const showPicker = ref(false);
const newEdge = ref<Zone["edge"]>("Left");
const newSize = ref(400);
const newName = ref("");

const defaultColors: Record<Zone["edge"], string> = {
  Left: "#89b4fa",
  Right: "#a6e3a1",
  Top: "#f9e2af",
  Bottom: "#cba6f7",
};

async function addZone() {
  await store.createZone(
    newEdge.value,
    newSize.value,
    newName.value || undefined,
    defaultColors[newEdge.value],
  );
  showAdd.value = false;
  newName.value = "";
  newSize.value = 400;
}
</script>

<template>
  <div class="zone-manager">
    <ScreenPreview />

    <div class="zone-list">
      <div class="section-header">
        <h3>Zones</h3>
        <div class="header-actions">
          <button
            class="primary"
            v-if="store.allZones.length > 0"
            @click="showPicker = true"
          >
            Pin Window
          </button>
          <button
            class="primary"
            v-if="store.availableEdges.length > 0 && !showAdd"
            @click="
              showAdd = true;
              newEdge = store.availableEdges[0];
            "
          >
            + Add Zone
          </button>
        </div>
      </div>

      <div v-if="showAdd" class="add-form">
        <select v-model="newEdge">
          <option
            v-for="edge in store.availableEdges"
            :key="edge"
            :value="edge"
          >
            {{ edge }}
          </option>
        </select>
        <input v-model="newName" placeholder="Name (optional)" />
        <label>
          {{ newSize }}px
          <input
            type="range"
            v-model.number="newSize"
            min="100"
            max="2000"
            step="10"
          />
        </label>
        <div class="add-actions">
          <button class="primary" @click="addZone">Create</button>
          <button class="ghost" @click="showAdd = false">Cancel</button>
        </div>
      </div>

      <ZoneCard
        v-for="zone in store.allZones"
        :key="zone.id"
        :zone="zone"
      />

      <p v-if="store.allZones.length === 0 && !showAdd" class="empty">
        No zones configured. Click "Add Zone" to reserve a screen edge.
      </p>
    </div>

    <WindowPicker v-if="showPicker" @close="showPicker = false" />
  </div>
</template>

<style scoped>
.zone-manager {
  display: flex;
  flex-direction: column;
  gap: 16px;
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
.header-actions {
  display: flex;
  gap: 6px;
}
.add-form {
  background: var(--bg-secondary);
  border: 1px solid var(--accent);
  border-radius: var(--radius);
  padding: 12px;
  margin-bottom: 8px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.add-form label {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  color: var(--text-secondary);
}
.add-form input[type="range"] {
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
