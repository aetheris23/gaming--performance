//! Window enumeration for game detection.

use std::collections::VecDeque;
use windows::Win32::Foundation::{HWND, LPARAM, RECT, BOOL};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    GetWindowRect, GetClientRect, GetForegroundWindow, GetWindowLongW, GWL_STYLE,
    WS_VISIBLE, WS_POPUP, WS_CAPTION, WS_SYSMENU, WS_MINIMIZEBOX, WS_MAXIMIZEBOX,
};
use tracing::{debug, trace};

use gaming_performance_core::{CoreError, CoreResult, types::WindowRect};
use super::WindowInfo;

/// Window enumerator for finding game windows.
pub struct WindowEnumerator {
    cached_windows: Vec<WindowInfo>,
}

impl WindowEnumerator {
    /// Create a new window enumerator.
    pub fn new() -> Self {
        Self {
            cached_windows: Vec::new(),
        }
    }

    /// Refresh the window cache.
    pub async fn refresh(&self) -> CoreResult<()> {
        // This would be called periodically
        Ok(())
    }

    /// Enumerate all visible windows.
    pub async fn enumerate_windows(&self) -> CoreResult<Vec<WindowInfo>> {
        let mut windows = Vec::new();

        unsafe {
            EnumWindows(Some(enum_windows_callback), LPARAM(&mut windows as *mut _ as isize))
                .map_err(|e| CoreError::internal(format!("EnumWindows failed: {e}")))?;
        }

        Ok(windows)
    }

    /// Get windows for a specific process.
    pub async fn get_windows_for_process(&self, pid: u32) -> CoreResult<Vec<WindowInfo>> {
        let all_windows = self.enumerate_windows().await?;
        Ok(all_windows.into_iter().filter(|w| w.process_id == pid).collect())
    }

    /// Get the foreground window.
    pub async fn get_foreground_window(&self) -> CoreResult<Option<WindowInfo>> {
        unsafe {
            let hwnd = GetForegroundWindow();
            if hwnd.0 == 0 {
                return Ok(None);
            }

            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));

            let mut title_buf = [0u16; 512];
            let title_len = GetWindowTextW(hwnd, &mut title_buf);
            let title = if title_len > 0 {
                String::from_utf16_lossy(&title_buf[..title_len as usize])
            } else {
                String::new()
            };

            let mut rect = RECT::default();
            GetWindowRect(hwnd, &mut rect).ok();

            let mut client_rect = RECT::default();
            GetClientRect(hwnd, &mut client_rect).ok();

            let style = GetWindowLongW(hwnd, GWL_STYLE);
            let is_visible = (style.0 & WS_VISIBLE.0 as i32) != 0;
            let is_popup = (style.0 & WS_POPUP.0 as i32) != 0;
            let has_caption = (style.0 & WS_CAPTION.0 as i32) != 0;

            let width = (rect.right - rect.left) as u32;
            let height = (rect.bottom - rect.top) as u32;
            let client_width = (client_rect.right - client_rect.left) as u32;
            let client_height = (client_rect.bottom - client_rect.top) as u32;

            // Consider it fullscreen if it's a popup without caption covering most of screen
            let is_fullscreen = is_popup && !has_caption && width >= 1920 && height >= 1080;

            Ok(Some(WindowInfo {
                handle: hwnd.0 as usize,
                title,
                process_id: pid,
                rect: WindowRect {
                    left: rect.left,
                    top: rect.top,
                    right: rect.right,
                    bottom: rect.bottom,
                },
                width,
                height,
                is_visible,
                is_fullscreen,
            }))
        }
    }
}

/// Callback for EnumWindows.
unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let windows = &mut *(lparam.0 as *mut Vec<WindowInfo>);

    // Skip if not visible
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1); // Continue
    }

    // Get window title
    let mut title_buf = [0u16; 512];
    let title_len = GetWindowTextW(hwnd, &mut title_buf);
    if title_len == 0 {
        return BOOL(1); // Continue
    }
    let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);

    // Skip empty titles
    if title.trim().is_empty() {
        return BOOL(1);
    }

    // Get process ID
    let mut pid = 0u32;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 {
        return BOOL(1);
    }

    // Get window rect
    let mut rect = RECT::default();
    if GetWindowRect(hwnd, &mut rect).is_err() {
        return BOOL(1);
    }

    // Get client rect
    let mut client_rect = RECT::default();
    GetClientRect(hwnd, &mut client_rect).ok();

    // Get window style
    let style = GetWindowLongW(hwnd, GWL_STYLE);
    let is_popup = (style.0 & WS_POPUP.0 as i32) != 0;
    let has_caption = (style.0 & WS_CAPTION.0 as i32) != 0;

    let width = (rect.right - rect.left) as u32;
    let height = (rect.bottom - rect.top) as u32;
    let client_width = (client_rect.right - client_rect.left) as u32;
    let client_height = (client_rect.bottom - client_rect.top) as u32;

    // Consider it fullscreen if it's a popup without caption covering most of screen
    let is_fullscreen = is_popup && !has_caption && width >= 1920 && height >= 1080;

    trace!("Found window: {} (PID: {}, {}x{})", title, pid, width, height);

    windows.push(WindowInfo {
        handle: hwnd.0 as usize,
        title,
        process_id: pid,
        rect: WindowRect {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        },
        width,
        height,
        is_visible: true,
        is_fullscreen,
    });

    BOOL(1) // Continue
}

impl Default for WindowEnumerator {
    fn default() -> Self {
        Self::new()
    }
}