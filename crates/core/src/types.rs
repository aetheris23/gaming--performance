//! Shared types for Gaming Performance.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Duration;

/// Unique identifier for a game process.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GameProcessId(pub u32);

impl GameProcessId {
    /// Create a new GameProcessId from a raw process ID.
    pub fn new(pid: u32) -> Self {
        Self(pid)
    }

    /// Get the raw process ID.
    pub fn as_raw(&self) -> u32 {
        self.0
    }
}

impl From<u32> for GameProcessId {
    fn from(pid: u32) -> Self {
        Self::new(pid)
    }
}

impl fmt::Display for GameProcessId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Game detection status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameState {
    /// No game detected.
    Idle,
    /// Game process detected but not yet confirmed.
    Detected,
    /// Game confirmed running and optimizations active.
    Active,
    /// Game closing, cleaning up.
    Stopping,
}

impl Default for GameState {
    fn default() -> Self {
        Self::Idle
    }
}

/// Graphics API used by the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GraphicsApi {
    Unknown,
    DirectX9,
    DirectX10,
    DirectX11,
    DirectX12,
    OpenGL,
    Vulkan,
}

/// Display mode of the game window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Unknown,
    Windowed,
    BorderlessFullscreen,
    ExclusiveFullscreen,
}

/// GPU vendor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuVendor {
    Unknown,
    Intel,
    Nvidia,
    Amd,
    Microsoft, // WARP/Software
}

/// GPU information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub vendor: GpuVendor,
    pub name: String,
    pub device_id: u32,
    pub driver_version: String,
    pub dedicated_memory_mb: u64,
    pub shared_memory_mb: u64,
    pub is_integrated: bool,
    pub supports_dx11: bool,
    pub supports_dx12: bool,
    pub supports_vulkan: bool,
    pub supports_cuda: bool,
    pub supports_opencl: bool,
}

/// CPU information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub name: String,
    pub vendor: String,
    pub cores: u32,
    pub logical_processors: u32,
    pub base_frequency_mhz: u64,
    pub max_frequency_mhz: u64,
    pub l1_cache_kb: u64,
    pub l2_cache_kb: u64,
    pub l3_cache_kb: u64,
    pub supports_avx: bool,
    pub supports_avx2: bool,
    pub supports_avx512: bool,
    pub supports_sse41: bool,
    pub supports_sse42: bool,
}

/// Memory information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_physical_mb: u64,
    pub available_physical_mb: u64,
    pub total_virtual_mb: u64,
    pub available_virtual_mb: u64,
}

/// System hardware information.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareInfo {
    pub cpu: CpuInfo,
    pub gpus: Vec<GpuInfo>,
    pub primary_gpu_index: Option<usize>,
    pub memory: MemoryInfo,
    pub os_version: String,
    pub is_laptop: bool,
    pub thermal_throttling: bool,
}

/// Game information detected by the system.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameInfo {
    pub process_id: GameProcessId,
    pub process_name: String,
    pub executable_path: String,
    pub window_title: String,
    pub window_handle: usize, // HWND as usize
    pub graphics_api: GraphicsApi,
    pub display_mode: DisplayMode,
    pub window_rect: WindowRect,
    pub client_rect: WindowRect,
    pub is_fullscreen: bool,
    pub is_foreground: bool,
    pub gpu_preference: Option<GpuVendor>,
}

/// Rectangle for window coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WindowRect {
    pub fn width(&self) -> u32 {
        (self.right - self.left).max(0) as u32
    }

    pub fn height(&self) -> u32 {
        (self.bottom - self.top).max(0) as u32
    }

    pub fn is_empty(&self) -> bool {
        self.width() == 0 || self.height() == 0
    }
}

/// Frame timing information.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FrameTiming {
    pub frame_number: u64,
    pub cpu_time_ns: u64,
    pub gpu_time_ns: u64,
    pub present_time_ns: u64,
    pub display_time_ns: u64,
    pub frame_duration_ns: u64,
}

impl FrameTiming {
    pub fn fps(&self) -> f64 {
        if self.frame_duration_ns > 0 {
            1_000_000_000.0 / self.frame_duration_ns as f64
        } else {
            0.0
        }
    }

    pub fn frame_time_ms(&self) -> f64 {
        self.frame_duration_ns as f64 / 1_000_000.0
    }
}

/// Performance metrics for a subsystem.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PerformanceMetrics {
    pub cpu_usage_percent: f32,
    pub memory_usage_mb: u64,
    pub gpu_usage_percent: f32,
    pub gpu_memory_usage_mb: u64,
    pub average_frame_time_ms: f64,
    pub frame_time_variance_ms: f64,
    pub frames_generated: u64,
    pub frames_dropped: u64,
    pub capture_latency_ms: f64,
    pub processing_latency_ms: f64,
}

/// Subsystem status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubsystemStatus {
    Uninitialized,
    Initializing,
    Running,
    Degraded,
    Stopping,
    Stopped,
    Error,
}

/// Configuration for a subsystem.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubsystemConfig {
    pub enabled: bool,
    pub priority: i32,
    pub resource_budget_percent: u8,
    pub parameters: HashMap<String, serde_json::Value>,
}

impl Default for SubsystemConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            priority: 0,
            resource_budget_percent: 100,
            parameters: HashMap::new(),
        }
    }
}

/// Message types for IPC communication.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcMessage {
    /// Agent -> Service: Game detected.
    GameDetected(GameInfo),
    /// Agent -> Service: Game stopped.
    GameStopped(GameProcessId),
    /// Agent -> Service: Performance metrics update.
    MetricsUpdate(PerformanceMetrics),
    /// Agent -> Service: Subsystem status change.
    StatusUpdate { subsystem: String, status: SubsystemStatus },
    /// Agent -> Service: Error occurred.
    Error { subsystem: String, error: String },
    /// Service -> Agent: Shutdown request.
    Shutdown,
    /// Service -> Agent: Reload configuration.
    ReloadConfig,
    /// Service -> Agent: Enable/disable subsystem.
    SetSubsystemEnabled { subsystem: String, enabled: bool },
    /// Bidirectional: Heartbeat.
    Heartbeat,
    /// Bidirectional: Ping/Pong for latency measurement.
    Ping(u64),
    Pong(u64),
}

/// Application-wide configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub service: ServiceConfig,
    pub agent: AgentConfig,
    pub graphics: GraphicsConfig,
    pub audio: AudioConfig,
    pub network: NetworkConfig,
    pub system_optimizer: SystemOptimizerConfig,
    pub logging: LoggingConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            service: ServiceConfig::default(),
            agent: AgentConfig::default(),
            graphics: GraphicsConfig::default(),
            audio: AudioConfig::default(),
            network: NetworkConfig::default(),
            system_optimizer: SystemOptimizerConfig::default(),
            logging: LoggingConfig::default(),
        }
    }
}

/// Windows Service configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceConfig {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub auto_start: bool,
}

impl Default for ServiceConfig {
    fn default() -> Self {
        Self {
            name: "GamingPerformanceService".to_string(),
            display_name: "Gaming Performance Service".to_string(),
            description: "Background gaming optimization service".to_string(),
            auto_start: true,
        }
    }
}

/// User-session Agent configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentConfig {
    pub auto_start: bool,
    pub detection_interval_ms: u64,
    pub metrics_interval_ms: u64,
    pub max_recovery_attempts: u32,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            auto_start: true,
            detection_interval_ms: 1000,
            metrics_interval_ms: 5000,
            max_recovery_attempts: 3,
        }
    }
}

/// Graphics engine configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphicsConfig {
    pub capture: CaptureConfig,
    pub upscaling: UpscalingConfig,
    pub sharpening: SharpeningConfig,
    pub frame_generation: FrameGenerationConfig,
    pub frame_pacing: FramePacingConfig,
}

impl Default for GraphicsConfig {
    fn default() -> Self {
        Self {
            capture: CaptureConfig::default(),
            upscaling: UpscalingConfig::default(),
            sharpening: SharpeningConfig::default(),
            frame_generation: FrameGenerationConfig::default(),
            frame_pacing: FramePacingConfig::default(),
        }
    }
}

/// Capture configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureConfig {
    pub preferred_backend: CaptureBackend,
    pub fallback_backends: Vec<CaptureBackend>,
    pub target_fps: u32,
    pub max_capture_latency_ms: u32,
    pub enable_gpu_sharing: bool,
}

impl Default for CaptureConfig {
    fn default() -> Self {
        Self {
            preferred_backend: CaptureBackend::WindowsGraphicsCapture,
            fallback_backends: vec![CaptureBackend::DxgiDesktopDuplication],
            target_fps: 144,
            max_capture_latency_ms: 16,
            enable_gpu_sharing: true,
        }
    }
}

/// Capture backend types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureBackend {
    WindowsGraphicsCapture,
    DxgiDesktopDuplication,
    Direct3DTextureSharing,
}

/// Upscaling configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpscalingConfig {
    pub enabled: bool,
    pub preferred_algorithm: UpscalingAlgorithm,
    pub target_scale_factor: f32,
    pub quality_mode: UpscalingQuality,
    pub enable_sharpening: bool,
}

impl Default for UpscalingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            preferred_algorithm: UpscalingAlgorithm::Auto,
            target_scale_factor: 1.5,
            quality_mode: UpscalingQuality::Balanced,
            enable_sharpening: true,
        }
    }
}

/// Upscaling algorithms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalingAlgorithm {
    Auto,
    Fsr1,
    IntegerScaling,
    Bilinear,
    Lanczos,
    NvidiaNis,
}

/// Upscaling quality presets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpscalingQuality {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

/// Sharpening configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SharpeningConfig {
    pub enabled: bool,
    pub intensity: f32,
    pub adaptive: bool,
}

impl Default for SharpeningConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            intensity: 0.5,
            adaptive: true,
        }
    }
}

/// Frame generation configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameGenerationConfig {
    pub enabled: bool,
    pub min_input_fps: u32,
    pub max_gpu_usage_percent: u8,
    pub target_latency_ms: u32,
    pub adaptive_quality: bool,
}

impl Default for FrameGenerationConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            min_input_fps: 30,
            max_gpu_usage_percent: 80,
            target_latency_ms: 16,
            adaptive_quality: true,
        }
    }
}

/// Frame pacing configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FramePacingConfig {
    pub enabled: bool,
    pub target_frame_time_ms: f64,
    pub max_frame_queue_size: u32,
}

impl Default for FramePacingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            target_frame_time_ms: 16.67, // 60 FPS
            max_frame_queue_size: 3,
        }
    }
}

/// Audio engine configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioConfig {
    pub enabled: bool,
    pub voice_clarity: VoiceClarityConfig,
    pub footstep_enhancement: FootstepEnhancementConfig,
    pub noise_reduction: NoiseReductionConfig,
    pub processing_latency_ms: u32,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            voice_clarity: VoiceClarityConfig::default(),
            footstep_enhancement: FootstepEnhancementConfig::default(),
            noise_reduction: NoiseReductionConfig::default(),
            processing_latency_ms: 10,
        }
    }
}

/// Voice clarity configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoiceClarityConfig {
    pub enabled: bool,
    pub enhancement_strength: f32,
    pub noise_gate_threshold_db: f32,
}

impl Default for VoiceClarityConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            enhancement_strength: 0.5,
            noise_gate_threshold_db: -40.0,
        }
    }
}

/// Footstep enhancement configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FootstepEnhancementConfig {
    pub enabled: bool,
    pub frequency_range_hz: (f32, f32),
    pub gain_db: f32,
}

impl Default for FootstepEnhancementConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            frequency_range_hz: (200.0, 2000.0),
            gain_db: 6.0,
        }
    }
}

/// Noise reduction configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseReductionConfig {
    pub enabled: bool,
    pub reduction_strength: f32,
    pub preserve_spatial: bool,
}

impl Default for NoiseReductionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            reduction_strength: 0.3,
            preserve_spatial: true,
        }
    }
}

/// Network engine configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkConfig {
    pub enabled: bool,
    pub ping_interval_ms: u64,
    pub packet_loss_threshold_percent: f32,
    pub jitter_threshold_ms: f32,
    pub enable_qos: bool,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            ping_interval_ms: 5000,
            packet_loss_threshold_percent: 1.0,
            jitter_threshold_ms: 30.0,
            enable_qos: false,
        }
    }
}

/// System optimizer configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemOptimizerConfig {
    pub enabled: bool,
    pub cpu_monitoring: bool,
    pub memory_management: bool,
    pub gpu_monitoring: bool,
    pub thermal_awareness: bool,
    pub adaptive_resource_allocation: bool,
    pub idle_cpu_threshold_percent: f32,
    pub idle_memory_threshold_mb: u64,
    pub idle_gpu_threshold_percent: f32,
}

impl Default for SystemOptimizerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            cpu_monitoring: true,
            memory_management: true,
            gpu_monitoring: true,
            thermal_awareness: true,
            adaptive_resource_allocation: true,
            idle_cpu_threshold_percent: 5.0,
            idle_memory_threshold_mb: 100,
            idle_gpu_threshold_percent: 2.0,
        }
    }
}

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub file_enabled: bool,
    pub file_path: Option<String>,
    pub max_file_size_mb: u64,
    pub max_files: u32,
    pub console_enabled: bool,
    pub json_format: bool,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            file_enabled: true,
            file_path: None,
            max_file_size_mb: 10,
            max_files: 5,
            console_enabled: false,
            json_format: true,
        }
    }
}

use std::fmt;