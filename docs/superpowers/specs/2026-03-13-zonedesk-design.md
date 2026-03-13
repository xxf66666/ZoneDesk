# ZoneDesk - Screen Zone Management Tool Design Spec

## Overview

ZoneDesk is a Windows-first desktop utility that reserves screen edge regions ("Zones") so other windows automatically avoid them. Users can pin any window into a Zone — manually or via auto-matching rules. Built with Tauri 2.x (Rust + Vue 3).

## Goals

- Reserve screen edge areas using Windows AppBar API
- Other windows auto-avoid reserved zones (system work area adjustment)
- Pin any window to a zone (manual + rule-based)
- System tray resident app with settings panel
- Persist configuration across restarts

## Non-Goals (MVP)

- Profile/layout switching
- Multi-monitor support (windows list filtered to primary monitor only)
- macOS/Linux support
- Global hotkey system

## Target Platform

- **Primary**: Windows 10/11
- **Future**: macOS (leveraging Tauri cross-platform)

## Architecture

```
┌─────────────────────────────────────────────┐
│                  Tauri App                   │
│                                              │
│  ┌──────────────┐    ┌───────────────────┐  │
│  │  Vue Frontend │    │   Rust Backend    │  │
│  │  (Settings)   │◄──►│                   │  │
│  │              │IPC │  ┌─────────────┐   │  │
│  │ - Zone mgmt   │    │  │ Zone Engine  │   │  │
│  │ - Rule editor  │    │  │ (AppBar mgmt) │   │  │
│  │ - Window list  │    │  ├─────────────┤   │  │
│  │ - Status view  │    │  │ Window Mgr   │   │  │
│  │              │    │  │ (capture/pin) │   │  │
│  └──────────────┘    │  ├─────────────┤   │  │
│                      │  │ Rule Matcher │   │  │
│  ┌──────────────┐    │  │ (auto-match)  │   │  │
│  │  System Tray  │    │  ├─────────────┤   │  │
│  │  (tray icon)  │    │  │ Config Store │   │  │
│  └──────────────┘    │  │ (JSON persist)│   │  │
│                      │  └─────────────┘   │  │
│                      └───────────────────┘  │
└─────────────────────────────────────────────┘
         │                      │
         ▼                      ▼
   WebView2 render          Windows API
                         (SHAppBarMessage,
                          SetWindowPos,
                          EnumWindows,
                          SetWinEventHook)
```

### Rust Backend Modules

| Module | Responsibility |
|--------|---------------|
| **Zone Engine** (`zone.rs`) | Create/destroy AppBar windows (real HWNDs), register via `SHAppBarMessage`, handle AppBar notification messages (`ABN_STATECHANGE`, `ABN_POSCHANGED`), manage zone lifecycle |
| **Window Manager** (`window.rs`) | Enumerate windows (primary monitor only), reposition/resize target windows into zone bounds, enforce pinning via `SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE)` |
| **Rule Matcher** (`rules.rs`) | Rule matching engine, listen for new window creation events via `SetWinEventHook(EVENT_OBJECT_CREATE)`, auto-assign to zones |
| **Config Store** (`config.rs`) | Versioned JSON persistence of zone configs and rules, read/write to Tauri `app_data_dir` |
| **Commands** (`commands.rs`) | Tauri IPC command handlers bridging frontend to backend modules |

### AppBar Window Details

Each zone requires a dedicated native window (HWND) to serve as the AppBar:
1. Zone Engine creates a borderless, transparent window per zone
2. Registers it with `SHAppBarMessage(ABM_NEW)` using the zone's edge and size
3. Handles `WM_ACTIVATE`, `ABN_STATECHANGE`, `ABN_POSCHANGED` callback messages
4. The AppBar window itself is invisible — it only serves to reserve screen space
5. `ABM_QUERYPOS` / `ABM_SETPOS` negotiation automatically handles taskbar coexistence

### WinEventHook Threading

`SetWinEventHook` with `WINEVENT_OUTOFCONTEXT` must be called on a thread with an active message loop. The hook will be registered on the Tauri main thread (which runs the Windows message pump). All hook callbacks dispatch work to the Rust backend via channels.

## Data Model

### Zone

```rust
struct Zone {
    id: String,
    name: String,       // user-assigned label, defaults to edge name
    edge: Edge,         // Left, Right, Top, Bottom
    size: u32,          // logical pixels (width for left/right, height for top/bottom)
    color: String,      // hex color for preview display, e.g. "#4A9EFF"
    enabled: bool,
}

enum Edge {
    Left,
    Right,
    Top,
    Bottom,
}
```

**Constraint**: One zone per edge. Enforced as type-safe config:

```rust
struct ZoneConfig {
    left: Option<Zone>,
    right: Option<Zone>,
    top: Option<Zone>,
    bottom: Option<Zone>,
}
```

### Rule

```rust
struct Rule {
    id: String,
    zone_id: String,
    match_type: MatchType,
    pattern: String,        // supports wildcard (glob)
}

enum MatchType {
    Exe,    // match by executable name
    Title,  // match by window title (glob)
    Class,  // match by window class name
}
```

Rules are stored as an ordered `Vec<Rule>`. Array index = priority (first match wins). Frontend sends reordered list on change — no explicit priority field needed.

### Runtime State

```rust
struct AppState {
    config: AppConfig,
    active_appbars: HashMap<String, HWND>,       // zone_id -> appbar window handle
    pinned_windows: Vec<PinnedWindow>,
    original_positions: HashMap<isize, RECT>,    // hwnd -> original rect (for restore)
    event_hook: Option<HWINEVENTHOOK>,           // for cleanup on exit
}

struct PinnedWindow {
    hwnd: isize,
    zone_id: String,
    exe_name: String,
    title: String,
    matched_rule_id: Option<String>,  // None if manually pinned
}

struct WindowInfo {
    hwnd: isize,
    title: String,
    exe_name: String,
    class_name: String,
}
```

### Config (Persisted)

```rust
struct AppConfig {
    version: u32,          // schema version for future migration
    zones: ZoneConfig,
    rules: Vec<Rule>,
    auto_start: bool,
}
```

## Tauri IPC Commands

| Command | Parameters | Returns | Description |
|---------|-----------|---------|-------------|
| `create_zone` | `{ edge, size, name?, color? }` | `Zone` | Create zone on edge |
| `delete_zone` | `{ zone_id }` | `()` | Remove zone, release AppBar |
| `update_zone` | `{ zone_id, size?, name?, color?, enabled? }` | `Zone` | Update zone properties |
| `list_windows` | `{}` | `Vec<WindowInfo>` | Enumerate visible windows (primary monitor) |
| `pin_window` | `{ hwnd, zone_id }` | `()` | Manually pin window to zone |
| `unpin_window` | `{ hwnd }` | `()` | Release pinned window, restore position |
| `get_pinned_windows` | `{}` | `Vec<PinnedWindow>` | List currently pinned windows |
| `save_rules` | `{ rules: Vec<Rule> }` | `()` | Replace full rule list (ordered) |
| `get_config` | `{}` | `AppConfig` | Load persisted config |
| `get_state` | `{}` | runtime status | Get active zones, pinned windows |

## Core Flows

### App Startup

1. Load config from `app_data_dir/config.json` (fallback to defaults if corrupt/missing)
2. Check for crash recovery: if `dirty.lock` file exists, previous session crashed — log warning
3. Write `dirty.lock` file
4. Register AppBars for all enabled zones
5. Start `SetWinEventHook` on main thread (EVENT_OBJECT_CREATE + EVENT_OBJECT_LOCATIONCHANGE)
6. Apply rules to already-open windows (scan existing windows, match rules)
7. Show tray icon, hide main window

### App Clean Exit

1. Release all pinned windows (restore original positions)
2. Unregister all AppBars (`ABM_REMOVE`)
3. Unhook `SetWinEventHook`
4. Remove `dirty.lock` file
5. Save config

### Zone Creation

1. User clicks "Add Zone" in settings panel
2. User selects edge (only edges without existing zones are available)
3. User adjusts size via slider
4. Frontend sends `create_zone` IPC command
5. Rust validates edge is available
6. Rust creates transparent AppBar window (HWND) for the zone
7. Rust registers AppBar via `SHAppBarMessage(ABM_NEW)` + `ABM_QUERYPOS` + `ABM_SETPOS`
8. System automatically shrinks work area
9. All maximized/snapped windows auto-adjust
10. Config persisted

### Window Pinning (Manual)

1. User opens window list in settings panel
2. Frontend calls `list_windows` IPC → Rust enumerates via `EnumWindows` (primary monitor only)
3. User selects a window and target zone
4. Rust: saves original window position to `original_positions`
5. Rust: `SetWindowPos` moves and resizes window to fit zone bounds (removes `WS_MAXIMIZE` if present)
6. Rust: monitors window via `EVENT_OBJECT_LOCATIONCHANGE` to enforce position if user tries to move it

### Window Pinning Enforcement

Pinned windows are kept in the zone via `SetWinEventHook(EVENT_OBJECT_LOCATIONCHANGE)`:
- If a pinned window is moved/resized by the user, it is snapped back to zone bounds
- If a pinned window is minimized, it stays minimized (user intent respected)
- If a pinned window is restored from minimize, it snaps back to zone bounds

### Window Auto-Match

1. `SetWinEventHook` monitors `EVENT_OBJECT_CREATE` on main thread
2. New window detected → get exe name, title, class via `GetWindowThreadProcessId` + `QueryFullProcessImageNameW`
3. Rule Matcher iterates rules in order (first match wins)
4. Match found → auto-pin window to target zone
5. No match → window behaves normally

### Zone Destruction

1. User deletes zone in settings panel
2. Rust: Release pinned windows (restore original positions from `original_positions`)
3. Rust: Unregister AppBar via `SHAppBarMessage(ABM_REMOVE)`
4. Rust: Destroy AppBar window
5. System restores work area
6. Config updated and persisted

## Frontend Design

### Navigation

Tab-based navigation in a single settings window (no Vue Router needed):
- Zone tab (default)
- Rules tab
- Settings tab

### System Tray Menu

Right-click context menu:
- **Open Settings** — show settings window
- **---** (separator)
- **[zone name]** — toggle enable/disable per zone (checkmark)
- **---** (separator)
- **Exit** — clean shutdown

### Pages

| Page | Content |
|------|---------|
| **Zone Management** | Zone list (max 4 cards), add/delete, size slider, enable/disable toggle, name edit, screen preview showing zone positions |
| **Rule Management** | Rule list with up/down reorder buttons, add/edit dialog (match type + pattern + target zone), delete |
| **Settings** | Auto-start toggle, about info, version |

**Style**: Dark theme, compact layout, Windows 11 settings aesthetic. Custom CSS, no component library. Rule reorder uses up/down buttons (not drag-sort) for simplicity.

## Tech Stack

| Layer | Choice | Rationale |
|-------|--------|-----------|
| Framework | Tauri 2.x | Mature, native tray support, cross-platform foundation |
| Frontend | Vue 3 + TypeScript | Composition API, type safety |
| State | Pinia | Official Vue state management, lightweight |
| UI | Custom CSS (no library) | Simple panel, avoid dependency bloat |
| Win32 API | `windows` crate | Official Rust Windows API bindings |
| Window monitoring | `SetWinEventHook` | Window create/destroy/move events |
| Config storage | Versioned JSON in `app_data_dir` | Tauri-provided user data directory |
| Build | Vite + Cargo | Standard Tauri build chain |

## Error Handling & Edge Cases

| Case | Handling |
|------|----------|
| **Zone conflict** | One zone per edge enforced by `ZoneConfig` type; UI hides occupied edges |
| **Window closed** | WinEventHook detects close → remove from `pinned_windows`, clear `original_positions` |
| **Resolution change** | Monitor display change event → clamp zone size to max 50% of screen dimension |
| **AppBar/taskbar coexistence** | `ABM_QUERYPOS`/`ABM_SETPOS` negotiation handles this automatically; zone is offset from taskbar |
| **App clean exit** | Release all AppBars, restore pinned windows, remove `dirty.lock` |
| **App crash** | On next startup, detect `dirty.lock` → log warning. AppBars auto-release when process dies. |
| **Config corruption** | Fallback to default config if JSON parse fails; log error |
| **DPI scaling** | Zone sizes stored in logical pixels. Use `GetDpiForWindow` for physical pixel conversion in `SetWindowPos` calls. Tauri 2.x is DPI-aware by default. |
| **UAC-elevated windows** | `SetWindowPos` fails on elevated windows. Known limitation: elevated windows cannot be pinned. Show warning in UI if pin fails. |
| **Config schema migration** | `version` field in config. On load, if version < current, run migration functions sequentially. |

## File Structure

```
ZoneDesk/
├── src/                          # Vue frontend
│   ├── main.ts                   # App entry
│   ├── App.vue                   # Root component with tab navigation
│   ├── views/
│   │   ├── ZoneManager.vue       # Zone management page
│   │   ├── RuleManager.vue       # Rule management page
│   │   └── Settings.vue          # Settings page
│   ├── components/
│   │   ├── ScreenPreview.vue     # Visual zone preview on screen
│   │   ├── ZoneCard.vue          # Individual zone config card
│   │   ├── RuleRow.vue           # Individual rule row
│   │   └── WindowPicker.vue      # Window selection dialog
│   ├── stores/
│   │   ├── zones.ts              # Zone state (Pinia)
│   │   └── rules.ts              # Rule state (Pinia)
│   ├── api/
│   │   └── tauri.ts              # Tauri IPC wrappers (typed)
│   └── styles/
│       └── main.css              # Global styles, dark theme
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── build.rs
│   └── src/
│       ├── main.rs               # Binary entry (windows_subsystem = "windows")
│       ├── lib.rs                # Tauri app setup, register commands, manage AppState
│       ├── zone.rs               # Zone Engine — AppBar window creation, registration, message handling
│       ├── window.rs             # Window Manager — enumerate, reposition, pin enforcement
│       ├── rules.rs              # Rule Matcher — pattern matching, auto-assign
│       ├── config.rs             # Config Store — versioned JSON persistence
│       └── commands.rs           # Tauri IPC command handlers
├── index.html
├── package.json
├── vite.config.ts
├── tsconfig.json
└── docs/
    └── superpowers/specs/
        └── 2026-03-13-zonedesk-design.md
```
