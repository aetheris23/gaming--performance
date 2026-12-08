//! Common utilities for Gaming Performance.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{BOOL, HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
    IsWindow,
};

/// Convert a Rust string to a wide (UTF-16) string for Windows APIs.
pub fn to_wide_string(s: &str) -> Vec<u16> {
    OsStr::new(s).encode_wide().chain(Some(0)).collect()
}

/// Convert a wide string pointer to a Rust String.
pub unsafe fn from_wide_string(ptr: *const u16, len: i32) -> String {
    if ptr.is_null() || len <= 0 {
        return String::new();
    }
    let slice = std::slice::from_raw_parts(ptr, len as usize);
    String::from_utf16_lossy(slice).trim_end_matches('\0').to_string()
}

/// Convert a UTF-16 buffer to a PathBuf.
fn wide_buffer_to_path(buffer: &[u16]) -> PathBuf {
    let s = String::from_utf16_lossy(buffer).trim_end_matches('\0').to_string();
    std::path::PathBuf::from(s)
}

/// Get the executable path for a process ID.
pub fn get_process_executable_path(pid: u32) -> Option<PathBuf> {
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::OpenProcess;
    use windows::Win32::System::ProcessStatus::GetModuleFileNameExW;
    use windows::Win32::System::Threading::PROCESS_QUERY_LIMITED_INFORMATION;

    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };

        if Process32FirstW(snapshot, &mut entry).is_err() {
            return None;
        }

        loop {
            if entry.th32ProcessID == pid {
                let process_handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
                let mut buffer = [0u16; 260];
                let len = GetModuleFileNameExW(process_handle, None, &mut buffer);
                let _ = windows::Win32::Foundation::CloseHandle(process_handle);
                if len > 0 {
                    return Some(wide_buffer_to_path(&buffer[..len as usize]));
                }
                break;
            }
            if Process32NextW(snapshot, &mut entry).is_err() {
                break;
            }
        }
        None
    }
}

/// Get the window title for a window handle.
pub fn get_window_title(hwnd: HWND) -> Option<String> {
    unsafe {
        let mut buffer = [0u16; 512];
        let len = GetWindowTextW(hwnd, &mut buffer);
        if len > 0 {
            Some(String::from_utf16_lossy(&buffer[..len as usize]))
        } else {
            None
        }
    }
}

/// Get the process ID for a window handle.
pub fn get_window_process_id(hwnd: HWND) -> Option<u32> {
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid != 0 {
            Some(pid)
        } else {
            None
        }
    }
}

/// Get the window rectangle (screen coordinates).
pub fn get_window_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            Some(rect)
        } else {
            None
        }
    }
}

/// Get the client rectangle (client area coordinates).
pub fn get_client_rect(hwnd: HWND) -> Option<RECT> {
    unsafe {
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect).is_ok() {
            Some(rect)
        } else {
            None
        }
    }
}

/// Check if a window is visible and valid.
pub fn is_window_valid(hwnd: HWND) -> bool {
    unsafe { IsWindow(hwnd).as_bool() && IsWindowVisible(hwnd).as_bool() }
}

/// Convert RECT to WindowRect.
pub fn rect_to_window_rect(rect: RECT) -> super::types::WindowRect {
    super::types::WindowRect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

/// A simple rate limiter.
pub struct RateLimiter {
    interval: Duration,
    last_execution: Option<Instant>,
}

impl RateLimiter {
    /// Create a new rate limiter with the specified interval.
    pub fn new(interval: Duration) -> Self {
        Self {
            interval,
            last_execution: None,
        }
    }

    /// Check if enough time has passed since the last execution.
    /// Returns true if the operation should proceed.
    pub fn try_execute(&mut self) -> bool {
        let now = Instant::now();
        match self.last_execution {
            Some(last) if now.duration_since(last) < self.interval => false,
            _ => {
                self.last_execution = Some(now);
                true
            }
        }
    }

    /// Reset the rate limiter.
    pub fn reset(&mut self) {
        self.last_execution = None;
    }
}

/// A simple moving average calculator.
pub struct MovingAverage {
    values: Vec<f64>,
    max_size: usize,
    sum: f64,
}

impl MovingAverage {
    /// Create a new moving average with the specified window size.
    pub fn new(window_size: usize) -> Self {
        Self {
            values: Vec::with_capacity(window_size),
            max_size: window_size,
            sum: 0.0,
        }
    }

    /// Add a new value and return the current average.
    pub fn add(&mut self, value: f64) -> f64 {
        self.values.push(value);
        self.sum += value;

        if self.values.len() > self.max_size {
            self.sum -= self.values.remove(0);
        }

        self.average()
    }

    /// Get the current average.
    pub fn average(&self) -> f64 {
        if self.values.is_empty() {
            0.0
        } else {
            self.sum / self.values.len() as f64
        }
    }

    /// Get the current variance.
    pub fn variance(&self) -> f64 {
        if self.values.len() < 2 {
            return 0.0;
        }
        let avg = self.average();
        let sum_sq: f64 = self.values.iter().map(|v| (v - avg).powi(2)).sum();
        sum_sq / self.values.len() as f64
    }

    /// Get the standard deviation.
    pub fn std_dev(&self) -> f64 {
        self.variance().sqrt()
    }

    /// Clear all values.
    pub fn clear(&mut self) {
        self.values.clear();
        self.sum = 0.0;
    }

    /// Get the number of samples.
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Check if empty.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

/// Format a duration as a human-readable string.
pub fn format_duration(duration: Duration) -> String {
    let total_secs = duration.as_secs();
    if total_secs < 60 {
        format!("{}s", total_secs)
    } else if total_secs < 3600 {
        format!("{}m {}s", total_secs / 60, total_secs % 60)
    } else {
        format!("{}h {}m", total_secs / 3600, (total_secs % 3600) / 60)
    }
}

/// Format bytes as a human-readable string.
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit_index = 0;

    while value >= 1024.0 && unit_index < UNITS.len() - 1 {
        value /= 1024.0;
        unit_index += 1;
    }

    if unit_index == 0 {
        format!("{} {}", bytes, UNITS[unit_index])
    } else {
        format!("{:.1} {}", value, UNITS[unit_index])
    }
}

/// Clamp a value between min and max.
pub fn clamp<T: PartialOrd>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

/// Linearly interpolate between two values.
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Smoothstep interpolation.
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Get the current timestamp in nanoseconds since epoch.
pub fn timestamp_nanos() -> u64 {
    use std::time::SystemTime;
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0)
}

/// Get the current timestamp in microseconds since epoch.
pub fn timestamp_micros() -> u64 {
    timestamp_nanos() / 1000
}

/// Get the current timestamp in milliseconds since epoch.
pub fn timestamp_millis() -> u64 {
    timestamp_nanos() / 1_000_000
}