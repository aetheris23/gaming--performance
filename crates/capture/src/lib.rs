//! Game capture backends.

mod backend;
mod wgc;
mod dxgi;

pub use backend::CaptureBackend;
pub use wgc::WindowsGraphicsCapture;
pub use dxgi::DxgiDesktopDuplication;

use std::sync::Arc;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{CaptureConfig, CaptureBackend as CaptureBackendType, GameInfo, WindowRect}};
use crate::wgc::WindowsGraphicsCapture;
use crate::dxgi::DxgiDesktopDuplication;
use gaming_performance_hardware_detection::HardwareDetector;

/// Capture backend trait.
#[async_trait::async_trait]
pub trait CaptureBackendTrait: Send + Sync {
    async fn start(&mut self) -> CoreResult<()>;
    async fn stop(&mut self) -> CoreResult<()>;
    async fn capture_frame(&mut self) -> CoreResult<CapturedFrame>;
    async fn set_target_window(&mut self, window_handle: usize) -> CoreResult<()>;
    fn is_running(&self) -> bool;
}

/// Captured frame data.
#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub format: TextureFormat,
    pub timestamp_ns: u64,
    // In reality, this would be a GPU texture handle
    pub data: Vec<u8>,
}

/// Texture formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    R8G8B8A8_UNORM,
    B8G8R8A8_UNORM,
    NV12,
    P010,
}

/// Unified capture backend that manages multiple backends.
pub struct CaptureBackend {
    config: CaptureConfig,
    primary: Option<Box<dyn CaptureBackendTrait>>,
    fallback: Vec<Box<dyn CaptureBackendTrait>>,
    current_backend: CaptureBackendType,
    hardware_detector: Arc<HardwareDetector>,
    running: bool,
}

impl CaptureBackend {
    /// Create a new capture backend.
    pub async fn new(config: &CaptureConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Creating capture backend: {:?}", config.preferred_backend);

        let mut primary: Option<Box<dyn CaptureBackendTrait>> = None;
        let mut fallback: Vec<Box<dyn CaptureBackendTrait>> = Vec::new();

        // Create primary backend
        primary = Some(Self::create_backend(config.preferred_backend, config, hardware_detector.clone()).await?);

        // Create fallback backends
        for backend_type in &config.fallback_backends {
            if *backend_type != config.preferred_backend {
                if let Ok(backend) = Self::create_backend(*backend_type, config, hardware_detector.clone()).await {
                    fallback.push(backend);
                }
            }
        }

        Ok(Self {
            config: config.clone(),
            primary,
            fallback,
            current_backend: config.preferred_backend,
            hardware_detector,
            running: false,
        })
    }

    /// Create a specific backend type.
    async fn create_backend(
        backend_type: CaptureBackendType,
        config: &CaptureConfig,
        hardware_detector: Arc<HardwareDetector>,
    ) -> CoreResult<Box<dyn CaptureBackendTrait>> {
        match backend_type {
            CaptureBackendType::WindowsGraphicsCapture => {
                let backend = WindowsGraphicsCapture::new(config, hardware_detector).await?;
                Ok(Box::new(backend))
            }
            CaptureBackendType::DxgiDesktopDuplication => {
                let backend = DxgiDesktopDuplication::new(config, hardware_detector).await?;
                Ok(Box::new(backend))
            }
            CaptureBackendType::Direct3DTextureSharing => {
                // Would implement Direct3D texture sharing
                Err(CoreError::feature_not_available("Direct3D texture sharing not implemented"))
            }
        }
    }

    /// Start the capture backend.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting capture backend: {:?}", self.current_backend);

        if let Some(primary) = &mut self.primary {
            primary.start().await?;
            self.running = true;
        } else {
            // Try fallbacks
            for backend in &mut self.fallback {
                if let Ok(()) = backend.start().await {
                    self.running = true;
                    break;
                }
            }
        }

        if !self.running {
            return Err(CoreError::capture_failed("All capture backends failed to start"));
        }

        Ok(())
    }

    /// Stop the capture backend.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping capture backend");

        if let Some(primary) = &mut self.primary {
            primary.stop().await?;
        }

        for backend in &mut self.fallback {
            backend.stop().await?;
        }

        self.running = false;
        Ok(())
    }

    /// Capture a frame.
    pub async fn capture_frame(&mut self) -> CoreResult<CapturedFrame> {
        if !self.running {
            return Err(CoreError::invalid_state("Capture not running"));
        }

        if let Some(primary) = &mut self.primary {
            match primary.capture_frame().await {
                Ok(frame) => return Ok(frame),
                Err(e) => {
                    warn!("Primary capture failed: {}, trying fallbacks", e);
                    // Try fallbacks
                    for backend in &mut self.fallback {
                        if let Ok(frame) = backend.capture_frame().await {
                            return Ok(frame);
                        }
                    }
                    return Err(e);
                }
            }
        }

        Err(CoreError::capture_failed("No active capture backend"))
    }

    /// Set target window.
    pub async fn set_target_window(&mut self, window_handle: usize) -> CoreResult<()> {
        if let Some(primary) = &mut self.primary {
            primary.set_target_window(window_handle).await?;
        }
        for backend in &mut self.fallback {
            let _ = backend.set_target_window(window_handle).await;
        }
        Ok(())
    }

    /// Check if running.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Get current backend type.
    pub fn current_backend(&self) -> CaptureBackendType {
        self.current_backend
    }
}

use async_trait::async_trait;