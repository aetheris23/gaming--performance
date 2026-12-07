//! Windows Graphics Capture backend.

use std::sync::Arc;
use windows::Win32::Graphics::Capture::{
    GraphicsCaptureItem, GraphicsCaptureSession, Direct3D11CaptureFramePool,
    Direct3D11CaptureFramePoolOptions, Direct3D11CaptureFrame,
};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_TEXTURE2D_DESC,
    D3D11_BIND_SHADER_RESOURCE, D3D11_USAGE_DEFAULT, D3D11_CPU_ACCESS_FLAG,
    D3D11_SUBRESOURCE_DATA,
};
use windows::Win32::Graphics::Dxgi::{
    IDXGIDevice, IDXGIAdapter, IDXGIFactory1, DXGI_FORMAT_B8G8R8A8_UNORM,
};
use windows::Win32::Foundation::HWND;
use windows::core::Interface;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{CaptureConfig, GameInfo}};
use super::{CaptureBackendTrait, CapturedFrame, TextureFormat};
use gaming_performance_hardware_detection::HardwareDetector;

/// Windows Graphics Capture backend.
pub struct WindowsGraphicsCapture {
    config: CaptureConfig,
    hardware_detector: Arc<HardwareDetector>,
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    capture_item: Option<GraphicsCaptureItem>,
    frame_pool: Option<Direct3D11CaptureFramePool>,
    capture_session: Option<GraphicsCaptureSession>,
    target_window: Option<HWND>,
    running: bool,
}

impl WindowsGraphicsCapture {
    /// Create a new Windows Graphics Capture backend.
    pub async fn new(config: &CaptureConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Initializing Windows Graphics Capture");

        // Get D3D11 device from hardware detector or create new
        // For now, we'll create a basic device
        let device = Self::create_device().await?;

        Ok(Self {
            config: config.clone(),
            hardware_detector,
            device: Some(device),
            context: None,
            capture_item: None,
            frame_pool: None,
            capture_session: None,
            target_window: None,
            running: false,
        })
    }

    /// Create a D3D11 device.
    async fn create_device() -> CoreResult<ID3D11Device> {
        // This would typically get the device from the graphics engine
        // For now, create a minimal device
        use windows::Win32::Graphics::Direct3D11::{
            D3D11CreateDevice, D3D_DRIVER_TYPE_HARDWARE, D3D11_SDK_VERSION,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D_FEATURE_LEVEL_11_0,
        };

        let mut device: Option<ID3D11Device> = None;
        let mut feature_level = 0;
        let mut context: Option<windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext> = None;

        unsafe {
            let hr = D3D11CreateDevice(
                None,
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                Some(&[D3D_FEATURE_LEVEL_11_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            );

            hr.map_err(|e| CoreError::internal(format!("D3D11CreateDevice failed: {e}")))?;
        }

        Ok(device.unwrap())
    }

    /// Create capture item for a window.
    fn create_capture_item(&mut self, window_handle: HWND) -> CoreResult<GraphicsCaptureItem> {
        let item = GraphicsCaptureItem::CreateFromWindow(window_handle)
            .map_err(|e| CoreError::internal(format!("CreateFromWindow failed: {e}")))?;
        Ok(item)
    }

    /// Create frame pool.
    fn create_frame_pool(&mut self, item: &GraphicsCaptureItem) -> CoreResult<Direct3D11CaptureFramePool> {
        let device = self.device.as_ref().unwrap();
        let d3d_device: ID3D11Device = device.clone();

        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            &d3d_device,
            DXGI_FORMAT_B8G8R8A8_UNORM,
            2, // Number of buffers
            &item.Size()?,
        ).map_err(|e| CoreError::internal(format!("CreateFreeThreaded failed: {e}")))?;

        Ok(pool)
    }
}

#[async_trait::async_trait]
impl CaptureBackendTrait for WindowsGraphicsCapture {
    async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        if self.target_window.is_none() {
            return Err(CoreError::invalid_state("No target window set"));
        }

        info!("Starting Windows Graphics Capture");

        let window = self.target_window.unwrap();

        // Create capture item
        let item = self.create_capture_item(window)?;
        self.capture_item = Some(item.clone());

        // Create frame pool
        let pool = self.create_frame_pool(&item)?;
        self.frame_pool = Some(pool.clone());

        // Create capture session
        let session = pool.CreateCaptureSession(item)
            .map_err(|e| CoreError::internal(format!("CreateCaptureSession failed: {e}")))?;
        self.capture_session = Some(session);

        // Start capture
        self.capture_session.as_ref().unwrap().StartCapture()
            .map_err(|e| CoreError::internal(format!("StartCapture failed: {e}")))?;

        self.running = true;
        info!("Windows Graphics Capture started");
        Ok(())
    }

    async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping Windows Graphics Capture");

        if let Some(session) = &self.capture_session {
            let _ = session.Close();
        }

        self.capture_session = None;
        self.frame_pool = None;
        self.capture_item = None;
        self.running = false;

        Ok(())
    }

    async fn capture_frame(&mut self) -> CoreResult<CapturedFrame> {
        if !self.running {
            return Err(CoreError::invalid_state("Capture not running"));
        }

        let pool = self.frame_pool.as_ref().unwrap();

        // Try to get next frame
        let frame_result = pool.TryGetNextFrame();

        match frame_result {
            Ok(frame) => {
                let frame: Direct3D11CaptureFrame = frame;
                let surface = frame.Surface()?;

                // Get texture
                let texture: ID3D11Texture2D = surface.cast()?;

                // Get texture description
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                texture.GetDesc(&mut desc);

                // In a real implementation, we'd copy the texture to a staging resource
                // and read it back, or keep it on GPU for further processing
                // For now, return a placeholder

                Ok(CapturedFrame {
                    width: desc.Width,
                    height: desc.Height,
                    format: TextureFormat::B8G8R8A8_UNORM,
                    timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
                    data: Vec::new(), // Would contain actual pixel data
                })
            }
            Err(_) => {
                // No frame available yet
                Err(CoreError::capture_failed("No frame available"))
            }
        }
    }

    async fn set_target_window(&mut self, window_handle: usize) -> CoreResult<()> {
        self.target_window = Some(HWND(window_handle as isize));
        debug!("Target window set: {:?}", self.target_window);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running
    }
}

use async_trait::async_trait;