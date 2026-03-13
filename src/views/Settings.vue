<script setup lang="ts">
</script>

<template>
  <div class="settings">
    <h3>Settings</h3>

    <div class="setting-group">
      <h4>About</h4>
      <div class="setting-row">
        <span>ZoneDesk</span>
        <span class="text-muted">v0.1.0</span>
      </div>
      <div class="setting-row">
        <span class="text-muted"
          >Screen zone management for Windows</span
        >
      </div>
    </div>
  </div>
</template>

<style scoped>
.settings {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.settings h3 {
  font-size: 16px;
  font-weight: 600;
}
.setting-group {
  background: var(--bg-secondary);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 12px;
}
.setting-group h4 {
  font-size: 14px;
  margin-bottom: 8px;
  color: var(--text-secondary);
}
.setting-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 0;
  font-size: 13px;
}
.text-muted {
  color: var(--text-muted);
}
</style>
