//! Image upscaling algorithms.

mod fsr1;
mod integer_scaling;
mod bilinear;
mod lanczos;

pub use fsr1::Fsr1Upscaler;
pub use integer_scaling::IntegerScalingUpscaler;
pub use bilinear::BilinearUpscaler;
pub use lanczos::LanczosUpscaler;

use std::sync::Arc;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{UpscalingConfig, UpscalingAlgorithm, UpscalingQuality, GameInfo}};
use super::Upscaler;
use gaming_performance_hardware_detection::HardwareDetector;

/// Unified upscaler that manages multiple algorithms.
pub struct Upscaler {
    config: UpscalingConfig,
    hardware_detector: Arc<HardwareDetector>,
    current_algorithm: UpscalingAlgorithm,
    current_quality: UpscalingQuality,
    fsr1: Option<Fsr1Upscaler>,
    integer_scaling: Option<IntegerScalingUpscaler>,
    bilinear: Option<BilinearUpscaler>,
    lanczos: Option<LanczosUpscaler>,
    running: bool,
}

impl Upscaler {
    /// Create a new upscaler.
    pub async fn new(config: &UpscalingConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Creating upscaler with algorithm: {:?}", config.preferred_algorithm);

        let mut fsr1 = None;
        let mut integer_scaling = None;
        let mut bilinear = None;
        let mut lanczos = None;

        // Initialize all available algorithms
        if let Ok(u) = Fsr1Upscaler::new().await {
            fsr1 = Some(u);
        }

        if let Ok(u) = IntegerScalingUpscaler::new().await {
            integer_scaling = Some(u);
        }

        if let Ok(u) = BilinearUpscaler::new().await {
            bilinear = Some(u);
        }

        if let Ok(u) = LanczosUpscaler::new().await {
            lanczos = Some(u);
        }

        // Determine initial algorithm
        let algorithm = if config.preferred_algorithm == UpscalingAlgorithm::Auto {
            Self::select_best_algorithm(&hardware_detector).await?
        } else {
            config.preferred_algorithm
        };

        Ok(Self {
            config: config.clone(),
            hardware_detector,
            current_algorithm: algorithm,
            current_quality: config.quality_mode,
            fsr1,
            integer_scaling,
            bilinear,
            lanczos,
            running: false,
        })
    }

    /// Select the best algorithm for current hardware.
    async fn select_best_algorithm(hardware_detector: &HardwareDetector) -> CoreResult<UpscalingAlgorithm> {
        // Check for FSR support
        if hardware_detector.supports_feature(gaming_performance_hardware_detection::HardwareFeature::AmdFSR).await? {
            return Ok(UpscalingAlgorithm::Fsr1);
        }

        // Check for NVIDIA NIS
        if hardware_detector.supports_feature(gaming_performance_hardware_detection::HardwareFeature::NvidiaDLSS).await? {
            return Ok(UpscalingAlgorithm::NvidiaNis);
        }

        // Fallback to integer scaling for pixel-perfect
        Ok(UpscalingAlgorithm::IntegerScaling)
    }

    /// Start the upscaler.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting upscaler: {:?}", self.current_algorithm);

        // Initialize selected algorithm
        match self.current_algorithm {
            UpscalingAlgorithm::Fsr1 => {
                if let Some(fs) = &mut self.fsr1 {
                    fs.initialize(&self.config, self.current_quality).await?;
                }
            }
            UpscalingAlgorithm::IntegerScaling => {
                if let Some(is) = &mut self.integer_scaling {
                    is.initialize(&self.config, self.current_quality).await?;
                }
            }
            UpscalingAlgorithm::Bilinear => {
                if let Some(bl) = &mut self.bilinear {
                    bl.initialize(&self.config, self.current_quality).await?;
                }
            }
            UpscalingAlgorithm::Lanczos => {
                if let Some(lz) = &mut self.lanczos {
                    lz.initialize(&self.config, self.current_quality).await?;
                }
            }
            _ => {}
        }

        self.running = true;
        Ok(())
    }

    /// Stop the upscaler.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping upscaler");

        // Cleanup all algorithms
        if let Some(fs) = &mut self.fsr1 {
            fs.shutdown().await?;
        }
        if let Some(is) = &mut self.integer_scaling {
            is.shutdown().await?;
        }
        if let Some(bl) = &mut self.bilinear {
            bl.shutdown().await?;
        }
        if let Some(lz) = &mut self.lanczos {
            lz.shutdown().await?;
        }

        self.running = false;
        Ok(())
    }

    /// Upscale a frame.
    pub async fn upscale(&mut self, frame: &crate::CapturedFrame) -> CoreResult<crate::CapturedFrame> {
        if !self.running {
            return Err(CoreError::invalid_state("Upscaler not running"));
        }

        match self.current_algorithm {
            UpscalingAlgorithm::Fsr1 => {
                if let Some(fs) = &mut self.fsr1 {
                    return fs.upscale(frame).await;
                }
            }
            UpscalingAlgorithm::IntegerScaling => {
                if let Some(is) = &mut self.integer_scaling {
                    return is.upscale(frame).await;
                }
            }
            UpscalingAlgorithm::Bilinear => {
                if let Some(bl) = &mut self.bilinear {
                    return bl.upscale(frame).await;
                }
            }
            UpscalingAlgorithm::Lanczos => {
                if let Some(lz) = &mut self.lanczos {
                    return lz.upscale(frame).await;
                }
            }
            _ => {}
        }

        // Fallback: return original frame
        Ok(frame.clone())
    }

    /// Set quality level.
    pub async fn set_quality(&mut self, quality: UpscalingQuality) -> CoreResult<()> {
        self.current_quality = quality;

        match self.current_algorithm {
            UpscalingAlgorithm::Fsr1 => {
                if let Some(fs) = &mut self.fsr1 {
                    fs.set_quality(quality).await?;
                }
            }
            UpscalingAlgorithm::IntegerScaling => {
                if let Some(is) = &mut self.integer_scaling {
                    is.set_quality(quality).await?;
                }
            }
            UpscalingAlgorithm::Bilinear => {
                if let Some(bl) = &mut self.bilinear {
                    bl.set_quality(quality).await?;
                }
            }
            UpscalingAlgorithm::Lanczos => {
                if let Some(lz) = &mut self.lanczos {
                    lz.set_quality(quality).await?;
                }
            }
            _ => {}
        }

        Ok(())
    }

    /// Set algorithm.
    pub async fn set_algorithm(&mut self, algorithm: UpscalingAlgorithm) -> CoreResult<()> {
        if algorithm == self.current_algorithm {
            return Ok(());
        }

        // Shutdown current
        match self.current_algorithm {
            UpscalingAlgorithm::Fsr1 => {
                if let Some(fs) = &mut self.fsr1 {
                    fs.shutdown().await?;
                }
            }
            UpscalingAlgorithm::IntegerScaling => {
                if let Some(is) = &mut self.integer_scaling {
                    is.shutdown().await?;
                }
            }
            UpscalingAlgorithm::Bilinear => {
                if let Some(bl) = &mut self.bilinear {
                    bl.shutdown().await?;
                }
            }
            UpscalingAlgorithm::Lanczos => {
                if let Some(lz) = &mut self.lanczos {
                    lz.shutdown().await?;
                }
            }
            _ => {}
        }

        // Initialize new
        self.current_algorithm = algorithm;
        self.start().await
    }

    /// Check if running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

/// Captured frame data (re-export from capture crate).
pub use gaming_performance_capture::CapturedFrame;