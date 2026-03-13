<script setup lang="ts">
import { ref, onMounted } from "vue";
import { api, type WindowInfo } from "../api/tauri";
import { useZonesStore } from "../stores/zones";

const emit = defineEmits<{
  close: [];
}>();

const zonesStore = useZonesStore();
const windows = ref<WindowInfo[]>([]);
const selectedHwnd = ref<number | null>(null);
const selectedZoneId = ref("");
const loading = ref(true);
const error = ref("");

onMounted(async () => {
  try {
    windows.value = await api.listWindows();
    if (zonesStore.allZones.length > 0) {
      selectedZoneId.value = zonesStore.allZones[0].id;
    }
  } catch (e) {
    error.value = String(e);
  }
  loading.value = false;
});

async function pinSelected() {
  if (selectedHwnd.value === null || !selectedZoneId.value) return;
  try {
    await api.pinWindow(selectedHwnd.value, selectedZoneId.value);
    emit("close");
  } catch (e) {
    error.value = String(e);
  }
}
</script>

<template>
  <div class="window-picker-overlay" @click.self="emit('close')">
    <div class="window-picker">
      <h3>Pin Window to Zone</h3>
      <p v-if="loading">Loading windows...</p>
      <p v-if="error" class="error-msg">{{ error }}</p>
      <template v-if="!loading">
        <div class="window-list">
          <div
            v-for="win in windows"
            :key="win.hwnd"
            class="window-item"
            :class="{ selected: selectedHwnd === win.hwnd }"
            @click="selectedHwnd = win.hwnd"
          >
            <span class="win-title">{{ win.title }}</span>
            <span class="win-exe">{{ win.exe_name }}</span>
          </div>
        </div>
        <div class="picker-footer">
          <select v-model="selectedZoneId">
            <option
              v-for="zone in zonesStore.allZones"
              :key="zone.id"
              :value="zone.id"
            >
              {{ zone.name }} ({{ zone.edge }})
            </option>
          </select>
          <button
            class="primary"
            @click="pinSelected"
            :disabled="selectedHwnd === null || !selectedZoneId"
          >
            Pin
          </button>
          <button class="ghost" @click="emit('close')">Cancel</button>
        </div>
      </template>
    </div>
  </div>
</template>

<style scoped>
.window-picker-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.5);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}
.window-picker {
  background: var(--bg-primary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 16px;
  width: 480px;
  max-height: 400px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.window-picker h3 {
  font-size: 16px;
}
.error-msg {
  color: var(--danger);
  font-size: 13px;
}
.window-list {
  flex: 1;
  overflow-y: auto;
  max-height: 250px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
}
.window-item {
  padding: 8px 12px;
  cursor: pointer;
  display: flex;
  justify-content: space-between;
  border-bottom: 1px solid var(--border);
}
.window-item:last-child {
  border-bottom: none;
}
.window-item:hover {
  background: var(--bg-secondary);
}
.window-item.selected {
  background: var(--accent);
  color: var(--bg-primary);
}
.window-item.selected .win-exe {
  color: var(--bg-primary);
}
.win-title {
  font-size: 13px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 300px;
}
.win-exe {
  font-size: 11px;
  color: var(--text-muted);
}
.picker-footer {
  display: flex;
  gap: 8px;
  align-items: center;
}
.picker-footer select {
  flex: 1;
}
</style>
