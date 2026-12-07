//! Graphics engine for Gaming Performance.
//!
//! This crate coordinates capture, upscaling, sharpening, and frame generation
//! to provide a complete graphics optimization pipeline.

mod engine;
mod pipeline;
mod device;

pub use engine::GraphicsEngine;
pub use pipeline::GraphicsPipeline;
pub use device::GraphicsDevice;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{GraphicsConfig, GameInfo, PerformanceMetrics, SubsystemStatus}};
use gaming_performance_hardware_detection::HardwareDetector;

/// Graphics engine that manages the full graphics pipeline.
pub struct GraphicsEngine {
    config: GraphicsConfig,
    device: Option<GraphicsDevice>,
    pipeline: Option<GraphicsPipeline>,
    capture_session: Option<CaptureSession>,
    hardware_detector: Arc<HardwareDetector>,
    metrics: Arc<RwLock<PerformanceMetrics>>,
    active: bool,
}

impl GraphicsEngine {
    /// Create a new graphics engine.
    pub async fn new(config: &GraphicsConfig) -> CoreResult<Self> {
        Ok(Self {
            config: config.clone(),
            device: None,
            pipeline: None,
            capture_session: None,
            hardware_detector: Arc::new(HardwareDetector::new()),
            metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            active: false,
        })
    }

    /// Initialize the graphics engine.
    pub async fn initialize(&mut self, hardware_detector: &HardwareDetector) -> CoreResult<()> {
        info!("Initializing graphics engine");

        // Create device
        let device = GraphicsDevice::new().await?;
        self.device = Some(device);

        // Create pipeline
        let pipeline = GraphicsPipeline::new(&self.config, self.device.as_ref().unwrap()).await?;
        self.pipeline = Some(pipeline);

        info!("Graphics engine initialized");
        Ok(())
    }

    /// Start capturing and processing for a game.
    pub async fn start_capture(&mut self, game_info: &GameInfo) -> CoreResult<()> {
        if self.active {
            return Ok(());
        }

        info!("Starting capture for game: {}", game_info.process_name);

        // Create capture session
        let capture = CaptureSession::new(&self.config.capture, game_info).await?;
        self.capture_session = Some(capture);

        // Start pipeline
        if let Some(pipeline) = &mut self.pipeline {
            pipeline.start().await?;
        }

        self.active = true;
        info!("Capture started");
        Ok(())
    }

    /// Stop capture and processing.
    pub async fn stop_capture(&mut self) -> CoreResult<()> {
        if !self.active {
            return Ok(());
        }

        info!("Stopping capture");

        // Stop pipeline
        if let Some(pipeline) = &mut self.pipeline {
            pipeline.stop().await?;
        }

        // Drop capture session
        self.capture_session = None;

        self.active = false;
        info!("Capture stopped");
        Ok(())
    }

    /// Shutdown the graphics engine.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down graphics engine");
        self.stop_capture().await?;
        self.pipeline = None;
        self.device = None;
        Ok(())
    }

    /// Get current performance metrics.
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Apply quality settings based on resource pressure.
    pub async fn apply_quality_settings(&mut self, recommendation: crate::QualityRecommendation) -> CoreResult<()> {
        if let Some(pipeline) = &mut self.pipeline {
            pipeline.apply_quality_settings(recommendation).await?;
        }
        Ok(())
    }

    /// Check if engine is active.
    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// Capture session for a specific game.
struct CaptureSession {
    game_info: GameInfo,
    frame_count: u64,
}

impl CaptureSession {
    async fn new(capture_config: &gaming_performance_core::types::CaptureConfig, game_info: &GameInfo) -> CoreResult<Self> {
        Ok(Self {
            game_info: game_info.clone(),
            frame_count: 0,
        })
    }
}

/// Quality recommendation for adaptive graphics.
#[derive(Debug, Clone)]
pub struct QualityRecommendation {
    pub upscaling_quality: QualityLevel,
    pub sharpening_intensity: f32,
    pub frame_generation_enabled: bool,
    pub target_fps: u32,
}

/// Quality levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}