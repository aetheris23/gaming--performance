//! Lanczos upscaling (high quality).

use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{UpscalingConfig, UpscalingQuality}};
use super::{UpscalerAlgorithm, CapturedFrame};

/// Lanczos upscaling (high quality).
pub struct LanczosUpscaler {
    config: Option<UpscalingConfig>,
    quality: UpscalingQuality,
    scale_factor: f32,
    kernel_size: u32,
}

impl LanczosUpscaler {
    /// Create a new Lanczos upscaler.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating Lanczos upscaler");
        Ok(Self {
            config: None,
            quality: UpscalingQuality::Balanced,
            scale_factor: 1.5,
            kernel_size: 3,
        })
    }

    /// Initialize the upscaler.
    pub async fn initialize(&mut self, config: &UpscalingConfig, quality: UpscalingQuality) -> CoreResult<()> {
        info!("Initializing Lanczos upscaling with quality: {:?}", quality);

        self.config = Some(config.clone());
        self.quality = quality;
        self.scale_factor = config.target_scale_factor;

        // Lanczos kernel size based on quality
        self.kernel_size = match quality {
            UpscalingQuality::UltraQuality => 4,
            UpscalingQuality::Quality => 3,
            UpscalingQuality::Balanced => 3,
            UpscalingQuality::Performance => 2,
            UpscalingQuality::UltraPerformance => 2,
        };

        Ok(())
    }

    /// Upscale a frame using Lanczos filtering.
    pub async fn upscale(&mut self, frame: &CapturedFrame) -> CoreResult<CapturedFrame> {
        let output_width = (frame.width as f32 * self.scale_factor) as u32;
        let output_height = (frame.height as f32 * self.scale_factor) as u32;

        // In a real implementation, this would use a Lanczos filter compute shader
        // Lanczos provides better quality than bilinear but is more expensive

        Ok(CapturedFrame {
            width: output_width,
            height: output_height,
            format: frame.format,
            timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
            data: Vec::new(),
        })
    }

    /// Set quality level.
    pub async fn set_quality(&mut self, quality: UpscalingQuality) -> CoreResult<()> {
        self.quality = quality;

        self.kernel_size = match quality {
            UpscalingQuality::UltraQuality => 4,
            UpscalingQuality::Quality => 3,
            UpscalingQuality::Balanced => 3,
            UpscalingQuality::Performance => 2,
            UpscalingQuality::UltraPerformance => 2,
        };

        Ok(())
    }

    /// Shutdown the upscaler.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down Lanczos upscaler");
        Ok(())
    }
}

impl UpscalerAlgorithm for LanczosUpscaler {
    async fn initialize(&mut self, config: &UpscalingConfig, quality: UpscalingQuality) -> CoreResult<()> {
        self.initialize(config, quality).await
    }

    async fn upscale(&mut self, frame: &CapturedFrame) -> CoreResult<CapturedFrame> {
        self.upscale(frame).await
    }

    async fn set_quality(&mut self, quality: UpscalingQuality) -> CoreResult<()> {
        self.set_quality(quality).await
    }

    async fn shutdown(&mut self) -> CoreResult<()> {
        self.shutdown().await
    }
}