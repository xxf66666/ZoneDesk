import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { api, type Zone, type ZoneConfig } from "../api/tauri";

export const useZonesStore = defineStore("zones", () => {
  const zones = ref<ZoneConfig>({
    left: null,
    right: null,
    top: null,
    bottom: null,
  });

  const allZones = computed(() =>
    [zones.value.left, zones.value.right, zones.value.top, zones.value.bottom].filter(
      (z): z is Zone => z !== null,
    ),
  );

  const availableEdges = computed(() => {
    const edges: Zone["edge"][] = [];
    if (!zones.value.left) edges.push("Left");
    if (!zones.value.right) edges.push("Right");
    if (!zones.value.top) edges.push("Top");
    if (!zones.value.bottom) edges.push("Bottom");
    return edges;
  });

  async function load() {
    const config = await api.getConfig();
    zones.value = config.zones;
  }

  async function createZone(
    edge: Zone["edge"],
    size: number,
    name?: string,
    color?: string,
  ) {
    const zone = await api.createZone(edge, size, name, color);
    const key = edge.toLowerCase() as keyof ZoneConfig;
    zones.value[key] = zone;
  }

  async function deleteZone(zoneId: string) {
    await api.deleteZone(zoneId);
    for (const key of ["left", "right", "top", "bottom"] as const) {
      if (zones.value[key]?.id === zoneId) {
        zones.value[key] = null;
        break;
      }
    }
  }

  async function updateZone(
    zoneId: string,
    updates: {
      size?: number;
      name?: string;
      color?: string;
      enabled?: boolean;
    },
  ) {
    const updated = await api.updateZone(zoneId, updates);
    const key = updated.edge.toLowerCase() as keyof ZoneConfig;
    zones.value[key] = updated;
  }

  return { zones, allZones, availableEdges, load, createZone, deleteZone, updateZone };
});
