<script setup lang="ts">
import { computed } from "vue";
import { useZonesStore } from "../stores/zones";

const store = useZonesStore();

const previewWidth = 280;
const previewHeight = 160;

const zoneRects = computed(() => {
  const rects: {
    edge: string;
    color: string;
    x: number;
    y: number;
    w: number;
    h: number;
    name: string;
  }[] = [];
  const scale = 0.15;

  for (const zone of store.allZones) {
    const s = zone.size * scale;
    switch (zone.edge) {
      case "Left":
        rects.push({
          edge: zone.edge,
          color: zone.color,
          name: zone.name,
          x: 0,
          y: 0,
          w: s,
          h: previewHeight,
        });
        break;
      case "Right":
        rects.push({
          edge: zone.edge,
          color: zone.color,
          name: zone.name,
          x: previewWidth - s,
          y: 0,
          w: s,
          h: previewHeight,
        });
        break;
      case "Top":
        rects.push({
          edge: zone.edge,
          color: zone.color,
          name: zone.name,
          x: 0,
          y: 0,
          w: previewWidth,
          h: s,
        });
        break;
      case "Bottom":
        rects.push({
          edge: zone.edge,
          color: zone.color,
          name: zone.name,
          x: 0,
          y: previewHeight - s,
          w: previewWidth,
          h: s,
        });
        break;
    }
  }
  return rects;
});
</script>

<template>
  <div
    class="screen-preview"
    :style="{ width: previewWidth + 'px', height: previewHeight + 'px' }"
  >
    <div class="monitor-label">Primary Monitor</div>
    <div
      v-for="rect in zoneRects"
      :key="rect.edge"
      class="zone-rect"
      :style="{
        left: rect.x + 'px',
        top: rect.y + 'px',
        width: rect.w + 'px',
        height: rect.h + 'px',
        backgroundColor: rect.color + '40',
        borderColor: rect.color,
      }"
    >
      <span class="zone-label">{{ rect.name }}</span>
    </div>
  </div>
</template>

<style scoped>
.screen-preview {
  position: relative;
  background: var(--bg-tertiary);
  border: 2px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
}
.monitor-label {
  position: absolute;
  bottom: 4px;
  right: 8px;
  font-size: 10px;
  color: var(--text-muted);
}
.zone-rect {
  position: absolute;
  border: 2px solid;
  display: flex;
  align-items: center;
  justify-content: center;
}
.zone-label {
  font-size: 11px;
  color: var(--text-primary);
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.5);
}
</style>
