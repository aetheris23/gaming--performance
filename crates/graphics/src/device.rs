//! Graphics device management.

use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, D3D11_SDK_VERSION,
    D3D_DRIVER_TYPE_HARDWARE, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_CREATE_DEVICE_DEBUG,
    D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_12_0, D3D_FEATURE_LEVEL_12_1,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, IDXGIAdapter1, IDXGIAdapter, DXGI_ADAPTER_DESC1,
};
use windows::core::Interface;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::GpuVendor};

/// Graphics device wrapper.
pub struct GraphicsDevice {
    d3d11_device: Option<ID3D11Device>,
    d3d11_context: Option<ID3D11DeviceContext>,
    dxgi_factory: Option<IDXGIFactory1>,
    adapter: Option<IDXGIAdapter1>,
    adapter_desc: Option<DXGI_ADAPTER_DESC1>,
    feature_level: u32,
}

impl GraphicsDevice {
    /// Create a new graphics device.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating graphics device");

        // Create DXGI factory
        let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };

        // Enumerate adapters to find the best one
        let (adapter, adapter_desc) = Self::select_adapter(&factory).await?;

        // Create D3D11 device
        let (device, context, feature_level) = Self::create_device(&adapter).await?;

        info!("Graphics device created: {} (Feature Level: 0x{:x})",
            String::from_utf16_lossy(&adapter_desc.Description).trim_end_matches('\0'),
            feature_level);

        Ok(Self {
            d3d11_device: Some(device),
            d3d11_context: Some(context),
            dxgi_factory: Some(factory),
            adapter: Some(adapter),
            adapter_desc: Some(adapter_desc),
            feature_level,
        })
    }

    /// Select the best GPU adapter.
    async fn select_adapter(factory: &IDXGIFactory1) -> CoreResult<(IDXGIAdapter1, DXGI_ADAPTER_DESC1)> {
        let mut best_adapter: Option<IDXGIAdapter1> = None;
        let mut best_desc: Option<DXGI_ADAPTER_DESC1> = None;
        let mut best_score = 0;

        unsafe {
            let mut index = 0;
            loop {
                let adapter_result: Result<IDXGIAdapter1, _> = factory.EnumAdapters1(index);
                let adapter = match adapter_result {
                    Ok(a) => a,
                    Err(_) => break, // No more adapters
                };

                let mut desc = DXGI_ADAPTER_DESC1::default();
                adapter.GetDesc1(&mut desc)?;

                // Skip software adapters
                if desc.Flags & 0x2 != 0 {
                    index += 1;
                    continue;
                }

                // Score the adapter (prefer dedicated GPUs with more memory)
                let dedicated_mem = desc.DedicatedVideoMemory;
                let vendor_id = desc.VendorId;
                let mut score = (dedicated_mem / 1024 / 1024) as u32; // MB

                // Bonus for known dedicated GPU vendors
                match vendor_id {
                    0x10DE => score += 10000, // NVIDIA
                    0x1002 => score += 9000,  // AMD
                    0x8086 => score += 5000,  // Intel (integrated usually)
                    _ => {}
                }

                if score > best_score {
                    best_score = score;
                    best_adapter = Some(adapter);
                    best_desc = Some(desc);
                }

                index += 1;
            }
        }

        best_adapter.zip(best_desc)
            .ok_or_else(|| CoreError::hardware_not_supported("No suitable GPU adapter found"))
    }

    /// Create D3D11 device.
    async fn create_device(adapter: &IDXGIAdapter1) -> CoreResult<(ID3D11Device, ID3D11DeviceContext, u32)> {
        let feature_levels = [
            D3D_FEATURE_LEVEL_12_1,
            D3D_FEATURE_LEVEL_12_0,
            D3D_FEATURE_LEVEL_11_1,
            D3D_FEATURE_LEVEL_11_0,
        ];

        let mut device: Option<ID3D11Device> = None;
        let mut context: Option<ID3D11DeviceContext> = None;
        let mut feature_level = 0;

        unsafe {
            let hr = D3D11CreateDevice(
                Some(adapter.cast()?),
                D3D_DRIVER_TYPE_HARDWARE,
                None,
                D3D11_CREATE_DEVICE_BGRA_SUPPORT | D3D11_CREATE_DEVICE_DEBUG,
                Some(&feature_levels),
                D3D11_SDK_VERSION,
                Some(&mut device),
                Some(&mut feature_level),
                Some(&mut context),
            );

            hr.map_err(|e| CoreError::internal(format!("D3D11CreateDevice failed: {e}")))?;
        }

        Ok((device.unwrap(), context.unwrap(), feature_level))
    }

    /// Get the D3D11 device.
    pub fn d3d11_device(&self) -> Option<&ID3D11Device> {
        self.d3d11_device.as_ref()
    }

    /// Get the D3D11 device context.
    pub fn d3d11_context(&self) -> Option<&ID3D11DeviceContext> {
        self.d3d11_context.as_ref()
    }

    /// Get the DXGI factory.
    pub fn dxgi_factory(&self) -> Option<&IDXGIFactory1> {
        self.dxgi_factory.as_ref()
    }

    /// Get the adapter.
    pub fn adapter(&self) -> Option<&IDXGIAdapter1> {
        self.adapter.as_ref()
    }

    /// Get the adapter description.
    pub fn adapter_desc(&self) -> Option<&DXGI_ADAPTER_DESC1> {
        self.adapter_desc.as_ref()
    }

    /// Get the feature level.
    pub fn feature_level(&self) -> u32 {
        self.feature_level
    }

    /// Get GPU vendor.
    pub fn gpu_vendor(&self) -> GpuVendor {
        if let Some(desc) = &self.adapter_desc {
            match desc.VendorId {
                0x8086 => GpuVendor::Intel,
                0x10DE => GpuVendor::Nvidia,
                0x1002 => GpuVendor::Amd,
                0x1414 => GpuVendor::Microsoft,
                _ => GpuVendor::Unknown,
            }
        } else {
            GpuVendor::Unknown
        }
    }

    /// Check if device supports a feature level.
    pub fn supports_feature_level(&self, level: u32) -> bool {
        self.feature_level >= level
    }
}

impl Drop for GraphicsDevice {
    fn drop(&mut self) {
        debug!("Dropping graphics device");
        // COM objects are automatically released
    }
}