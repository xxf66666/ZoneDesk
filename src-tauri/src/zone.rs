use crate::config::{Edge, Zone};
use std::collections::HashMap;

pub struct ZoneEngine {
    appbars: HashMap<String, isize>, // zone_id -> HWND as isize
}

impl ZoneEngine {
    pub fn new() -> Self {
        Self {
            appbars: HashMap::new(),
        }
    }

    pub fn get_zone_rect(&self, zone: &Zone) -> Option<(i32, i32, i32, i32)> {
        self.get_zone_rect_platform(zone)
    }

    pub fn register_zone(&mut self, zone: &Zone) -> Result<(), String> {
        if self.appbars.contains_key(&zone.id) {
            return Err("Zone already registered".to_string());
        }
        self.register_zone_platform(zone)
    }

    pub fn unregister_zone(&mut self, zone_id: &str) -> Result<(), String> {
        self.unregister_zone_platform(zone_id)
    }

    pub fn update_zone_size(&mut self, zone: &Zone) -> Result<(), String> {
        self.update_zone_size_platform(zone)
    }

    pub fn unregister_all(&mut self) {
        let ids: Vec<String> = self.appbars.keys().cloned().collect();
        for id in ids {
            let _ = self.unregister_zone(&id);
        }
    }
}

// ============ Windows implementation ============
#[cfg(windows)]
mod platform {
    use super::*;
    use windows::{
        core::*,
        Win32::Foundation::*,
        Win32::Graphics::Gdi::*,
        Win32::UI::Shell::*,
        Win32::UI::WindowsAndMessaging::*,
    };

    const APPBAR_CALLBACK_MSG: u32 = WM_USER + 100;

    impl ZoneEngine {
        pub(super) fn register_zone_platform(&mut self, zone: &Zone) -> Result<(), String> {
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
                // Ignore error if class already registered
                let _ = RegisterClassExW(&wc);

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
                )
                .map_err(|e| e.to_string())?;

                let mut abd = APPBARDATA {
                    cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                    hWnd: hwnd,
                    uCallbackMessage: APPBAR_CALLBACK_MSG,
                    ..Default::default()
                };

                let result = SHAppBarMessage(ABM_NEW, &mut abd);
                if result == 0 {
                    let _ = DestroyWindow(hwnd);
                    return Err("Failed to register AppBar".to_string());
                }

                self.set_appbar_pos(hwnd, zone)?;
                self.appbars.insert(zone.id.clone(), hwnd.0 as isize);

                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            Ok(())
        }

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

                let rect = match zone.edge {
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
                };

                let mut abd = APPBARDATA {
                    cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                    hWnd: hwnd,
                    uEdge: edge,
                    rc: rect,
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
                )
                .map_err(|e| e.to_string())?;
            }
            Ok(())
        }

        pub(super) fn unregister_zone_platform(&mut self, zone_id: &str) -> Result<(), String> {
            if let Some(hwnd_val) = self.appbars.remove(zone_id) {
                let hwnd = HWND(hwnd_val as *mut _);
                unsafe {
                    let mut abd = APPBARDATA {
                        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                        hWnd: hwnd,
                        ..Default::default()
                    };
                    SHAppBarMessage(ABM_REMOVE, &mut abd);
                    let _ = DestroyWindow(hwnd);
                }
            }
            Ok(())
        }

        pub(super) fn update_zone_size_platform(&mut self, zone: &Zone) -> Result<(), String> {
            if let Some(&hwnd_val) = self.appbars.get(&zone.id) {
                let hwnd = HWND(hwnd_val as *mut _);
                self.set_appbar_pos(hwnd, zone)?;
            }
            Ok(())
        }

        pub(super) fn get_zone_rect_platform(&self, zone: &Zone) -> Option<(i32, i32, i32, i32)> {
            if let Some(&hwnd_val) = self.appbars.get(&zone.id) {
                let hwnd = HWND(hwnd_val as *mut _);
                unsafe {
                    let mut rect = RECT::default();
                    if GetWindowRect(hwnd, &mut rect).is_ok() {
                        return Some((rect.left, rect.top, rect.right, rect.bottom));
                    }
                }
            }
            None
        }
    }

    unsafe extern "system" fn appbar_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == APPBAR_CALLBACK_MSG {
            // ABN_POSCHANGED: appbar should re-negotiate position
            // This is handled lazily — next update_zone_size call will fix it
            return LRESULT(0);
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }
}

// ============ macOS implementation ============
#[cfg(target_os = "macos")]
mod macos_platform {
    use super::*;
    use cocoa::appkit::{
        NSMainMenuWindowLevel, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use cocoa::base::{id, nil};
    use cocoa::foundation::{NSPoint, NSRect, NSSize};
    use core_graphics::display::CGDisplay;
    use objc::runtime::YES;
    #[allow(unused_imports)]
    use objc::{class, msg_send, sel, sel_impl};

    fn get_main_screen_frame() -> (f64, f64, f64, f64) {
        let display = CGDisplay::main();
        let bounds = display.bounds();
        (
            bounds.origin.x,
            bounds.origin.y,
            bounds.size.width,
            bounds.size.height,
        )
    }

    fn zone_to_ns_rect(zone: &Zone) -> NSRect {
        let (sx, sy, sw, sh) = get_main_screen_frame();
        let size = zone.size as f64;
        // macOS origin is bottom-left
        match zone.edge {
            Edge::Left => NSRect::new(NSPoint::new(sx, sy), NSSize::new(size, sh)),
            Edge::Right => NSRect::new(NSPoint::new(sx + sw - size, sy), NSSize::new(size, sh)),
            Edge::Top => NSRect::new(NSPoint::new(sx, sy + sh - size), NSSize::new(sw, size)),
            Edge::Bottom => NSRect::new(NSPoint::new(sx, sy), NSSize::new(sw, size)),
        }
    }

    impl ZoneEngine {
        pub(super) fn register_zone_platform(&mut self, zone: &Zone) -> Result<(), String> {
            unsafe {
                let rect = zone_to_ns_rect(zone);

                let window: id = NSWindow::alloc(nil).initWithContentRect_styleMask_backing_defer_(
                    rect,
                    NSWindowStyleMask::NSBorderlessWindowMask,
                    cocoa::appkit::NSBackingStoreType::NSBackingStoreBuffered,
                    cocoa::base::NO,
                );

                if window == nil {
                    return Err("Failed to create NSWindow for zone".to_string());
                }

                // Configure: always on top, no shadow, transparent, ignores mouse
                window.setLevel_((NSMainMenuWindowLevel + 1) as i64);
                window.setOpaque_(cocoa::base::NO);
                window.setHasShadow_(cocoa::base::NO);
                window.setIgnoresMouseEvents_(YES);
                window.setCollectionBehavior_(
                    NSWindowCollectionBehavior::NSWindowCollectionBehaviorCanJoinAllSpaces
                        | NSWindowCollectionBehavior::NSWindowCollectionBehaviorStationary,
                );

                // Set background to semi-transparent zone color
                let bg_color: id = msg_send![class!(NSColor), colorWithRed:0.3_f64
                    green:0.5_f64
                    blue:0.8_f64
                    alpha:0.08_f64];
                window.setBackgroundColor_(bg_color);

                window.orderFrontRegardless();

                self.appbars.insert(zone.id.clone(), window as isize);
            }
            Ok(())
        }

        pub(super) fn unregister_zone_platform(&mut self, zone_id: &str) -> Result<(), String> {
            if let Some(window_ptr) = self.appbars.remove(zone_id) {
                unsafe {
                    let window = window_ptr as id;
                    window.close();
                }
            }
            Ok(())
        }

        pub(super) fn update_zone_size_platform(&mut self, zone: &Zone) -> Result<(), String> {
            if let Some(&window_ptr) = self.appbars.get(&zone.id) {
                unsafe {
                    let window = window_ptr as id;
                    let rect = zone_to_ns_rect(zone);
                    window.setFrame_display_(rect, YES);
                }
            }
            Ok(())
        }

        pub(super) fn get_zone_rect_platform(&self, zone: &Zone) -> Option<(i32, i32, i32, i32)> {
            let (sx, _sy, sw, sh) = get_main_screen_frame();
            let size = zone.size as i32;
            let sw = sw as i32;
            let sh = sh as i32;
            let sx = sx as i32;
            // Return in top-left origin coordinates (consistent with Windows)
            Some(match zone.edge {
                Edge::Left => (sx, 0, sx + size, sh),
                Edge::Right => (sx + sw - size, 0, sx + sw, sh),
                Edge::Top => (sx, 0, sx + sw, size),
                Edge::Bottom => (sx, sh - size, sx + sw, sh),
            })
        }
    }
}

// ============ Fallback stubs (Linux etc.) ============
#[cfg(not(any(windows, target_os = "macos")))]
impl ZoneEngine {
    pub(super) fn register_zone_platform(&mut self, zone: &Zone) -> Result<(), String> {
        log::warn!("Zone reservation not supported on this platform");
        self.appbars.insert(zone.id.clone(), 0);
        Ok(())
    }

    pub(super) fn unregister_zone_platform(&mut self, zone_id: &str) -> Result<(), String> {
        self.appbars.remove(zone_id);
        Ok(())
    }

    pub(super) fn update_zone_size_platform(&mut self, _zone: &Zone) -> Result<(), String> {
        Ok(())
    }

    pub(super) fn get_zone_rect_platform(&self, zone: &Zone) -> Option<(i32, i32, i32, i32)> {
        match zone.edge {
            Edge::Left => Some((0, 0, zone.size as i32, 1080)),
            Edge::Right => Some((1920 - zone.size as i32, 0, 1920, 1080)),
            Edge::Top => Some((0, 0, 1920, zone.size as i32)),
            Edge::Bottom => Some((0, 1080 - zone.size as i32, 1920, 1080)),
        }
    }
}
