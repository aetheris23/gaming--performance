//! Game detection for Gaming Performance.
//!
//! This crate detects running games by monitoring processes, windows,
//! and using various heuristics to identify gaming applications.

mod detector;
mod process_monitor;
mod window_enum;
mod game_database;

pub use detector::GameDetector;
pub use process_monitor::ProcessMonitor;
pub use window_enum::WindowEnumerator;
pub use game_database::GameDatabase;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info};

use gaming_performance_core::{CoreError, CoreResult, types::{GameInfo, GameProcessId, GraphicsApi, DisplayMode, WindowRect, GpuVendor}};
use gaming_performance_hardware_detection::HardwareDetector;

/// Game detection result.
#[derive(Debug, Clone)]
pub struct DetectionResult {
    pub game_info: Option<GameInfo>,
    pub confidence: f32,
}

/// Game detector that combines multiple detection methods.
pub struct GameDetector {
    process_monitor: ProcessMonitor,
    window_enumerator: WindowEnumerator,
    game_database: GameDatabase,
    hardware_detector: Arc<HardwareDetector>,
    last_detection: Arc<RwLock<Option<GameInfo>>>,
}

impl GameDetector {
    /// Create a new game detector.
    pub async fn new() -> CoreResult<Self> {
        let hardware_detector = Arc::new(HardwareDetector::new());
        Ok(Self {
            process_monitor: ProcessMonitor::new(),
            window_enumerator: WindowEnumerator::new(),
            game_database: GameDatabase::new(),
            hardware_detector,
            last_detection: Arc::new(RwLock::new(None)),
        })
    }

    /// Initialize the detector.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing game detector");
        self.process_monitor.refresh().await?;
        self.window_enumerator.refresh().await?;
        Ok(())
    }

    /// Detect the currently running game.
    pub async fn detect(&self) -> CoreResult<Option<GameInfo>> {
        debug!("Running game detection cycle");

        // Get candidate processes
        let candidates = self.process_monitor.get_game_candidates().await?;

        // Get foreground window
        let foreground_window = self.window_enumerator.get_foreground_window().await?;

        // Match process to window
        let mut best_match: Option<GameInfo> = None;
        let mut best_confidence = 0.0f32;

        for candidate in candidates {
            if let Some(window) = self.find_window_for_process(candidate.process_id).await? {
                let confidence = self.calculate_confidence(&candidate, &window, foreground_window).await?;

                if confidence > best_confidence {
                    best_confidence = confidence;
                    best_match = Some(self.build_game_info(&candidate, &window).await?);
                }
            }
        }

        // Update last detection
        *self.last_detection.write().await = best_match.clone();

        if let Some(ref game) = best_match {
            info!("Detected game: {} (PID: {}, confidence: {:.2})",
                game.process_name, game.process_id.0, best_confidence);
        }

        Ok(best_match)
    }

    /// Find the main window for a process.
    async fn find_window_for_process(&self, pid: GameProcessId) -> CoreResult<Option<WindowInfo>> {
        let windows = self.window_enumerator.get_windows_for_process(pid.0).await?;
        windows.into_iter()
            .max_by_key(|w| (w.is_visible as u32) * (w.width * w.height))
            .map(|w| Some(w))
            .unwrap_or(Ok(None))
    }

    /// Calculate confidence that this is a game.
    async fn calculate_confidence(
        &self,
        candidate: &ProcessCandidate,
        window: &WindowInfo,
        foreground_window: Option<WindowInfo>,
    ) -> CoreResult<f32> {
        let mut confidence = 0.0f32;

        // Database match
        if self.game_database.is_known_game(&candidate.process_name) {
            confidence += 0.5;
        }

        // Foreground window match
        if let Some(fg) = foreground_window {
            if fg.handle == window.handle {
                confidence += 0.3;
            }
        }

        // Window size (games tend to be large)
        let area = window.width * window.height;
        if area > 1920 * 1080 {
            confidence += 0.1;
        } else if area > 1280 * 720 {
            confidence += 0.05;
        }

        // Process name heuristics
        let name_lower = candidate.process_name.to_lowercase();
        if name_lower.contains("game") || name_lower.contains("play") {
            confidence += 0.05;
        }

        // Check for known game directories
        if let Some(path) = &candidate.executable_path {
            let path_str = path.to_string_lossy().to_lowercase();
            if path_str.contains("\\steam\\") ||
               path_str.contains("\\epic games\\") ||
               path_str.contains("\\riot games\\") ||
               path_str.contains("\\battle.net\\") ||
               path_str.contains("\\gog galaxy\\") ||
               path_str.contains("\\xbox games\\") {
                confidence += 0.2;
            }
        }

        Ok(confidence.min(1.0))
    }

    /// Build GameInfo from candidate and window.
    async fn build_game_info(
        &self,
        candidate: &ProcessCandidate,
        window: &WindowInfo,
    ) -> CoreResult<GameInfo> {
        let graphics_api = self.detect_graphics_api(candidate.process_id).await?;
        let display_mode = self.detect_display_mode(window).await?;

        Ok(GameInfo {
            process_id: candidate.process_id,
            process_name: candidate.process_name.clone(),
            executable_path: candidate.executable_path.clone()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default(),
            window_title: window.title.clone(),
            window_handle: window.handle,
            graphics_api,
            display_mode,
            window_rect: WindowRect {
                left: window.rect.left,
                top: window.rect.top,
                right: window.rect.right,
                bottom: window.rect.bottom,
            },
            client_rect: WindowRect {
                left: 0,
                top: 0,
                right: window.width as i32,
                bottom: window.height as i32,
            },
            is_fullscreen: display_mode == DisplayMode::ExclusiveFullscreen || display_mode == DisplayMode::BorderlessFullscreen,
            is_foreground: false, // Would check against foreground window
            gpu_preference: None,
        })
    }

    /// Detect graphics API used by the process.
    async fn detect_graphics_api(&self, pid: GameProcessId) -> CoreResult<GraphicsApi> {
        // This would enumerate loaded DLLs to detect graphics API
        // For now, return Unknown
        Ok(GraphicsApi::Unknown)
    }

    /// Detect display mode from window.
    async fn detect_display_mode(&self, window: &WindowInfo) -> CoreResult<DisplayMode> {
        // Check if window covers entire screen
        let screen_width = 1920; // Would get actual screen resolution
        let screen_height = 1080;

        if window.width >= screen_width && window.height >= screen_height {
            // Could be borderless or exclusive fullscreen
            // Would need to check window style
            Ok(DisplayMode::BorderlessFullscreen)
        } else {
            Ok(DisplayMode::Windowed)
        }
    }

    /// Get the last detection result.
    pub async fn last_detection(&self) -> Option<GameInfo> {
        self.last_detection.read().await.clone()
    }
}

/// Process candidate for game detection.
#[derive(Debug, Clone)]
pub struct ProcessCandidate {
    pub process_id: GameProcessId,
    pub process_name: String,
    pub executable_path: Option<std::path::PathBuf>,
    pub cpu_usage: f32,
    pub memory_mb: u64,
}

/// Window information.
#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub handle: usize,
    pub title: String,
    pub process_id: u32,
    pub rect: gaming_performance_core::types::WindowRect,
    pub width: u32,
    pub height: u32,
    pub is_visible: bool,
    pub is_fullscreen: bool,
}