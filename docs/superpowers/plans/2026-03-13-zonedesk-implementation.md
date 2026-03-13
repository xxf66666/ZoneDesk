# ZoneDesk Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a Windows screen zone management tool that reserves screen edge areas using AppBar API, with manual and rule-based window pinning, system tray, and a Vue settings panel.

**Architecture:** Tauri 2.x app with Rust backend (Windows API via `windows` crate) and Vue 3 + TypeScript frontend. Four Rust modules (zone engine, window manager, rule matcher, config store) exposed via Tauri IPC commands to a tab-based settings panel.

**Tech Stack:** Tauri 2.x, Rust, Vue 3 + TypeScript, Pinia, `windows` crate, Vite

**Spec:** `docs/superpowers/specs/2026-03-13-zonedesk-design.md`

---

## Chunk 1: Project Scaffold & Config Store

### Task 1: Initialize Tauri 2 project

**Files:**
- Create: `package.json`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `tsconfig.node.json`
- Create: `index.html`
- Create: `src/main.ts`
- Create: `src/App.vue`
- Create: `src/vite-env.d.ts`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Create: `.gitignore`

- [ ] **Step 1: Create package.json with dependencies**

```json
{
  "name": "zonedesk",
  "private": true,
  "version": "0.1.0",
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "vue-tsc --noEmit && vite build",
    "preview": "vite preview",
    "tauri": "tauri"
  },
  "dependencies": {
    "vue": "^3.5.13",
    "pinia": "^3.0.2",
    "@tauri-apps/api": "^2.3.0",
    "@tauri-apps/plugin-shell": "^2.2.1"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.4.0",
    "@vitejs/plugin-vue": "^5.2.3",
    "typescript": "~5.7.2",
    "vite": "^6.3.5",
    "vue-tsc": "^2.2.8"
  }
}
```

- [ ] **Step 2: Create vite.config.ts**

```typescript
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig({
  plugins: [vue()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
});
```

- [ ] **Step 3: Create tsconfig.json**

```json
{
  "compilerOptions": {
    "target": "ES2021",
    "useDefineForClassFields": true,
    "module": "ESNext",
    "lib": ["ES2021", "DOM", "DOM.Iterable"],
    "skipLibCheck": true,
    "moduleResolution": "bundler",
    "allowImportingTsExtensions": true,
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "preserve",
    "strict": true,
    "noUnusedLocals": true,
    "noUnusedParameters": true,
    "noFallthroughCasesInSwitch": true
  },
  "include": ["src/**/*.ts", "src/**/*.tsx", "src/**/*.vue"]
}
```

- [ ] **Step 4: Create tsconfig.node.json**

```json
{
  "compilerOptions": {
    "composite": true,
    "skipLibCheck": true,
    "module": "ESNext",
    "moduleResolution": "bundler",
    "allowSyntheticDefaultImports": true
  },
  "include": ["vite.config.ts"]
}
```

- [ ] **Step 5: Create index.html**

```html
<!doctype html>
<html lang="en">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>ZoneDesk</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

- [ ] **Step 6: Create src/vite-env.d.ts**

```typescript
/// <reference types="vite/client" />

declare module "*.vue" {
  import type { DefineComponent } from "vue";
  const component: DefineComponent<{}, {}, any>;
  export default component;
}
```

- [ ] **Step 7: Create src/main.ts**

```typescript
import { createApp } from "vue";
import { createPinia } from "pinia";
import App from "./App.vue";

const app = createApp(App);
app.use(createPinia());
app.mount("#app");
```

- [ ] **Step 8: Create src/App.vue (placeholder)**

```vue
<script setup lang="ts">
</script>

<template>
  <div class="app">
    <h1>ZoneDesk</h1>
    <p>Settings panel placeholder</p>
  </div>
</template>

<style>
:root {
  color-scheme: dark;
}
body {
  margin: 0;
  font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
  background: #1e1e2e;
  color: #cdd6f4;
}
.app {
  padding: 16px;
}
</style>
```

- [ ] **Step 9: Create src-tauri/Cargo.toml**

```toml
[package]
name = "zonedesk"
version = "0.1.0"
edition = "2021"

[lib]
name = "zonedesk_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-shell = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4"] }
glob-match = "0.2"
log = "0.4"
env_logger = "0.11"

[target.'cfg(windows)'.dependencies]
windows = { version = "0.58", features = [
  "Win32_Foundation",
  "Win32_UI_WindowsAndMessaging",
  "Win32_UI_Shell",
  "Win32_UI_Accessibility",
  "Win32_System_Threading",
  "Win32_Graphics_Gdi",
  "Win32_System_ProcessStatus",
] }

[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

- [ ] **Step 10: Create src-tauri/tauri.conf.json**

```json
{
  "$schema": "https://raw.githubusercontent.com/nicedoc/tauri/v2/packages/cli/schema.json",
  "productName": "ZoneDesk",
  "version": "0.1.0",
  "identifier": "com.zonedesk.app",
  "build": {
    "beforeDevCommand": "npm run dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "npm run build",
    "frontendDist": "../dist"
  },
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "title": "ZoneDesk Settings",
        "width": 680,
        "height": 520,
        "resizable": true,
        "visible": false
      }
    ],
    "security": {
      "csp": null
    },
    "trayIcon": {
      "iconPath": "icons/icon.png",
      "iconAsTemplate": false
    }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

- [ ] **Step 11: Create src-tauri/build.rs**

```rust
fn main() {
    tauri_build::build()
}
```

- [ ] **Step 12: Create src-tauri/src/main.rs**

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    zonedesk_lib::run()
}
```

- [ ] **Step 13: Create src-tauri/src/lib.rs (minimal)**

```rust
mod config;
mod commands;

use std::sync::Mutex;
use config::AppConfig;

pub struct AppState {
    pub config: AppConfig,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self { config }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let config = AppConfig::load_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(AppState::new(config)))
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 14: Create .gitignore**

```
node_modules/
dist/
src-tauri/target/
.DS_Store
*.lock
!src-tauri/Cargo.lock
```

- [ ] **Step 15: Install dependencies and verify build**

Run: `cd /path/to/ZoneDesk && npm install`
Expected: node_modules created, no errors

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors (warnings OK)

- [ ] **Step 16: Commit**

```bash
git init
git add -A
git commit -m "feat: initialize Tauri 2 project scaffold"
```

---

### Task 2: Config Store (config.rs)

**Files:**
- Create: `src-tauri/src/config.rs`

- [ ] **Step 1: Implement data models and config persistence**

```rust
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
    pub edge: Edge,
    pub size: u32,
    pub color: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ZoneConfig {
    pub left: Option<Zone>,
    pub right: Option<Zone>,
    pub top: Option<Zone>,
    pub bottom: Option<Zone>,
}

impl ZoneConfig {
    pub fn get(&self, edge: &Edge) -> &Option<Zone> {
        match edge {
            Edge::Left => &self.left,
            Edge::Right => &self.right,
            Edge::Top => &self.top,
            Edge::Bottom => &self.bottom,
        }
    }

    pub fn set(&mut self, edge: &Edge, zone: Option<Zone>) {
        match edge {
            Edge::Left => self.left = zone,
            Edge::Right => self.right = zone,
            Edge::Top => self.top = zone,
            Edge::Bottom => self.bottom = zone,
        }
    }

    pub fn all(&self) -> Vec<&Zone> {
        [&self.left, &self.right, &self.top, &self.bottom]
            .iter()
            .filter_map(|z| z.as_ref())
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MatchType {
    Exe,
    Title,
    Class,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub zone_id: String,
    pub match_type: MatchType,
    pub pattern: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub version: u32,
    pub zones: ZoneConfig,
    pub rules: Vec<Rule>,
    pub auto_start: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: 1,
            zones: ZoneConfig::default(),
            rules: Vec::new(),
            auto_start: false,
        }
    }
}

impl AppConfig {
    pub fn config_path() -> PathBuf {
        let mut path = dirs_config_path();
        path.push("config.json");
        path
    }

    pub fn load_or_default() -> Self {
        let path = Self::config_path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(content) => match serde_json::from_str::<AppConfig>(&content) {
                    Ok(config) => return config,
                    Err(e) => log::error!("Config parse error, using defaults: {}", e),
                },
                Err(e) => log::error!("Config read error, using defaults: {}", e),
            }
        }
        AppConfig::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn dirs_config_path() -> PathBuf {
    if let Some(config_dir) = dirs::config_dir() {
        config_dir.join("ZoneDesk")
    } else {
        PathBuf::from(".")
    }
}
```

Note: Add `dirs = "6"` to `[dependencies]` in Cargo.toml for cross-platform config directory resolution.

- [ ] **Step 2: Update Cargo.toml to add dirs dependency**

Add to `[dependencies]` section in `src-tauri/Cargo.toml`:
```toml
dirs = "6"
```

- [ ] **Step 3: Verify config module compiles**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/config.rs src-tauri/Cargo.toml
git commit -m "feat: add config store with data models and JSON persistence"
```

---

### Task 3: IPC Commands - Config (commands.rs)

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Implement get_config and save_config commands**

```rust
use std::sync::Mutex;
use tauri::State;
use crate::AppState;
use crate::config::{AppConfig, Edge, Zone, Rule};

#[tauri::command]
pub fn get_config(state: State<Mutex<AppState>>) -> Result<AppConfig, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(state.config.clone())
}

#[tauri::command]
pub fn create_zone(
    state: State<Mutex<AppState>>,
    edge: Edge,
    size: u32,
    name: Option<String>,
    color: Option<String>,
) -> Result<Zone, String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;

    if state.config.zones.get(&edge).is_some() {
        return Err(format!("Zone already exists on edge {:?}", edge));
    }

    let zone = Zone {
        id: uuid::Uuid::new_v4().to_string(),
        name: name.unwrap_or_else(|| format!("{:?}", edge)),
        edge: edge.clone(),
        size: size.clamp(100, 2000),
        color: color.unwrap_or_else(|| "#4A9EFF".to_string()),
        enabled: true,
    };

    state.config.zones.set(&edge, Some(zone.clone()));
    state.config.save()?;
    Ok(zone)
}

#[tauri::command]
pub fn delete_zone(
    state: State<Mutex<AppState>>,
    zone_id: String,
) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;

    let edge = state.config.zones.all()
        .iter()
        .find(|z| z.id == zone_id)
        .map(|z| z.edge.clone())
        .ok_or("Zone not found")?;

    state.config.zones.set(&edge, None);
    state.config.save()?;
    Ok(())
}

#[tauri::command]
pub fn update_zone(
    state: State<Mutex<AppState>>,
    zone_id: String,
    size: Option<u32>,
    name: Option<String>,
    color: Option<String>,
    enabled: Option<bool>,
) -> Result<Zone, String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;

    let edge = state.config.zones.all()
        .iter()
        .find(|z| z.id == zone_id)
        .map(|z| z.edge.clone())
        .ok_or("Zone not found")?;

    let zone = state.config.zones.get(&edge)
        .as_ref()
        .ok_or("Zone not found")?
        .clone();

    let updated = Zone {
        size: size.map(|s| s.clamp(100, 2000)).unwrap_or(zone.size),
        name: name.unwrap_or(zone.name),
        color: color.unwrap_or(zone.color),
        enabled: enabled.unwrap_or(zone.enabled),
        ..zone
    };

    state.config.zones.set(&edge, Some(updated.clone()));
    state.config.save()?;
    Ok(updated)
}

#[tauri::command]
pub fn save_rules(
    state: State<Mutex<AppState>>,
    rules: Vec<Rule>,
) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.config.rules = rules;
    state.config.save()?;
    Ok(())
}
```

- [ ] **Step 2: Update lib.rs to register all commands**

```rust
mod config;
mod commands;

use std::sync::Mutex;
use config::AppConfig;

pub struct AppState {
    pub config: AppConfig,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self { config }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    let config = AppConfig::load_or_default();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(AppState::new(config)))
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::create_zone,
            commands::delete_zone,
            commands::update_zone,
            commands::save_rules,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Verify compilation**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/commands.rs src-tauri/src/lib.rs
git commit -m "feat: add IPC commands for zone CRUD and rule management"
```

---

## Chunk 2: Windows Platform Layer (Zone Engine + Window Manager)

### Task 4: Zone Engine (zone.rs) — AppBar Management

**Files:**
- Create: `src-tauri/src/zone.rs`
- Modify: `src-tauri/src/lib.rs`

This is Windows-only code. Uses `#[cfg(windows)]` for conditional compilation.

- [ ] **Step 1: Implement AppBar window creation and registration**

```rust
#[cfg(windows)]
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::Shell::*,
    Win32::UI::WindowsAndMessaging::*,
    Win32::Graphics::Gdi::*,
};

use crate::config::{Edge, Zone};
use std::collections::HashMap;
use std::sync::Mutex;

static APPBAR_CALLBACK_MSG: u32 = WM_USER.0 + 100;

pub struct ZoneEngine {
    appbars: HashMap<String, HWND>,
}

impl ZoneEngine {
    pub fn new() -> Self {
        Self {
            appbars: HashMap::new(),
        }
    }

    #[cfg(windows)]
    pub fn register_zone(&mut self, zone: &Zone) -> Result<(), String> {
        if self.appbars.contains_key(&zone.id) {
            return Err("Zone already registered".to_string());
        }

        unsafe {
            let class_name = w!("ZoneDeskAppBar");
            let instance = GetModuleHandleW(None).map_err(|e| e.to_string())?;

            let wc = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(appbar_wnd_proc),
                hInstance: instance,
                lpszClassName: class_name,
                ..Default::default()
            };
            // RegisterClassExW returns 0 if class already exists, ignore error
            RegisterClassExW(&wc);

            let hwnd = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
                class_name,
                w!("ZoneDesk AppBar"),
                WS_POPUP,
                0, 0, 0, 0,
                None,
                None,
                Some(instance),
                None,
            ).map_err(|e| e.to_string())?;

            // Register as AppBar
            let mut abd = APPBARDATA {
                cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                hWnd: hwnd,
                uCallbackMessage: APPBAR_CALLBACK_MSG,
                ..Default::default()
            };

            let result = SHAppBarMessage(ABM_NEW, &mut abd);
            if result == 0 {
                DestroyWindow(hwnd).ok();
                return Err("Failed to register AppBar".to_string());
            }

            // Set position
            self.set_appbar_pos(hwnd, zone)?;
            self.appbars.insert(zone.id.clone(), hwnd);

            // Show the window (invisible but present)
            let _ = ShowWindow(hwnd, SW_SHOW);
        }

        Ok(())
    }

    #[cfg(windows)]
    fn set_appbar_pos(&self, hwnd: HWND, zone: &Zone) -> Result<(), String> {
        unsafe {
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(monitor, &mut mi).map_err(|e| e.to_string())?;
            let rc = mi.rcMonitor;

            let edge = match zone.edge {
                Edge::Left => ABE_LEFT,
                Edge::Right => ABE_RIGHT,
                Edge::Top => ABE_TOP,
                Edge::Bottom => ABE_BOTTOM,
            };

            let mut abd = APPBARDATA {
                cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                hWnd: hwnd,
                uEdge: edge,
                rc: match zone.edge {
                    Edge::Left => RECT {
                        left: rc.left,
                        top: rc.top,
                        right: rc.left + zone.size as i32,
                        bottom: rc.bottom,
                    },
                    Edge::Right => RECT {
                        left: rc.right - zone.size as i32,
                        top: rc.top,
                        right: rc.right,
                        bottom: rc.bottom,
                    },
                    Edge::Top => RECT {
                        left: rc.left,
                        top: rc.top,
                        right: rc.right,
                        bottom: rc.top + zone.size as i32,
                    },
                    Edge::Bottom => RECT {
                        left: rc.left,
                        top: rc.bottom - zone.size as i32,
                        right: rc.right,
                        bottom: rc.bottom,
                    },
                },
                ..Default::default()
            };

            SHAppBarMessage(ABM_QUERYPOS, &mut abd);
            SHAppBarMessage(ABM_SETPOS, &mut abd);

            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                abd.rc.left,
                abd.rc.top,
                abd.rc.right - abd.rc.left,
                abd.rc.bottom - abd.rc.top,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ).map_err(|e| e.to_string())?;
        }

        Ok(())
    }

    #[cfg(windows)]
    pub fn unregister_zone(&mut self, zone_id: &str) -> Result<(), String> {
        if let Some(hwnd) = self.appbars.remove(zone_id) {
            unsafe {
                let mut abd = APPBARDATA {
                    cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                    hWnd: hwnd,
                    ..Default::default()
                };
                SHAppBarMessage(ABM_REMOVE, &mut abd);
                DestroyWindow(hwnd).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    #[cfg(windows)]
    pub fn update_zone_size(&mut self, zone: &Zone) -> Result<(), String> {
        if let Some(&hwnd) = self.appbars.get(&zone.id) {
            self.set_appbar_pos(hwnd, zone)?;
        }
        Ok(())
    }

    #[cfg(windows)]
    pub fn unregister_all(&mut self) {
        let ids: Vec<String> = self.appbars.keys().cloned().collect();
        for id in ids {
            let _ = self.unregister_zone(&id);
        }
    }

    pub fn get_zone_rect(&self, zone: &Zone) -> Option<(i32, i32, i32, i32)> {
        #[cfg(windows)]
        if let Some(&hwnd) = self.appbars.get(&zone.id) {
            unsafe {
                let mut rect = RECT::default();
                if GetWindowRect(hwnd, &mut rect).is_ok() {
                    return Some((rect.left, rect.top, rect.right, rect.bottom));
                }
            }
        }
        None
    }

    // Non-windows stub
    #[cfg(not(windows))]
    pub fn register_zone(&mut self, _zone: &Zone) -> Result<(), String> {
        Ok(())
    }
    #[cfg(not(windows))]
    pub fn unregister_zone(&mut self, _zone_id: &str) -> Result<(), String> {
        Ok(())
    }
    #[cfg(not(windows))]
    pub fn update_zone_size(&mut self, _zone: &Zone) -> Result<(), String> {
        Ok(())
    }
    #[cfg(not(windows))]
    pub fn unregister_all(&mut self) {}
}

#[cfg(windows)]
unsafe extern "system" fn appbar_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == APPBAR_CALLBACK_MSG {
        // Handle AppBar notifications
        match wparam.0 as u32 {
            ABN_STATECHANGE | ABN_POSCHANGED => {
                // AppBar position may need updating — handled by zone engine
            }
            _ => {}
        }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wparam, lparam)
}
```

- [ ] **Step 2: Add `mod zone;` to lib.rs and add ZoneEngine to AppState**

Update `src-tauri/src/lib.rs`:
- Add `mod zone;` at top
- Add `zone_engine: ZoneEngine` field to `AppState`
- Initialize `ZoneEngine::new()` in `AppState::new()`
- In `run()`, after creating state, register all enabled zones from config

```rust
mod config;
mod commands;
mod zone;

use std::sync::Mutex;
use config::AppConfig;
use zone::ZoneEngine;

pub struct AppState {
    pub config: AppConfig,
    pub zone_engine: ZoneEngine,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            zone_engine: ZoneEngine::new(),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    let config = AppConfig::load_or_default();
    let mut state = AppState::new(config);

    // Register all enabled zones on startup
    for zone in state.config.zones.all() {
        if zone.enabled {
            if let Err(e) = state.zone_engine.register_zone(zone) {
                log::error!("Failed to register zone {}: {}", zone.id, e);
            }
        }
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(Mutex::new(state))
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::create_zone,
            commands::delete_zone,
            commands::update_zone,
            commands::save_rules,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Update commands.rs to use ZoneEngine on create/delete/update**

In `create_zone`: after adding zone to config, call `state.zone_engine.register_zone(&zone)?;`

In `delete_zone`: before removing from config, call `state.zone_engine.unregister_zone(&zone_id)?;`

In `update_zone`: if size changed or enabled toggled, call appropriate zone_engine methods:
- If enabled changed to false: `state.zone_engine.unregister_zone(&zone_id)?;`
- If enabled changed to true: `state.zone_engine.register_zone(&updated)?;`
- If size changed and still enabled: `state.zone_engine.update_zone_size(&updated)?;`

- [ ] **Step 4: Verify compilation**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 5: Commit**

```bash
git add src-tauri/src/zone.rs src-tauri/src/lib.rs src-tauri/src/commands.rs
git commit -m "feat: add zone engine with Windows AppBar registration"
```

---

### Task 5: Window Manager (window.rs)

**Files:**
- Create: `src-tauri/src/window.rs`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/commands.rs`

- [ ] **Step 1: Implement window enumeration and pinning**

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[cfg(windows)]
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::UI::WindowsAndMessaging::*,
    Win32::System::Threading::*,
    Win32::Graphics::Gdi::*,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub exe_name: String,
    pub class_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinnedWindow {
    pub hwnd: isize,
    pub zone_id: String,
    pub exe_name: String,
    pub title: String,
    pub matched_rule_id: Option<String>,
}

pub struct WindowManager {
    pub pinned: Vec<PinnedWindow>,
    pub original_positions: HashMap<isize, (i32, i32, i32, i32)>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            pinned: Vec::new(),
            original_positions: HashMap::new(),
        }
    }

    #[cfg(windows)]
    pub fn list_windows() -> Vec<WindowInfo> {
        let mut windows: Vec<WindowInfo> = Vec::new();

        unsafe {
            let _ = EnumWindows(
                Some(enum_windows_callback),
                LPARAM(&mut windows as *mut Vec<WindowInfo> as isize),
            );
        }

        windows
    }

    #[cfg(not(windows))]
    pub fn list_windows() -> Vec<WindowInfo> {
        Vec::new()
    }

    #[cfg(windows)]
    pub fn pin_window(
        &mut self,
        hwnd_val: isize,
        zone_id: String,
        zone_rect: (i32, i32, i32, i32),
        rule_id: Option<String>,
    ) -> Result<(), String> {
        let hwnd = HWND(hwnd_val as *mut _);

        unsafe {
            // Save original position
            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).map_err(|e| e.to_string())?;
            self.original_positions.insert(
                hwnd_val,
                (rect.left, rect.top, rect.right, rect.bottom),
            );

            // Remove WS_MAXIMIZE if present
            let style = GetWindowLongW(hwnd, GWL_STYLE);
            if style & WS_MAXIMIZE.0 as i32 != 0 {
                SetWindowLongW(hwnd, GWL_STYLE, style & !(WS_MAXIMIZE.0 as i32));
            }

            // Move window to zone bounds
            let (left, top, right, bottom) = zone_rect;
            SetWindowPos(
                hwnd,
                None,
                left,
                top,
                right - left,
                bottom - top,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            ).map_err(|e| e.to_string())?;
        }

        // Get window info for the pinned record
        let info = Self::get_window_info(hwnd_val);

        self.pinned.push(PinnedWindow {
            hwnd: hwnd_val,
            zone_id,
            exe_name: info.map(|i| i.exe_name).unwrap_or_default(),
            title: info.map(|i| i.title).unwrap_or_default(),
            matched_rule_id: rule_id,
        });

        Ok(())
    }

    #[cfg(not(windows))]
    pub fn pin_window(
        &mut self,
        _hwnd_val: isize,
        _zone_id: String,
        _zone_rect: (i32, i32, i32, i32),
        _rule_id: Option<String>,
    ) -> Result<(), String> {
        Ok(())
    }

    #[cfg(windows)]
    pub fn unpin_window(&mut self, hwnd_val: isize) -> Result<(), String> {
        let hwnd = HWND(hwnd_val as *mut _);

        // Restore original position
        if let Some((left, top, right, bottom)) = self.original_positions.remove(&hwnd_val) {
            unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    left,
                    top,
                    right - left,
                    bottom - top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                ).map_err(|e| e.to_string())?;
            }
        }

        self.pinned.retain(|p| p.hwnd != hwnd_val);
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn unpin_window(&mut self, hwnd_val: isize) -> Result<(), String> {
        self.pinned.retain(|p| p.hwnd != hwnd_val);
        Ok(())
    }

    pub fn unpin_all_in_zone(&mut self, zone_id: &str) {
        let hwnds: Vec<isize> = self.pinned
            .iter()
            .filter(|p| p.zone_id == zone_id)
            .map(|p| p.hwnd)
            .collect();
        for hwnd in hwnds {
            let _ = self.unpin_window(hwnd);
        }
    }

    #[cfg(windows)]
    fn get_window_info(hwnd_val: isize) -> Option<WindowInfo> {
        let hwnd = HWND(hwnd_val as *mut _);
        unsafe {
            let mut title_buf = [0u16; 256];
            let len = GetWindowTextW(hwnd, &mut title_buf);
            let title = String::from_utf16_lossy(&title_buf[..len as usize]);

            let mut class_buf = [0u16; 256];
            let len = GetClassNameW(hwnd, &mut class_buf);
            let class_name = String::from_utf16_lossy(&class_buf[..len as usize]);

            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            let exe_name = get_exe_name(pid).unwrap_or_default();

            Some(WindowInfo {
                hwnd: hwnd_val,
                title,
                exe_name,
                class_name,
            })
        }
    }

    #[cfg(not(windows))]
    fn get_window_info(_hwnd_val: isize) -> Option<WindowInfo> {
        None
    }
}

#[cfg(windows)]
unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let windows = &mut *(lparam.0 as *mut Vec<WindowInfo>);

    // Skip invisible windows
    if !IsWindowVisible(hwnd).as_bool() {
        return TRUE;
    }

    // Skip zero-size windows
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return TRUE;
    }
    if rect.right - rect.left == 0 || rect.bottom - rect.top == 0 {
        return TRUE;
    }

    // Get title
    let mut title_buf = [0u16; 256];
    let len = GetWindowTextW(hwnd, &mut title_buf);
    if len == 0 {
        return TRUE;
    }
    let title = String::from_utf16_lossy(&title_buf[..len as usize]);

    // Skip certain system windows
    let mut class_buf = [0u16; 256];
    let clen = GetClassNameW(hwnd, &mut class_buf);
    let class_name = String::from_utf16_lossy(&class_buf[..clen as usize]);

    // Filter out common system windows
    let skip_classes = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];
    if skip_classes.contains(&class_name.as_str()) {
        return TRUE;
    }

    // Filter to primary monitor only
    let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONULL);
    let primary = MonitorFromWindow(HWND::default(), MONITOR_DEFAULTTOPRIMARY);
    if monitor != primary {
        return TRUE;
    }

    // Get exe name
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let exe_name = get_exe_name(pid).unwrap_or_default();

    windows.push(WindowInfo {
        hwnd: hwnd.0 as isize,
        title,
        exe_name,
        class_name,
    });

    TRUE
}

#[cfg(windows)]
fn get_exe_name(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 260];
        let mut size = buf.len() as u32;
        let result = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut size);
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if result.is_ok() {
            let path = String::from_utf16_lossy(&buf[..size as usize]);
            path.split('\\').last().map(|s| s.to_string())
        } else {
            None
        }
    }
}
```

- [ ] **Step 2: Add WindowManager to AppState in lib.rs**

Add `mod window;` and `window_manager: WindowManager` to AppState.

- [ ] **Step 3: Add window IPC commands to commands.rs**

```rust
use crate::window::{WindowInfo, PinnedWindow, WindowManager};

#[tauri::command]
pub fn list_windows() -> Vec<WindowInfo> {
    WindowManager::list_windows()
}

#[tauri::command]
pub fn pin_window(
    state: State<Mutex<AppState>>,
    hwnd: isize,
    zone_id: String,
) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;

    // Find the zone and its rect
    let zone = state.config.zones.all()
        .into_iter()
        .find(|z| z.id == zone_id)
        .ok_or("Zone not found")?
        .clone();

    let rect = state.zone_engine.get_zone_rect(&zone)
        .ok_or("Zone not active")?;

    state.window_manager.pin_window(hwnd, zone_id, rect, None)
}

#[tauri::command]
pub fn unpin_window(
    state: State<Mutex<AppState>>,
    hwnd: isize,
) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.window_manager.unpin_window(hwnd)
}

#[tauri::command]
pub fn get_pinned_windows(
    state: State<Mutex<AppState>>,
) -> Result<Vec<PinnedWindow>, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(state.window_manager.pinned.clone())
}
```

- [ ] **Step 4: Register new commands in lib.rs invoke_handler**

Add: `commands::list_windows`, `commands::pin_window`, `commands::unpin_window`, `commands::get_pinned_windows`

- [ ] **Step 5: Verify compilation**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 6: Commit**

```bash
git add src-tauri/src/window.rs src-tauri/src/lib.rs src-tauri/src/commands.rs
git commit -m "feat: add window manager with enumeration and pinning"
```

---

### Task 6: Rule Matcher (rules.rs)

**Files:**
- Create: `src-tauri/src/rules.rs`
- Modify: `src-tauri/src/lib.rs`

- [ ] **Step 1: Implement rule matching engine**

```rust
use crate::config::{MatchType, Rule};
use crate::window::WindowInfo;

pub struct RuleMatcher;

impl RuleMatcher {
    pub fn find_match<'a>(rules: &'a [Rule], window: &WindowInfo) -> Option<&'a Rule> {
        rules.iter().find(|rule| Self::matches(rule, window))
    }

    fn matches(rule: &Rule, window: &WindowInfo) -> bool {
        let value = match rule.match_type {
            MatchType::Exe => &window.exe_name,
            MatchType::Title => &window.title,
            MatchType::Class => &window.class_name,
        };
        glob_match::glob_match(&rule.pattern, value)
    }
}
```

- [ ] **Step 2: Add `mod rules;` to lib.rs**

- [ ] **Step 3: Verify compilation**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/rules.rs src-tauri/src/lib.rs
git commit -m "feat: add rule matcher with glob pattern matching"
```

---

## Chunk 3: System Tray & App Lifecycle

### Task 7: System Tray Setup

**Files:**
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/icons/icon.png` (placeholder)

- [ ] **Step 1: Create a placeholder tray icon**

Generate a simple 32x32 PNG icon. Can use a 1-pixel transparent PNG or a simple colored square as placeholder. Place at `src-tauri/icons/icon.png`.

Also ensure `src-tauri/icons/` has the required icon files for Tauri bundling (icon.ico, icon.icns, 32x32.png, 128x128.png, 128x128@2x.png).

Run: `cd src-tauri && cargo tauri icon` (if a source icon is available) or create placeholder PNGs.

- [ ] **Step 2: Add tray icon setup in lib.rs**

In the `run()` function, add tray setup inside `.setup()` hook:

```rust
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    Manager,
};

// Inside run(), replace the builder chain:
tauri::Builder::default()
    .plugin(tauri_plugin_shell::init())
    .manage(Mutex::new(state))
    .invoke_handler(tauri::generate_handler![
        commands::get_config,
        commands::create_zone,
        commands::delete_zone,
        commands::update_zone,
        commands::save_rules,
        commands::list_windows,
        commands::pin_window,
        commands::unpin_window,
        commands::get_pinned_windows,
    ])
    .setup(|app| {
        // Build tray menu
        let open_i = MenuItem::with_id(app, "open", "Open Settings", true, None::<&str>)?;
        let separator = PredefinedMenuItem::separator(app)?;
        let quit_i = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
        let menu = Menu::with_items(app, &[&open_i, &separator, &quit_i])?;

        TrayIconBuilder::new()
            .menu(&menu)
            .menu_on_left_click(false)
            .on_menu_event(|app, event| match event.id.as_ref() {
                "open" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "quit" => {
                    // Clean up zones before exit
                    if let Some(state) = app.try_state::<Mutex<AppState>>() {
                        if let Ok(mut state) = state.lock() {
                            state.zone_engine.unregister_all();
                        }
                    }
                    app.exit(0);
                }
                _ => {}
            })
            .on_tray_icon_event(|tray, event| {
                if let tauri::tray::TrayIconEvent::DoubleClick { .. } = event {
                    let app = tray.app_handle();
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            })
            .build(app)?;

        Ok(())
    })
    .on_window_event(|window, event| {
        // Hide window on close instead of exiting
        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
            let _ = window.hide();
            api.prevent_close();
        }
    })
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
```

- [ ] **Step 3: Verify compilation**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 4: Commit**

```bash
git add src-tauri/src/lib.rs src-tauri/icons/
git commit -m "feat: add system tray with menu and window management"
```

---

## Chunk 4: Vue Frontend

### Task 8: Frontend API Layer

**Files:**
- Create: `src/api/tauri.ts`

- [ ] **Step 1: Create typed IPC wrappers**

```typescript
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

  createZone: (edge: Zone["edge"], size: number, name?: string, color?: string) =>
    invoke<Zone>("create_zone", { edge, size, name, color }),

  deleteZone: (zoneId: string) =>
    invoke<void>("delete_zone", { zoneId }),

  updateZone: (zoneId: string, updates: { size?: number; name?: string; color?: string; enabled?: boolean }) =>
    invoke<Zone>("update_zone", { zoneId, ...updates }),

  listWindows: () => invoke<WindowInfo[]>("list_windows"),

  pinWindow: (hwnd: number, zoneId: string) =>
    invoke<void>("pin_window", { hwnd, zoneId }),

  unpinWindow: (hwnd: number) =>
    invoke<void>("unpin_window", { hwnd }),

  getPinnedWindows: () => invoke<PinnedWindow[]>("get_pinned_windows"),

  saveRules: (rules: Rule[]) =>
    invoke<void>("save_rules", { rules }),
};
```

- [ ] **Step 2: Commit**

```bash
git add src/api/tauri.ts
git commit -m "feat: add typed Tauri IPC API wrappers"
```

---

### Task 9: Pinia Stores

**Files:**
- Create: `src/stores/zones.ts`
- Create: `src/stores/rules.ts`

- [ ] **Step 1: Create zones store**

```typescript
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
    [zones.value.left, zones.value.right, zones.value.top, zones.value.bottom]
      .filter((z): z is Zone => z !== null)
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

  async function createZone(edge: Zone["edge"], size: number, name?: string, color?: string) {
    const zone = await api.createZone(edge, size, name, color);
    zones.value[edge.toLowerCase() as keyof ZoneConfig] = zone;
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

  async function updateZone(zoneId: string, updates: { size?: number; name?: string; color?: string; enabled?: boolean }) {
    const updated = await api.updateZone(zoneId, updates);
    const key = updated.edge.toLowerCase() as keyof ZoneConfig;
    zones.value[key] = updated;
  }

  return { zones, allZones, availableEdges, load, createZone, deleteZone, updateZone };
});
```

- [ ] **Step 2: Create rules store**

```typescript
import { defineStore } from "pinia";
import { ref } from "vue";
import { api, type Rule } from "../api/tauri";

export const useRulesStore = defineStore("rules", () => {
  const rules = ref<Rule[]>([]);

  async function load() {
    const config = await api.getConfig();
    rules.value = config.rules;
  }

  async function addRule(rule: Omit<Rule, "id">) {
    const newRule: Rule = {
      ...rule,
      id: crypto.randomUUID(),
    };
    rules.value.push(newRule);
    await api.saveRules(rules.value);
  }

  async function deleteRule(ruleId: string) {
    rules.value = rules.value.filter((r) => r.id !== ruleId);
    await api.saveRules(rules.value);
  }

  async function updateRule(ruleId: string, updates: Partial<Rule>) {
    const idx = rules.value.findIndex((r) => r.id === ruleId);
    if (idx !== -1) {
      rules.value[idx] = { ...rules.value[idx], ...updates };
      await api.saveRules(rules.value);
    }
  }

  async function moveRule(fromIndex: number, toIndex: number) {
    const [removed] = rules.value.splice(fromIndex, 1);
    rules.value.splice(toIndex, 0, removed);
    await api.saveRules(rules.value);
  }

  return { rules, load, addRule, deleteRule, updateRule, moveRule };
});
```

- [ ] **Step 3: Commit**

```bash
git add src/stores/zones.ts src/stores/rules.ts
git commit -m "feat: add Pinia stores for zones and rules"
```

---

### Task 10: Global Styles

**Files:**
- Create: `src/styles/main.css`

- [ ] **Step 1: Create dark theme global styles**

```css
:root {
  --bg-primary: #1e1e2e;
  --bg-secondary: #313244;
  --bg-tertiary: #45475a;
  --text-primary: #cdd6f4;
  --text-secondary: #a6adc8;
  --text-muted: #6c7086;
  --accent: #89b4fa;
  --accent-hover: #74c7ec;
  --danger: #f38ba8;
  --success: #a6e3a1;
  --border: #45475a;
  --radius: 8px;
  --radius-sm: 4px;
}

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
  font-size: 14px;
  background: var(--bg-primary);
  color: var(--text-primary);
  user-select: none;
  overflow: hidden;
}

button {
  cursor: pointer;
  border: none;
  border-radius: var(--radius-sm);
  padding: 6px 12px;
  font-size: 13px;
  font-family: inherit;
  transition: background 0.15s;
}

button.primary {
  background: var(--accent);
  color: var(--bg-primary);
}
button.primary:hover {
  background: var(--accent-hover);
}

button.ghost {
  background: transparent;
  color: var(--text-secondary);
}
button.ghost:hover {
  background: var(--bg-tertiary);
}

button.danger {
  background: transparent;
  color: var(--danger);
}
button.danger:hover {
  background: var(--danger);
  color: var(--bg-primary);
}

input, select {
  background: var(--bg-tertiary);
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  color: var(--text-primary);
  padding: 6px 10px;
  font-size: 13px;
  font-family: inherit;
  outline: none;
}
input:focus, select:focus {
  border-color: var(--accent);
}

input[type="range"] {
  -webkit-appearance: none;
  background: var(--bg-tertiary);
  height: 4px;
  border-radius: 2px;
  border: none;
  padding: 0;
}
input[type="range"]::-webkit-slider-thumb {
  -webkit-appearance: none;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--accent);
  cursor: pointer;
}

.toggle {
  position: relative;
  width: 36px;
  height: 20px;
  background: var(--bg-tertiary);
  border-radius: 10px;
  cursor: pointer;
  transition: background 0.2s;
}
.toggle.active {
  background: var(--accent);
}
.toggle::after {
  content: '';
  position: absolute;
  top: 2px;
  left: 2px;
  width: 16px;
  height: 16px;
  border-radius: 50%;
  background: white;
  transition: transform 0.2s;
}
.toggle.active::after {
  transform: translateX(16px);
}
```

- [ ] **Step 2: Import styles in main.ts**

Add to `src/main.ts`:
```typescript
import "./styles/main.css";
```

- [ ] **Step 3: Commit**

```bash
git add src/styles/main.css src/main.ts
git commit -m "feat: add dark theme global styles"
```

---

### Task 11: App.vue with Tab Navigation

**Files:**
- Modify: `src/App.vue`
- Create: `src/views/ZoneManager.vue` (placeholder)
- Create: `src/views/RuleManager.vue` (placeholder)
- Create: `src/views/Settings.vue` (placeholder)

- [ ] **Step 1: Implement App.vue with tabs**

```vue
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
      >Zones</button>
      <button
        :class="{ active: activeTab === 'rules' }"
        @click="activeTab = 'rules'"
      >Rules</button>
      <button
        :class="{ active: activeTab === 'settings' }"
        @click="activeTab = 'settings'"
      >Settings</button>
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
```

- [ ] **Step 2: Create placeholder views**

`src/views/ZoneManager.vue`:
```vue
<template>
  <div>Zone Manager placeholder</div>
</template>
```

`src/views/RuleManager.vue`:
```vue
<template>
  <div>Rule Manager placeholder</div>
</template>
```

`src/views/Settings.vue`:
```vue
<template>
  <div>Settings placeholder</div>
</template>
```

- [ ] **Step 3: Commit**

```bash
git add src/App.vue src/views/
git commit -m "feat: add tab navigation with placeholder views"
```

---

### Task 12: ScreenPreview Component

**Files:**
- Create: `src/components/ScreenPreview.vue`

- [ ] **Step 1: Implement screen preview**

```vue
<script setup lang="ts">
import { computed } from "vue";
import { useZonesStore } from "../stores/zones";

const store = useZonesStore();

const previewWidth = 280;
const previewHeight = 160;

const zoneRects = computed(() => {
  const rects: { edge: string; color: string; x: number; y: number; w: number; h: number; name: string }[] = [];
  const scale = 0.15; // approximate

  for (const zone of store.allZones) {
    const s = zone.size * scale;
    switch (zone.edge) {
      case "Left":
        rects.push({ edge: zone.edge, color: zone.color, name: zone.name, x: 0, y: 0, w: s, h: previewHeight });
        break;
      case "Right":
        rects.push({ edge: zone.edge, color: zone.color, name: zone.name, x: previewWidth - s, y: 0, w: s, h: previewHeight });
        break;
      case "Top":
        rects.push({ edge: zone.edge, color: zone.color, name: zone.name, x: 0, y: 0, w: previewWidth, h: s });
        break;
      case "Bottom":
        rects.push({ edge: zone.edge, color: zone.color, name: zone.name, x: 0, y: previewHeight - s, w: previewWidth, h: s });
        break;
    }
  }
  return rects;
});
</script>

<template>
  <div class="screen-preview" :style="{ width: previewWidth + 'px', height: previewHeight + 'px' }">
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
  text-shadow: 0 1px 2px rgba(0,0,0,0.5);
}
</style>
```

- [ ] **Step 2: Commit**

```bash
git add src/components/ScreenPreview.vue
git commit -m "feat: add screen preview component"
```

---

### Task 13: ZoneCard Component

**Files:**
- Create: `src/components/ZoneCard.vue`

- [ ] **Step 1: Implement zone card**

```vue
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
      <div
        class="color-dot"
        :style="{ backgroundColor: zone.color }"
      ></div>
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
          {{ editing ? 'Cancel' : 'Edit' }}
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
```

- [ ] **Step 2: Commit**

```bash
git add src/components/ZoneCard.vue
git commit -m "feat: add zone card component with edit and toggle"
```

---

### Task 14: ZoneManager View

**Files:**
- Modify: `src/views/ZoneManager.vue`

- [ ] **Step 1: Implement zone manager view**

```vue
<script setup lang="ts">
import { ref } from "vue";
import { useZonesStore } from "../stores/zones";
import type { Zone } from "../api/tauri";
import ScreenPreview from "../components/ScreenPreview.vue";
import ZoneCard from "../components/ZoneCard.vue";

const store = useZonesStore();
const showAdd = ref(false);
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
        <button
          class="primary"
          v-if="store.availableEdges.length > 0 && !showAdd"
          @click="showAdd = true"
        >+ Add Zone</button>
      </div>

      <div v-if="showAdd" class="add-form">
        <select v-model="newEdge">
          <option v-for="edge in store.availableEdges" :key="edge" :value="edge">
            {{ edge }}
          </option>
        </select>
        <input v-model="newName" placeholder="Name (optional)" />
        <label>
          {{ newSize }}px
          <input type="range" v-model.number="newSize" min="100" max="2000" step="10" />
        </label>
        <div class="add-actions">
          <button class="primary" @click="addZone">Create</button>
          <button class="ghost" @click="showAdd = false">Cancel</button>
        </div>
      </div>

      <ZoneCard v-for="zone in store.allZones" :key="zone.id" :zone="zone" />

      <p v-if="store.allZones.length === 0 && !showAdd" class="empty">
        No zones configured. Click "Add Zone" to reserve a screen edge.
      </p>
    </div>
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
```

- [ ] **Step 2: Commit**

```bash
git add src/views/ZoneManager.vue
git commit -m "feat: implement zone manager view with add/edit/delete"
```

---

### Task 15: RuleRow Component & RuleManager View

**Files:**
- Create: `src/components/RuleRow.vue`
- Modify: `src/views/RuleManager.vue`

- [ ] **Step 1: Implement RuleRow component**

```vue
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

const zoneName = zonesStore.allZones.find(z => z.id === props.rule.zone_id)?.name ?? "Unknown";
</script>

<template>
  <div class="rule-row">
    <div class="rule-order">
      <button class="ghost" :disabled="isFirst" @click="rulesStore.moveRule(index, index - 1)">^</button>
      <button class="ghost" :disabled="isLast" @click="rulesStore.moveRule(index, index + 1)">v</button>
    </div>
    <div class="rule-info">
      <span class="rule-match-type">{{ rule.match_type }}</span>
      <span class="rule-pattern">"{{ rule.pattern }}"</span>
      <span class="rule-arrow">-></span>
      <span class="rule-zone">{{ zoneName }}</span>
    </div>
    <button class="danger" @click="rulesStore.deleteRule(rule.id)">Delete</button>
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
```

- [ ] **Step 2: Implement RuleManager view**

```vue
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
        @click="showAdd = true; newZoneId = zonesStore.allZones[0]?.id ?? ''"
      >+ Add Rule</button>
    </div>

    <div v-if="showAdd" class="add-form">
      <div class="form-row">
        <label>Match by:
          <select v-model="newMatchType">
            <option value="Exe">Exe name</option>
            <option value="Title">Window title</option>
            <option value="Class">Window class</option>
          </select>
        </label>
        <label>Pattern:
          <input v-model="newPattern" placeholder="e.g. WindowsTerminal.exe or *Terminal*" />
        </label>
      </div>
      <div class="form-row">
        <label>Target zone:
          <select v-model="newZoneId">
            <option v-for="zone in zonesStore.allZones" :key="zone.id" :value="zone.id">
              {{ zone.name }} ({{ zone.edge }})
            </option>
          </select>
        </label>
      </div>
      <div class="add-actions">
        <button class="primary" @click="addRule" :disabled="!newPattern || !newZoneId">Create</button>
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
      No rules configured. Rules auto-assign windows to zones by exe name, title, or class.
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
.form-row input, .form-row select {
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
```

- [ ] **Step 3: Commit**

```bash
git add src/components/RuleRow.vue src/views/RuleManager.vue
git commit -m "feat: implement rule manager with add/delete/reorder"
```

---

### Task 16: WindowPicker Component

**Files:**
- Create: `src/components/WindowPicker.vue`

- [ ] **Step 1: Implement window picker dialog**

```vue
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

onMounted(async () => {
  windows.value = await api.listWindows();
  if (zonesStore.allZones.length > 0) {
    selectedZoneId.value = zonesStore.allZones[0].id;
  }
  loading.value = false;
});

async function pinSelected() {
  if (selectedHwnd.value === null || !selectedZoneId.value) return;
  await api.pinWindow(selectedHwnd.value, selectedZoneId.value);
  emit("close");
}
</script>

<template>
  <div class="window-picker-overlay" @click.self="emit('close')">
    <div class="window-picker">
      <h3>Pin Window to Zone</h3>
      <p v-if="loading">Loading windows...</p>
      <template v-else>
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
            <option v-for="zone in zonesStore.allZones" :key="zone.id" :value="zone.id">
              {{ zone.name }} ({{ zone.edge }})
            </option>
          </select>
          <button class="primary" @click="pinSelected" :disabled="selectedHwnd === null || !selectedZoneId">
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
  background: rgba(0,0,0,0.5);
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
```

- [ ] **Step 2: Add "Pin Window" button to ZoneManager.vue**

In `src/views/ZoneManager.vue`, add:
- `import WindowPicker` component
- A `showPicker` ref
- A "Pin Window" button next to "Add Zone"
- `<WindowPicker v-if="showPicker" @close="showPicker = false" />` in template

- [ ] **Step 3: Commit**

```bash
git add src/components/WindowPicker.vue src/views/ZoneManager.vue
git commit -m "feat: add window picker for manual window pinning"
```

---

### Task 17: Settings View

**Files:**
- Modify: `src/views/Settings.vue`

- [ ] **Step 1: Implement settings view**

```vue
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
        <span class="text-muted">Screen zone management for Windows</span>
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
```

- [ ] **Step 2: Commit**

```bash
git add src/views/Settings.vue
git commit -m "feat: implement settings view with about info"
```

---

## Chunk 5: Integration & Final Polish

### Task 18: Verify Full Build

- [ ] **Step 1: Install npm dependencies**

Run: `npm install`
Expected: Clean install, no errors

- [ ] **Step 2: Check frontend builds**

Run: `npx vue-tsc --noEmit`
Expected: No type errors

Run: `npx vite build`
Expected: Build succeeds, dist/ created

- [ ] **Step 3: Check Rust builds**

Run: `cd src-tauri && cargo check`
Expected: Compiles without errors

- [ ] **Step 4: Fix any compilation errors found**

Iterate on any errors until both frontend and backend compile cleanly.

- [ ] **Step 5: Commit any fixes**

```bash
git add -A
git commit -m "fix: resolve build errors from integration"
```

---

### Task 19: Git Init & Final Commit

- [ ] **Step 1: Verify git repo is initialized**

Run: `git status`

If not a git repo:
```bash
git init
git add -A
git commit -m "feat: ZoneDesk MVP - screen zone management tool

- Tauri 2.x app with Rust backend and Vue 3 frontend
- Zone Engine: AppBar-based screen edge reservation
- Window Manager: enumerate, pin, and enforce window positions
- Rule Matcher: glob-based auto-assignment of windows to zones
- Config Store: versioned JSON persistence
- System tray with settings panel
- Dark theme UI with zone/rule management"
```

- [ ] **Step 2: Verify final state**

Run: `git log --oneline`
Expected: Clean commit history showing incremental feature additions
