//! Graphics processing pipeline.

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{GraphicsConfig, GameInfo, PerformanceMetrics, WindowRect}};
use gaming_performance_capture::CaptureBackend;
use gaming_performance_upscaling::Upscaler;
use gaming_performance_sharpening::Sharpener;
use gaming_performance_frame_generation::FrameGenerator;
use crate::{GraphicsDevice, QualityRecommendation, QualityLevel};

/// Graphics processing pipeline.
pub struct GraphicsPipeline {
    config: GraphicsConfig,
    device: Arc<GraphicsDevice>,
    capture: Option<CaptureBackend>,
    upscaler: Option<Upscaler>,
    sharpener: Option<Sharpener>,
    frame_generator: Option<FrameGenerator>,
    metrics: Arc<RwLock<PerformanceMetrics>>,
    running: bool,
    current_quality: QualityLevel,
    frame_generation_enabled: bool,
}

impl GraphicsPipeline {
    /// Create a new graphics pipeline.
    pub async fn new(config: &GraphicsConfig, device: &GraphicsDevice) -> CoreResult<Self> {
        info!("Creating graphics pipeline");

        let device = Arc::new(device.clone());

        // Initialize capture
        let capture = CaptureBackend::new(&config.capture, device.clone()).await?;

        // Initialize upscaler
        let upscaler = Upscaler::new(&config.upscaling, device.clone()).await?;

        // Initialize sharpener
        let sharpener = Sharpener::new(&config.sharpening, device.clone()).await?;

        // Initialize frame generator
        let frame_generator = FrameGenerator::new(&config.frame_generation, device.clone()).await?;

        Ok(Self {
            config: config.clone(),
            device,
            capture: Some(capture),
            upscaler: Some(upscaler),
            sharpener: Some(sharpener),
            frame_generator: Some(frame_generator),
            metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            running: false,
            current_quality: QualityLevel::Balanced,
            frame_generation_enabled: config.frame_generation.enabled,
        })
    }

    /// Start the pipeline.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting graphics pipeline");

        if let Some(capture) = &mut self.capture {
            capture.start().await?;
        }

        if let Some(upscaler) = &mut self.upscaler {
            upscaler.start().await?;
        }

        if let Some(sharpener) = &mut self.sharpener {
            sharpener.start().await?;
        }

        if self.frame_generation_enabled {
            if let Some(fg) = &mut self.frame_generator {
                fg.start().await?;
            }
        }

        self.running = true;
        info!("Graphics pipeline started");
        Ok(())
    }

    /// Stop the pipeline.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping graphics pipeline");

        if let Some(fg) = &mut self.frame_generator {
            fg.stop().await?;
        }

        if let Some(sharpener) = &mut self.sharpener {
            sharpener.stop().await?;
        }

        if let Some(upscaler) = &mut self.upscaler {
            upscaler.stop().await?;
        }

        if let Some(capture) = &mut self.capture {
            capture.stop().await?;
        }

        self.running = false;
        info!("Graphics pipeline stopped");
        Ok(())
    }

    /// Process a frame through the pipeline.
    pub async fn process_frame(&mut self, input_texture: &dyn std::any::Any) -> CoreResult<ProcessedFrame> {
        let start_time = std::time::Instant::now();

        // Capture frame (if not provided)
        let frame = if let Some(capture) = &mut self.capture {
            capture.capture_frame().await?
        } else {
            // Use provided texture
            CapturedFrame::from_texture(input_texture)?
        };

        // Upscale
        let upscaled = if let Some(upscaler) = &mut self.upscaler {
            upscaler.upscale(&frame).await?
        } else {
            frame
        };

        // Sharpen
        let sharpened = if let Some(sharpener) = &mut self.sharpener {
            sharpener.sharpen(&upscaled).await?
        } else {
            upscaled
        };

        // Frame generation
        let final_frame = if self.frame_generation_enabled {
            if let Some(fg) = &mut self.frame_generator {
                fg.generate_frame(&sharpened).await?
            } else {
                sharpened
            }
        } else {
            sharpened
        };

        let processing_time = start_time.elapsed();

        // Update metrics
        let mut metrics = self.metrics.write().await;
        metrics.processing_latency_ms = processing_time.as_secs_f64() * 1000.0;
        metrics.frames_generated += 1;

        Ok(ProcessedFrame {
            texture: final_frame,
            processing_time_ms: processing_time.as_secs_f64() * 1000.0,
        })
    }

    /// Apply quality settings.
    pub async fn apply_quality_settings(&mut self, recommendation: QualityRecommendation) -> CoreResult<()> {
        info!("Applying quality settings: {:?}", recommendation);

        self.current_quality = recommendation.upscaling_quality;
        self.frame_generation_enabled = recommendation.frame_generation_enabled;

        if let Some(upscaler) = &mut self.upscaler {
            upscaler.set_quality(recommendation.upscaling_quality).await?;
        }

        if let Some(sharpener) = &mut self.sharpener {
            sharpener.set_intensity(recommendation.sharpening_intensity).await?;
        }

        if let Some(fg) = &mut self.frame_generator {
            fg.set_enabled(recommendation.frame_generation_enabled).await?;
        }

        Ok(())
    }

    /// Get current metrics.
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Check if pipeline is running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

/// Captured frame data.
#[derive(Debug)]
pub struct CapturedFrame {
    // In reality, this would hold a GPU texture handle
    width: u32,
    height: u32,
    format: TextureFormat,
}

impl CapturedFrame {
    fn from_texture(_texture: &dyn std::any::Any) -> CoreResult<Self> {
        // Placeholder
        Ok(Self {
            width: 1920,
            height: 1080,
            format: TextureFormat::R8G8B8A8_UNORM,
        })
    }
}

/// Processed frame output.
#[derive(Debug)]
pub struct ProcessedFrame {
    pub texture: CapturedFrame,
    pub processing_time_ms: f64,
}

/// Texture formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    R8G8B8A8_UNORM,
    B8G8R8A8_UNORM,
    R16G16B16A16_FLOAT,
    R32G32B32A32_FLOAT,
}