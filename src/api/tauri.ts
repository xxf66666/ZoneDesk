import { invoke } from "@tauri-apps/api/core";

export interface Zone {
  id: string;
  name: string;
  edge: "Left" | "Right" | "Top" | "Bottom";
  size: number;
  color: string;
  enabled: boolean;
}

export interface Rule {
  id: string;
  zone_id: string;
  match_type: "Exe" | "Title" | "Class";
  pattern: string;
}

export interface ZoneConfig {
  left: Zone | null;
  right: Zone | null;
  top: Zone | null;
  bottom: Zone | null;
}

export interface AppConfig {
  version: number;
  zones: ZoneConfig;
  rules: Rule[];
  auto_start: boolean;
}

export interface WindowInfo {
  hwnd: number;
  title: string;
  exe_name: string;
  class_name: string;
}

export interface PinnedWindow {
  hwnd: number;
  zone_id: string;
  exe_name: string;
  title: string;
  matched_rule_id: string | null;
}

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),

  createZone: (
    edge: Zone["edge"],
    size: number,
    name?: string,
    color?: string,
  ) => invoke<Zone>("create_zone", { edge, size, name, color }),

  deleteZone: (zoneId: string) =>
    invoke<void>("delete_zone", { zone_id: zoneId }),

  updateZone: (
    zoneId: string,
    updates: {
      size?: number;
      name?: string;
      color?: string;
      enabled?: boolean;
    },
  ) => invoke<Zone>("update_zone", { zone_id: zoneId, ...updates }),

  listWindows: () => invoke<WindowInfo[]>("list_windows"),

  pinWindow: (hwnd: number, zoneId: string) =>
    invoke<void>("pin_window", { hwnd, zone_id: zoneId }),

  unpinWindow: (hwnd: number) => invoke<void>("unpin_window", { hwnd }),

  getPinnedWindows: () => invoke<PinnedWindow[]>("get_pinned_windows"),

  saveRules: (rules: Rule[]) => invoke<void>("save_rules", { rules }),
};
