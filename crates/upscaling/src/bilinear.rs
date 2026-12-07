//! Bilinear upscaling (fallback).

use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{UpscalingConfig, UpscalingQuality}};
use super::{UpscalerAlgorithm, CapturedFrame};

/// Bilinear upscaling (simple fallback).
pub struct BilinearUpscaler {
    config: Option<UpscalingConfig>,
    quality: UpscalingQuality,
    scale_factor: f32,
}

impl BilinearUpscaler {
    /// Create a new bilinear upscaler.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating Bilinear upscaler");
        Ok(Self {
            config: None,
            quality: UpscalingQuality::Balanced,
            scale_factor: 1.5,
        })
    }

    /// Initialize the upscaler.
    pub async fn initialize(&mut self, config: &UpscalingConfig, quality: UpscalingQuality) -> CoreResult<()> {
        info!("Initializing Bilinear upscaling with quality: {:?}", quality);

        self.config = Some(config.clone());
        self.quality = quality;
        self.scale_factor = config.target_scale_factor;

        Ok(())
    }

    /// Upscale a frame using bilinear filtering.
    pub async fn upscale(&mut self, frame: &CapturedFrame) -> CoreResult<CapturedFrame> {
        let output_width = (frame.width as f32 * self.scale_factor) as u32;
        let output_height = (frame.height as f32 * self.scale_factor) as u32;

        // In a real implementation, this would use a bilinear filter shader
        // or simply use GPU's built-in bilinear filtering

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
        Ok(())
    }

    /// Shutdown the upscaler.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down Bilinear upscaler");
        Ok(())
    }
}

impl UpscalerAlgorithm for BilinearUpscaler {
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