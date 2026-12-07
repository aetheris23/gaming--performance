//! Frame generation for motion interpolation.

mod optical_flow;
mod frame_interpolation;
mod frame_pacing;

pub use optical_flow::OpticalFlow;
pub use frame_interpolation::FrameInterpolator;
pub use frame_pacing::FramePacer;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{FrameGenerationConfig, GameInfo, FrameTiming}};
use super::FrameGenerator;
use gaming_performance_hardware_detection::HardwareDetector;

/// Frame generation engine.
pub struct FrameGenerator {
    config: FrameGenerationConfig,
    hardware_detector: Arc<HardwareDetector>,
    optical_flow: Option<OpticalFlow>,
    interpolator: Option<FrameInterpolator>,
    pacer: Option<FramePacer>,
    frame_history: Arc<RwLock<Vec<FrameTiming>>>,
    enabled: bool,
    running: bool,
    last_frame_time: std::time::Instant,
}

impl FrameGenerator {
    /// Create a new frame generator.
    pub async fn new(config: &FrameGenerationConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Creating frame generator");

        let mut optical_flow = None;
        let mut interpolator = None;
        let mut pacer = None;

        if config.enabled {
            if let Ok(of) = OpticalFlow::new().await {
                optical_flow = Some(of);
            }

            if let Ok(fi) = FrameInterpolator::new().await {
                interpolator = Some(fi);
            }

            if let Ok(fp) = FramePacer::new().await {
                pacer = Some(fp);
            }
        }

        Ok(Self {
            config: config.clone(),
            hardware_detector,
            optical_flow,
            interpolator,
            pacer,
            frame_history: Arc::new(RwLock::new(Vec::new())),
            enabled: config.enabled,
            running: false,
            last_frame_time: std::time::Instant::now(),
        })
    }

    /// Initialize the frame generator.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        if !self.enabled {
            return Ok(());
        }

        info!("Initializing frame generator");

        if let Some(of) = &mut self.optical_flow {
            of.initialize().await?;
        }

        if let Some(fi) = &mut self.interpolator {
            fi.initialize().await?;
        }

        if let Some(fp) = &mut self.pacer {
            fp.initialize(&self.config).await?;
        }

        Ok(())
    }

    /// Start frame generation.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running || !self.enabled {
            return Ok(());
        }

        info!("Starting frame generation");

        self.running = true;
        self.last_frame_time = std::time::Instant::now();
        Ok(())
    }

    /// Stop frame generation.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping frame generation");

        self.running = false;
        Ok(())
    }

    /// Generate an interpolated frame.
    pub async fn generate_frame(&mut self, frame: &crate::CapturedFrame) -> CoreResult<crate::CapturedFrame> {
        if !self.running || !self.enabled {
            return Ok(frame.clone());
        }

        // Check if we should generate a frame
        let now = std::time::Instant::now();
        let frame_time = now.duration_since(self.last_frame_time);
        let target_frame_time = std::time::Duration::from_millis(1000 / self.config.min_input_fps as u64);

        if frame_time < target_frame_time {
            // Not enough time passed, return original
            return Ok(frame.clone());
        }

        // Add to frame history
        let timing = FrameTiming {
            frame_number: 0, // Would track actual frame number
            cpu_time_ns: 0,
            gpu_time_ns: 0,
            present_time_ns: 0,
            display_time_ns: gaming_performance_core::utils::timestamp_nanos(),
            frame_duration_ns: frame_time.as_nanos() as u64,
        };

        self.frame_history.write().await.push(timing);

        // Keep only recent frames
        let mut history = self.frame_history.write().await;
        if history.len() > 60 {
            history.drain(0..history.len() - 60);
        }

        // Check if frame generation is beneficial
        if !self.should_generate_frame().await? {
            return Ok(frame.clone());
        }

        // Generate interpolated frame
        if let Some(interpolator) = &mut self.interpolator {
            let generated = interpolator.interpolate(frame).await?;
            self.last_frame_time = now;
            return Ok(generated);
        }

        Ok(frame.clone())
    }

    /// Check if frame generation should be performed.
    async fn should_generate_frame(&self) -> CoreResult<bool> {
        // Check GPU headroom
        // Check frame time stability
        // Check if enabled

        let history = self.frame_history.read().await;
        if history.len() < 10 {
            return Ok(false); // Need more samples
        }

        // Calculate frame time variance
        let frame_times: Vec<f64> = history.iter().map(|f| f.frame_duration_ns as f64 / 1_000_000.0).collect();
        let mean = frame_times.iter().sum::<f64>() / frame_times.len() as f64;
        let variance = frame_times.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / frame_times.len() as f64;
        let std_dev = variance.sqrt();

        // Only generate if frame times are stable (low variance)
        if std_dev > mean * 0.1 {
            return Ok(false); // Too much variance
        }

        Ok(true)
    }

    /// Set enabled state.
    pub async fn set_enabled(&mut self, enabled: bool) -> CoreResult<()> {
        self.enabled = enabled;
        if !enabled {
            self.stop().await?;
        } else {
            self.start().await?;
        }
        Ok(())
    }

    /// Check if running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

/// Captured frame data (re-export from capture crate).
pub use gaming_performance_capture::CapturedFrame;