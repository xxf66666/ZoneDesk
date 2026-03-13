<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useZonesStore } from "./stores/zones";
import { useRulesStore } from "./stores/rules";
import ZoneManager from "./views/ZoneManager.vue";
import RuleManager from "./views/RuleManager.vue";
import SettingsView from "./views/Settings.vue";

const zonesStore = useZonesStore();
const rulesStore = useRulesStore();

const activeTab = ref<"zones" | "rules" | "settings">("zones");

onMounted(async () => {
  await zonesStore.load();
  await rulesStore.load();
});
</script>

<template>
  <div class="app">
    <nav class="tabs">
      <button
        :class="{ active: activeTab === 'zones' }"
        @click="activeTab = 'zones'"
      >
        Zones
      </button>
      <button
        :class="{ active: activeTab === 'rules' }"
        @click="activeTab = 'rules'"
      >
        Rules
      </button>
      <button
        :class="{ active: activeTab === 'settings' }"
        @click="activeTab = 'settings'"
      >
        Settings
      </button>
    </nav>
    <main class="content">
      <ZoneManager v-if="activeTab === 'zones'" />
      <RuleManager v-else-if="activeTab === 'rules'" />
      <SettingsView v-else />
    </main>
  </div>
</template>

<style scoped>
.app {
  display: flex;
  flex-direction: column;
  height: 100vh;
}
.tabs {
  display: flex;
  gap: 0;
  border-bottom: 1px solid var(--border);
  padding: 0 16px;
  background: var(--bg-secondary);
}
.tabs button {
  padding: 10px 20px;
  background: transparent;
  color: var(--text-secondary);
  border-radius: 0;
  border-bottom: 2px solid transparent;
  font-size: 14px;
}
.tabs button.active {
  color: var(--accent);
  border-bottom-color: var(--accent);
}
.tabs button:hover:not(.active) {
  color: var(--text-primary);
}
.content {
  flex: 1;
  overflow-y: auto;
  padding: 16px;
}
</style>
