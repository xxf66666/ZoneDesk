mod commands;
mod config;
mod rules;
mod window;
mod zone;

use std::sync::Mutex;

use config::AppConfig;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    Manager,
};
use window::WindowManager;
use zone::ZoneEngine;

pub struct AppState {
    pub config: AppConfig,
    pub zone_engine: ZoneEngine,
    pub window_manager: WindowManager,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            zone_engine: ZoneEngine::new(),
            window_manager: WindowManager::new(),
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    // Crash recovery check
    if AppConfig::check_crash_recovery() {
        log::warn!("Previous session may have crashed (dirty.lock found)");
    }
    AppConfig::write_lock();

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
            commands::list_windows,
            commands::pin_window,
            commands::unpin_window,
            commands::get_pinned_windows,
        ])
        .setup(|app| {
            // Build tray menu
            let open_i =
                MenuItem::with_id(app, "open", "Open Settings", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let quit_i = MenuItem::with_id(app, "quit", "Exit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_i, &separator, &quit_i])?;

            TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "quit" => {
                        // Clean up before exit
                        if let Some(state) = app.try_state::<Mutex<AppState>>() {
                            if let Ok(mut state) = state.lock() {
                                state.window_manager.unpin_all();
                                state.zone_engine.unregister_all();
                                let _ = state.config.save();
                            }
                        }
                        AppConfig::remove_lock();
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
}
