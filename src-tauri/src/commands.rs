use std::sync::Mutex;
use tauri::State;

use crate::config::{AppConfig, Edge, Rule, Zone};
use crate::window::{PinnedWindow, WindowInfo, WindowManager};
use crate::AppState;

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

    // Register AppBar
    state.zone_engine.register_zone(&zone)?;

    state.config.zones.set(&edge, Some(zone.clone()));
    state.config.save()?;
    Ok(zone)
}

#[tauri::command]
pub fn delete_zone(state: State<Mutex<AppState>>, zone_id: String) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;

    let edge = state
        .config
        .zones
        .all()
        .iter()
        .find(|z| z.id == zone_id)
        .map(|z| z.edge.clone())
        .ok_or("Zone not found")?;

    // Unpin all windows in this zone first
    state.window_manager.unpin_all_in_zone(&zone_id);

    // Unregister AppBar
    state.zone_engine.unregister_zone(&zone_id)?;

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

    let edge = state
        .config
        .zones
        .all()
        .iter()
        .find(|z| z.id == zone_id)
        .map(|z| z.edge.clone())
        .ok_or("Zone not found")?;

    let zone = state
        .config
        .zones
        .get(&edge)
        .as_ref()
        .ok_or("Zone not found")?
        .clone();

    let was_enabled = zone.enabled;

    let updated = Zone {
        size: size.map(|s| s.clamp(100, 2000)).unwrap_or(zone.size),
        name: name.unwrap_or(zone.name),
        color: color.unwrap_or(zone.color),
        enabled: enabled.unwrap_or(zone.enabled),
        ..zone
    };

    // Handle enable/disable and size changes
    if was_enabled && !updated.enabled {
        state.window_manager.unpin_all_in_zone(&zone_id);
        state.zone_engine.unregister_zone(&zone_id)?;
    } else if !was_enabled && updated.enabled {
        state.zone_engine.register_zone(&updated)?;
    } else if updated.enabled && size.is_some() {
        state.zone_engine.update_zone_size(&updated)?;
    }

    state.config.zones.set(&edge, Some(updated.clone()));
    state.config.save()?;
    Ok(updated)
}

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

    let zone = state
        .config
        .zones
        .all()
        .into_iter()
        .find(|z| z.id == zone_id)
        .ok_or("Zone not found")?
        .clone();

    let rect = state
        .zone_engine
        .get_zone_rect(&zone)
        .ok_or("Zone not active")?;

    state.window_manager.pin_window(hwnd, zone_id, rect, None)
}

#[tauri::command]
pub fn unpin_window(state: State<Mutex<AppState>>, hwnd: isize) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.window_manager.unpin_window(hwnd)
}

#[tauri::command]
pub fn get_pinned_windows(state: State<Mutex<AppState>>) -> Result<Vec<PinnedWindow>, String> {
    let state = state.lock().map_err(|e| e.to_string())?;
    Ok(state.window_manager.pinned.clone())
}

#[tauri::command]
pub fn save_rules(state: State<Mutex<AppState>>, rules: Vec<Rule>) -> Result<(), String> {
    let mut state = state.lock().map_err(|e| e.to_string())?;
    state.config.rules = rules;
    state.config.save()?;
    Ok(())
}
