use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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

    pub fn list_windows() -> Vec<WindowInfo> {
        Self::list_windows_platform()
    }

    pub fn pin_window(
        &mut self,
        hwnd_val: isize,
        zone_id: String,
        zone_rect: (i32, i32, i32, i32),
        rule_id: Option<String>,
    ) -> Result<(), String> {
        // Remove if already pinned
        self.pinned.retain(|p| p.hwnd != hwnd_val);

        // Get window info before moving
        let (exe_name, title) = Self::get_window_names(hwnd_val);

        // Save original position and move window
        self.save_and_move(hwnd_val, zone_rect)?;

        self.pinned.push(PinnedWindow {
            hwnd: hwnd_val,
            zone_id,
            exe_name,
            title,
            matched_rule_id: rule_id,
        });

        Ok(())
    }

    pub fn unpin_window(&mut self, hwnd_val: isize) -> Result<(), String> {
        self.restore_position(hwnd_val)?;
        self.pinned.retain(|p| p.hwnd != hwnd_val);
        Ok(())
    }

    pub fn unpin_all_in_zone(&mut self, zone_id: &str) {
        let hwnds: Vec<isize> = self
            .pinned
            .iter()
            .filter(|p| p.zone_id == zone_id)
            .map(|p| p.hwnd)
            .collect();
        for hwnd in hwnds {
            let _ = self.unpin_window(hwnd);
        }
    }

    pub fn unpin_all(&mut self) {
        let hwnds: Vec<isize> = self.pinned.iter().map(|p| p.hwnd).collect();
        for hwnd in hwnds {
            let _ = self.unpin_window(hwnd);
        }
    }

    pub fn is_pinned(&self, hwnd: isize) -> bool {
        self.pinned.iter().any(|p| p.hwnd == hwnd)
    }

    pub fn get_zone_for_hwnd(&self, hwnd: isize) -> Option<&str> {
        self.pinned
            .iter()
            .find(|p| p.hwnd == hwnd)
            .map(|p| p.zone_id.as_str())
    }
}

// ============ Windows implementation ============
#[cfg(windows)]
mod platform {
    use super::*;
    use windows::Win32::Foundation::*;
    use windows::Win32::Graphics::Gdi::*;
    use windows::Win32::System::Threading::*;
    use windows::Win32::UI::WindowsAndMessaging::*;

    impl WindowManager {
        pub(super) fn list_windows_platform() -> Vec<WindowInfo> {
            let mut windows: Vec<WindowInfo> = Vec::new();
            unsafe {
                let _ = EnumWindows(
                    Some(enum_windows_callback),
                    LPARAM(&mut windows as *mut Vec<WindowInfo> as isize),
                );
            }
            windows
        }

        pub(super) fn get_window_names(hwnd_val: isize) -> (String, String) {
            let hwnd = HWND(hwnd_val as *mut _);
            unsafe {
                let mut title_buf = [0u16; 256];
                let len = GetWindowTextW(hwnd, &mut title_buf);
                let title = String::from_utf16_lossy(&title_buf[..len as usize]);

                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                let exe_name = get_exe_name(pid).unwrap_or_default();

                (exe_name, title)
            }
        }

        pub(super) fn save_and_move(
            &mut self,
            hwnd_val: isize,
            zone_rect: (i32, i32, i32, i32),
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
                let style = WINDOW_STYLE(GetWindowLongW(hwnd, GWL_STYLE) as u32);
                if style.contains(WS_MAXIMIZE) {
                    SetWindowLongW(hwnd, GWL_STYLE, (style & !WS_MAXIMIZE).0 as i32);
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
                )
                .map_err(|e| e.to_string())?;
            }
            Ok(())
        }

        pub(super) fn restore_position(&mut self, hwnd_val: isize) -> Result<(), String> {
            if let Some((left, top, right, bottom)) = self.original_positions.remove(&hwnd_val) {
                let hwnd = HWND(hwnd_val as *mut _);
                unsafe {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        left,
                        top,
                        right - left,
                        bottom - top,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
            Ok(())
        }
    }

    unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let windows = &mut *(lparam.0 as *mut Vec<WindowInfo>);

        if !IsWindowVisible(hwnd).as_bool() {
            return TRUE;
        }

        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_err() {
            return TRUE;
        }
        if rect.right - rect.left == 0 || rect.bottom - rect.top == 0 {
            return TRUE;
        }

        let mut title_buf = [0u16; 256];
        let len = GetWindowTextW(hwnd, &mut title_buf);
        if len == 0 {
            return TRUE;
        }
        let title = String::from_utf16_lossy(&title_buf[..len as usize]);

        let mut class_buf = [0u16; 256];
        let clen = GetClassNameW(hwnd, &mut class_buf);
        let class_name = String::from_utf16_lossy(&class_buf[..clen as usize]);

        let skip_classes = [
            "Progman",
            "WorkerW",
            "Shell_TrayWnd",
            "Shell_SecondaryTrayWnd",
            "ZoneDeskAppBar",
        ];
        if skip_classes.contains(&class_name.as_str()) {
            return TRUE;
        }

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

    fn get_exe_name(pid: u32) -> Option<String> {
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
            let mut buf = [0u16; 260];
            let mut size = buf.len() as u32;
            let result = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            );
            let _ = CloseHandle(handle);
            if result.is_ok() {
                let path = String::from_utf16_lossy(&buf[..size as usize]);
                path.split('\\').last().map(|s| s.to_string())
            } else {
                None
            }
        }
    }
}

// ============ macOS implementation ============
#[cfg(target_os = "macos")]
mod macos_platform {
    use super::*;
    use core_foundation::base::TCFType;
    use core_foundation::dictionary::CFDictionaryRef;
    use core_foundation::number::CFNumber;
    use core_foundation::string::CFString;
    use core_graphics::display::{
        kCGNullWindowID, kCGWindowListExcludeDesktopElements, kCGWindowListOptionOnScreenOnly,
        CGWindowListCopyWindowInfo,
    };
    use std::process::Command;

    fn cf_dict_get_string(dict: CFDictionaryRef, key: &str) -> Option<String> {
        unsafe {
            let cf_key = CFString::new(key);
            let mut value: *const std::ffi::c_void = std::ptr::null();
            if core_foundation::dictionary::CFDictionaryGetValueIfPresent(
                dict,
                cf_key.as_concrete_TypeRef() as *const _,
                &mut value,
            ) != 0
            {
                if !value.is_null() {
                    let cf_ref: CFString =
                        TCFType::wrap_under_get_rule(value as core_foundation::string::CFStringRef);
                    return Some(cf_ref.to_string());
                }
            }
        }
        None
    }

    fn cf_dict_get_i64(dict: CFDictionaryRef, key: &str) -> Option<i64> {
        unsafe {
            let cf_key = CFString::new(key);
            let mut value: *const std::ffi::c_void = std::ptr::null();
            if core_foundation::dictionary::CFDictionaryGetValueIfPresent(
                dict,
                cf_key.as_concrete_TypeRef() as *const _,
                &mut value,
            ) != 0
            {
                if !value.is_null() {
                    let cf_num: CFNumber =
                        TCFType::wrap_under_get_rule(value as core_foundation::number::CFNumberRef);
                    return cf_num.to_i64();
                }
            }
        }
        None
    }

    impl WindowManager {
        pub(super) fn list_windows_platform() -> Vec<WindowInfo> {
            let mut result = Vec::new();

            unsafe {
                let window_list = CGWindowListCopyWindowInfo(
                    kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
                    kCGNullWindowID,
                );

                if window_list.is_null() {
                    return result;
                }

                let count =
                    core_foundation::array::CFArrayGetCount(window_list as core_foundation::array::CFArrayRef);

                for i in 0..count {
                    let dict = core_foundation::array::CFArrayGetValueAtIndex(
                        window_list as core_foundation::array::CFArrayRef,
                        i,
                    ) as CFDictionaryRef;

                    // 跳过不在屏幕上的窗口
                    let layer = cf_dict_get_i64(dict, "kCGWindowLayer").unwrap_or(-1);
                    if layer != 0 {
                        continue; // 只要普通窗口层级
                    }

                    let title = cf_dict_get_string(dict, "kCGWindowName").unwrap_or_default();
                    if title.is_empty() {
                        continue;
                    }

                    let owner = cf_dict_get_string(dict, "kCGWindowOwnerName").unwrap_or_default();
                    let wid = cf_dict_get_i64(dict, "kCGWindowNumber").unwrap_or(0);
                    let pid = cf_dict_get_i64(dict, "kCGWindowOwnerPID").unwrap_or(0);

                    // 跳过 ZoneDesk 自身窗口
                    if owner == "ZoneDesk" {
                        continue;
                    }

                    result.push(WindowInfo {
                        hwnd: wid as isize, // 在 macOS 上 hwnd 存的是 CGWindowID
                        title,
                        exe_name: owner,
                        class_name: format!("pid:{}", pid),
                    });
                }

                core_foundation::base::CFRelease(window_list as *const _);
            }

            result
        }

        pub(super) fn get_window_names(hwnd_val: isize) -> (String, String) {
            // 从窗口列表中查找
            let windows = Self::list_windows_platform();
            windows
                .into_iter()
                .find(|w| w.hwnd == hwnd_val)
                .map(|w| (w.exe_name, w.title))
                .unwrap_or_default()
        }

        pub(super) fn save_and_move(
            &mut self,
            hwnd_val: isize,
            zone_rect: (i32, i32, i32, i32),
        ) -> Result<(), String> {
            // 先获取 PID
            let pid = self.get_pid_for_window(hwnd_val);

            // 用 AppleScript 获取当前位置并保存
            if let Some(pid) = pid {
                if let Some(pos) = get_window_position_applescript(pid) {
                    self.original_positions.insert(hwnd_val, pos);
                }

                // 移动窗口到 zone 范围
                let (left, top, right, bottom) = zone_rect;
                let width = right - left;
                let height = bottom - top;
                set_window_position_applescript(pid, left, top, width, height)?;
            }

            Ok(())
        }

        pub(super) fn restore_position(&mut self, hwnd_val: isize) -> Result<(), String> {
            if let Some((left, top, right, bottom)) = self.original_positions.remove(&hwnd_val) {
                let pid = self.get_pid_for_window(hwnd_val);
                if let Some(pid) = pid {
                    let width = right - left;
                    let height = bottom - top;
                    let _ = set_window_position_applescript(pid, left, top, width, height);
                }
            }
            Ok(())
        }

        fn get_pid_for_window(&self, hwnd_val: isize) -> Option<i64> {
            // 从 CGWindowList 获取 PID
            unsafe {
                let window_list = CGWindowListCopyWindowInfo(
                    kCGWindowListOptionOnScreenOnly | kCGWindowListExcludeDesktopElements,
                    kCGNullWindowID,
                );
                if window_list.is_null() {
                    return None;
                }

                let count = core_foundation::array::CFArrayGetCount(
                    window_list as core_foundation::array::CFArrayRef,
                );

                for i in 0..count {
                    let dict = core_foundation::array::CFArrayGetValueAtIndex(
                        window_list as core_foundation::array::CFArrayRef,
                        i,
                    ) as CFDictionaryRef;

                    let wid = cf_dict_get_i64(dict, "kCGWindowNumber").unwrap_or(0);
                    if wid as isize == hwnd_val {
                        let pid = cf_dict_get_i64(dict, "kCGWindowOwnerPID");
                        core_foundation::base::CFRelease(window_list as *const _);
                        return pid;
                    }
                }

                core_foundation::base::CFRelease(window_list as *const _);
            }
            None
        }
    }

    /// 用 AppleScript 获取窗口位置（通过 PID）
    fn get_window_position_applescript(pid: i64) -> Option<(i32, i32, i32, i32)> {
        let script = format!(
            r#"tell application "System Events"
                set p to first process whose unix id is {}
                tell p
                    set w to front window
                    set pos to position of w
                    set sz to size of w
                    return (item 1 of pos) & "," & (item 2 of pos) & "," & ((item 1 of pos) + (item 1 of sz)) & "," & ((item 2 of pos) + (item 2 of sz))
                end tell
            end tell"#,
            pid
        );

        let output = Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .output()
            .ok()?;

        if !output.status.success() {
            return None;
        }

        let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
        let parts: Vec<i32> = s.split(',').filter_map(|p| p.trim().parse().ok()).collect();
        if parts.len() == 4 {
            Some((parts[0], parts[1], parts[2], parts[3]))
        } else {
            None
        }
    }

    /// 用 AppleScript 设置窗口位置和大小
    fn set_window_position_applescript(
        pid: i64,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<(), String> {
        let script = format!(
            r#"tell application "System Events"
                set p to first process whose unix id is {}
                tell p
                    set w to front window
                    set position of w to {{{}, {}}}
                    set size of w to {{{}, {}}}
                end tell
            end tell"#,
            pid, x, y, w, h
        );

        let output = Command::new("osascript")
            .arg("-e")
            .arg(&script)
            .output()
            .map_err(|e| e.to_string())?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(format!("AppleScript 失败: {}", err));
        }
        Ok(())
    }
}

// ============ 其他平台 stubs（Linux 等）============
#[cfg(not(any(windows, target_os = "macos")))]
impl WindowManager {
    pub(super) fn list_windows_platform() -> Vec<WindowInfo> {
        Vec::new()
    }

    pub(super) fn get_window_names(_hwnd_val: isize) -> (String, String) {
        (String::new(), String::new())
    }

    pub(super) fn save_and_move(
        &mut self,
        hwnd_val: isize,
        _zone_rect: (i32, i32, i32, i32),
    ) -> Result<(), String> {
        self.original_positions.insert(hwnd_val, (0, 0, 800, 600));
        Ok(())
    }

    pub(super) fn restore_position(&mut self, hwnd_val: isize) -> Result<(), String> {
        self.original_positions.remove(&hwnd_val);
        Ok(())
    }
}
