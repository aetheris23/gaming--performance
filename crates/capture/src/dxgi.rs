//! DXGI Desktop Duplication capture backend.

use std::sync::Arc;
use windows::Win32::Graphics::Dxgi::{
    IDXGIFactory1, IDXGIAdapter1, IDXGIOutput, IDXGIOutput1, IDXGIOutputDuplication,
    IDXGIResource, DXGI_OUTDUPL_DESC, DXGI_OUTDUPL_FRAME_INFO, DXGI_FORMAT_B8G8R8A8_UNORM,
    CreateDXGIFactory1,
};
use windows::Win32::Graphics::Direct3D11::{
    ID3D11Device, ID3D11DeviceContext, ID3D11Texture2D, D3D11_TEXTURE2D_DESC,
    D3D11CreateDevice, D3D_DRIVER_TYPE_HARDWARE, D3D11_SDK_VERSION,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D_FEATURE_LEVEL_11_0,
};
use windows::Win32::Foundation::HWND;
use windows::core::Interface;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{CaptureConfig, GameInfo}};
use super::{CaptureBackendTrait, CapturedFrame, TextureFormat};
use gaming_performance_hardware_detection::HardwareDetector;

/// DXGI Desktop Duplication capture backend.
pub struct DxgiDesktopDuplication {
    config: CaptureConfig,
    hardware_detector: Arc<HardwareDetector>,
    device: Option<ID3D11Device>,
    context: Option<ID3D11DeviceContext>,
    duplication: Option<IDXGIOutputDuplication>,
    output: Option<IDXGIOutput1>,
    target_window: Option<HWND>,
    running: bool,
    frame_info: DXGI_OUTDUPL_FRAME_INFO,
}

impl DxgiDesktopDuplication {
    /// Create a new DXGI Desktop Duplication backend.
    pub async fn new(config: &CaptureConfig, hardware_detector: Arc<HardwareDetector>) -> CoreResult<Self> {
        info!("Initializing DXGI Desktop Duplication");

        // Create D3D11 device
        let (device, context) = Self::create_device().await?;

        // Get primary output
        let output = Self::get_primary_output().await?;

        Ok(Self {
            config: config.clone(),
            hardware_detector,
            device: Some(device),
            context: Some(context),
            duplication: None,
            output: Some(output),
            target_window: None,
            running: false,
            frame_info: DXGI_OUTDUPL_FRAME_INFO::default(),
        })
    }

    /// Create D3D11 device and context.
    async fn create_device() -> CoreResult<(ID3D11Device, windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext)> {
        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext> = None;
        let mut feature_level = 0;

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

        Ok((device.unwrap(), context.unwrap()))
    }

    /// Get primary output for duplication.
    async fn get_primary_output() -> CoreResult<IDXGIOutput1> {
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };

        // Get primary adapter
        let adapter: IDXGIAdapter1 = unsafe { factory.EnumAdapters1(0)? };

        // Get primary output
        let output: IDXGIOutput = unsafe { adapter.EnumOutputs(0)? };
        let output1: IDXGIOutput1 = output.cast()?;

        Ok(output1)
    }

    /// Create duplication interface.
    fn create_duplication(&mut self) -> CoreResult<()> {
        let output = self.output.as_ref().unwrap();
        let device = self.device.as_ref().unwrap();

        let duplication: IDXGIOutputDuplication = unsafe {
            output.DuplicateOutput(device)?
        };

        self.duplication = Some(duplication);
        Ok(())
    }
}

#[async_trait::async_trait]
impl CaptureBackendTrait for DxgiDesktopDuplication {
    async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting DXGI Desktop Duplication");

        self.create_duplication()?;
        self.running = true;

        info!("DXGI Desktop Duplication started");
        Ok(())
    }

    async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping DXGI Desktop Duplication");

        if let Some(duplication) = &self.duplication {
            let _ = unsafe { duplication.ReleaseFrame() };
        }

        self.duplication = None;
        self.running = false;

        Ok(())
    }

    async fn capture_frame(&mut self) -> CoreResult<CapturedFrame> {
        if !self.running {
            return Err(CoreError::invalid_state("Capture not running"));
        }

        let duplication = self.duplication.as_ref().unwrap();
        let context = self.context.as_ref().unwrap();

        // Acquire next frame
        let mut frame_info = DXGI_OUTDUPL_FRAME_INFO::default();
        let mut desktop_resource: Option<IDXGIResource> = None;

        let timeout_ms = 16; // ~60 FPS

        unsafe {
            let hr = duplication.AcquireNextFrame(
                timeout_ms,
                &mut frame_info,
                &mut desktop_resource,
            );

            if hr.0 == 0x887A0027 { // DXGI_ERROR_WAIT_TIMEOUT
                return Err(CoreError::capture_failed("Timeout waiting for frame"));
            }

            hr.map_err(|e| CoreError::internal(format!("AcquireNextFrame failed: {e}")))?;
        }

        self.frame_info = frame_info;

        // Get texture from resource
        let resource = desktop_resource.unwrap();
        let texture: ID3D11Texture2D = resource.cast()?;

        // Get texture description
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        texture.GetDesc(&mut desc);

        // Release frame
        unsafe {
            let _ = duplication.ReleaseFrame();
        }

        Ok(CapturedFrame {
            width: desc.Width,
            height: desc.Height,
            format: TextureFormat::B8G8R8A8_UNORM,
            timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
            data: Vec::new(),
        })
    }

    async fn set_target_window(&mut self, window_handle: usize) -> CoreResult<()> {
        // Desktop duplication captures entire desktop, not specific window
        // We'd need to crop to window rect in post-processing
        self.target_window = Some(HWND(window_handle as isize));
        debug!("Target window set for cropping: {:?}", self.target_window);
        Ok(())
    }

    fn is_running(&self) -> bool {
        self.running
    }
}

use async_trait::async_trait;