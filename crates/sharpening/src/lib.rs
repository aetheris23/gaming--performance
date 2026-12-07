//! Image sharpening algorithms.

mod cas;
mod fsr_rcas;
mod adaptive;

pub use cas::CasSharpener;
pub use fsr_rcas::FsrRcasSharpener;
pub use adaptive::AdaptiveSharpener;

use std::sync::Arc;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{SharpeningConfig, GameInfo}};
use super::Sharpener;
use gaming_performance_hardware_detection::HardwareDetector;

/// Unified sharpener that manages multiple algorithms.
pub struct Sharpener {
    config: SharpeningConfig,
    hardware_detector: Arc<HardwareDetector>,
    cas: Option<CasSharpener>,
    fsr_rcas: Option<FsrRcasSharpener>,
    adaptive: Option<AdaptiveSharpener>,
    current_intensity: f32,
    running: bool,
}

impl Sharpener {
    /// Create a new sharpener.
    pub async fn new(config: &SharpeningConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Creating sharpener with intensity: {}", config.intensity);

        let mut cas = None;
        let mut fsr_rcas = None;
        let mut adaptive = None;

        // Initialize all available sharpeners
        if let Ok(s) = CasSharpener::new().await {
            cas = Some(s);
        }

        if let Ok(s) = FsrRcasSharpener::new().await {
            fsr_rcas = Some(s);
        }

        if let Ok(s) = AdaptiveSharpener::new().await {
            adaptive = Some(s);
        }

        Ok(Self {
            config: config.clone(),
            hardware_detector,
            cas,
            fsr_rcas,
            adaptive,
            current_intensity: config.intensity,
            running: false,
        })
    }

    /// Start the sharpener.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting sharpener with intensity: {}", self.current_intensity);

        // Initialize selected algorithm (prefer CAS for performance)
        if let Some(cas) = &mut self.cas {
            cas.initialize(&self.config).await?;
        } else if let Some(fsr) = &mut self.fsr_rcas {
            fsr.initialize(&self.config).await?;
        } else if let Some(adaptive) = &mut self.adaptive {
            adaptive.initialize(&self.config).await?;
        }

        self.running = true;
        Ok(())
    }

    /// Stop the sharpener.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping sharpener");

        if let Some(cas) = &mut self.cas {
            cas.shutdown().await?;
        }
        if let Some(fsr) = &mut self.fsr_rcas {
            fsr.shutdown().await?;
        }
        if let Some(adaptive) = &mut self.adaptive {
            adaptive.shutdown().await?;
        }

        self.running = false;
        Ok(())
    }

    /// Sharpen a frame.
    pub async fn sharpen(&mut self, frame: &crate::CapturedFrame) -> CoreResult<crate::CapturedFrame> {
        if !self.running {
            return Err(CoreError::invalid_state("Sharpener not running"));
        }

        // Try CAS first (best performance/quality balance)
        if let Some(cas) = &mut self.cas {
            return cas.sharpen(frame, self.current_intensity).await;
        }

        // Fallback to FSR RCAS
        if let Some(fsr) = &mut self.fsr_rcas {
            return fsr.sharpen(frame, self.current_intensity).await;
        }

        // Fallback to adaptive
        if let Some(adaptive) = &mut self.adaptive {
            return adaptive.sharpen(frame, self.current_intensity).await;
        }

        // No sharpener available, return original
        Ok(frame.clone())
    }

    /// Set sharpening intensity.
    pub async fn set_intensity(&mut self, intensity: f32) -> CoreResult<()> {
        self.current_intensity = intensity.clamp(0.0, 1.0);

        // Update all sharpeners
        if let Some(cas) = &mut self.cas {
            cas.set_intensity(self.current_intensity).await?;
        }
        if let Some(fsr) = &mut self.fsr_rcas {
            fsr.set_intensity(self.current_intensity).await?;
        }
        if let Some(adaptive) = &mut self.adaptive {
            adaptive.set_intensity(self.current_intensity).await?;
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