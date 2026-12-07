//! Hardware detection for Gaming Performance.
//!
//! This crate detects CPU, GPU, memory, and other hardware capabilities
//! to enable adaptive optimization based on available hardware.

pub use crate::{
    detect_cpu, detect_gpus, detect_gpus_dxgi, detect_gpus_wmi, detect_memory,
    detect_vendor_from_name, find_primary_gpu, get_os_version, detect_laptop,
    detect_thermal_throttling, detect_cpu_features,
    HardwareDetector, HardwareFeature, HardwareInfo, CpuInfo, GpuInfo, MemoryInfo, GpuVendor,
    global_detector, get_hardware_info, supports_feature,
};

use std::sync::Arc;
use std::time::Duration;
use sysinfo::{System, SystemExt, CpuExt, DiskExt, NetworkExt};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{HardwareInfo, CpuInfo, GpuInfo, MemoryInfo, GpuVendor}};

/// Hardware detector that caches detection results.
pub struct HardwareDetector {
    system: Arc<RwLock<System>>,
    cached_info: Arc<RwLock<Option<HardwareInfo>>>,
    cache_duration: Duration,
}

impl HardwareDetector {
    /// Create a new hardware detector.
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        Self {
            system: Arc::new(RwLock::new(system)),
            cached_info: Arc::new(RwLock::new(None)),
            cache_duration: Duration::from_secs(60), // Cache for 1 minute
        }
    }

    /// Get hardware information, using cache if valid.
    pub async fn get_hardware_info(&self) -> CoreResult<HardwareInfo> {
        // Check cache
        if let Some(cached) = self.cached_info.read().await.as_ref() {
            return Ok(cached.clone());
        }

        // Refresh and detect
        let info = self.detect_hardware().await?;
        *self.cached_info.write().await = Some(info.clone());
        Ok(info)
    }

    /// Force refresh hardware information.
    pub async fn refresh(&self) -> CoreResult<HardwareInfo> {
        let mut system = self.system.write().await;
        system.refresh_all();
        drop(system);

        *self.cached_info.write().await = None;
        self.get_hardware_info().await
    }

    /// Detect all hardware information.
    async fn detect_hardware(&self) -> CoreResult<HardwareInfo> {
        info!("Detecting hardware...");

        let cpu = detect_cpu().await?;
        let gpus = detect_gpus().await?;
        let memory = detect_memory().await?;
        let primary_gpu_index = find_primary_gpu(&gpus);
        let os_version = get_os_version();
        let is_laptop = detect_laptop().await?;
        let thermal_throttling = detect_thermal_throttling().await?;

        let info = HardwareInfo {
            cpu,
            gpus,
            primary_gpu_index,
            memory,
            os_version,
            is_laptop,
            thermal_throttling,
        };

        info!("Hardware detection complete: {} CPU cores, {} GPUs, {} MB RAM",
            info.cpu.logical_processors, info.gpus.len(), info.memory.total_physical_mb);

        Ok(info)
    }

    /// Get CPU information only.
    pub async fn get_cpu_info(&self) -> CoreResult<CpuInfo> {
        Ok(self.get_hardware_info().await?.cpu)
    }

    /// Get GPU information only.
    pub async fn get_gpu_info(&self) -> CoreResult<Vec<GpuInfo>> {
        Ok(self.get_hardware_info().await?.gpus)
    }

    /// Get primary GPU.
    pub async fn get_primary_gpu(&self) -> CoreResult<Option<GpuInfo>> {
        let info = self.get_hardware_info().await?;
        Ok(info.primary_gpu_index.and_then(|i| info.gpus.get(i).cloned()))
    }

    /// Check if hardware supports a specific feature.
    pub async fn supports_feature(&self, feature: HardwareFeature) -> CoreResult<bool> {
        let info = self.get_hardware_info().await?;
        Ok(feature.is_supported(&info))
    }
}

impl Default for HardwareDetector {
    fn default() -> Self {
        Self::new()
    }
}

/// Hardware features that can be checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardwareFeature {
    DirectX11,
    DirectX12,
    Vulkan,
    Cuda,
    OpenCL,
    HardwareEncoding,
    HardwareDecoding,
    RayTracing,
    MeshShaders,
    VariableRateShading,
    SamplerFeedback,
    DirectStorage,
    AutoHDR,
    IntelXeSS,
    NvidiaDLSS,
    AmdFSR,
    FrameGeneration,
    IntegerScaling,
}

impl HardwareFeature {
    /// Check if this feature is supported by the hardware.
    pub fn is_supported(&self, info: &HardwareInfo) -> bool {
        match self {
            HardwareFeature::DirectX11 => info.gpus.iter().any(|g| g.supports_dx11),
            HardwareFeature::DirectX12 => info.gpus.iter().any(|g| g.supports_dx12),
            HardwareFeature::Vulkan => info.gpus.iter().any(|g| g.supports_vulkan),
            HardwareFeature::Cuda => info.gpus.iter().any(|g| g.supports_cuda),
            HardwareFeature::OpenCL => info.gpus.iter().any(|g| g.supports_opencl),
            HardwareFeature::HardwareEncoding => info.gpus.iter().any(|g| {
                matches!(g.vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd)
            }),
            HardwareFeature::HardwareDecoding => info.gpus.iter().any(|g| {
                matches!(g.vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd)
            }),
            HardwareFeature::RayTracing => info.gpus.iter().any(|g| {
                matches!(g.vendor, GpuVendor::Nvidia | GpuVendor::Amd) && g.supports_dx12
            }),
            HardwareFeature::MeshShaders => info.gpus.iter().any(|g| g.supports_dx12),
            HardwareFeature::VariableRateShading => info.gpus.iter().any(|g| g.supports_dx12),
            HardwareFeature::SamplerFeedback => info.gpus.iter().any(|g| g.supports_dx12),
            HardwareFeature::DirectStorage => info.gpus.iter().any(|g| g.supports_dx12),
            HardwareFeature::AutoHDR => info.os_version.contains("Windows 11") || info.os_version.contains("10.0.22000"),
            HardwareFeature::IntelXeSS => info.gpus.iter().any(|g| matches!(g.vendor, GpuVendor::Intel)),
            HardwareFeature::NvidiaDLSS => info.gpus.iter().any(|g| matches!(g.vendor, GpuVendor::Nvidia)),
            HardwareFeature::AmdFSR => true, // FSR works on any GPU
            HardwareFeature::FrameGeneration => info.gpus.iter().any(|g| g.supports_dx12 && g.dedicated_memory_mb >= 4096),
            HardwareFeature::IntegerScaling => info.gpus.iter().any(|g| g.supports_dx11),
        }
    }
}

/// Detect CPU information.
async fn detect_cpu() -> CoreResult<CpuInfo> {
    let mut system = System::new_all();
    system.refresh_cpu_all();
    system.refresh_cpu_specifics(sysinfo::CpuRefreshKind::everything());

    let cpus = system.cpus();
    if cpus.is_empty() {
        return Err(CoreError::hardware_not_supported("No CPUs detected"));
    }

    let cpu = &cpus[0];
    let vendor = cpu.vendor_id().to_string();
    let name = cpu.brand().to_string();
    let cores = cpu.physical_core_count().unwrap_or(cpus.len()) as u32;
    let logical_processors = cpus.len() as u32;
    let frequency = cpu.frequency() as u64;

    // Detect instruction set support
    let (supports_avx, supports_avx2, supports_avx512, supports_sse41, supports_sse42) = detect_cpu_features();

    Ok(CpuInfo {
        name,
        vendor,
        cores,
        logical_processors,
        base_frequency_mhz: frequency,
        max_frequency_mhz: frequency, // sysinfo doesn't easily provide max turbo
        l1_cache_kb: 0, // Would need CPUID
        l2_cache_kb: 0,
        l3_cache_kb: 0,
        supports_avx,
        supports_avx2,
        supports_avx512,
        supports_sse41,
        supports_sse42,
    })
}

/// Detect CPU instruction set features.
fn detect_cpu_features() -> (bool, bool, bool, bool, bool) {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::is_x86_feature_detected;
        (
            is_x86_feature_detected!("avx"),
            is_x86_feature_detected!("avx2"),
            is_x86_feature_detected!("avx512f"),
            is_x86_feature_detected!("sse4.1"),
            is_x86_feature_detected!("sse4.2"),
        )
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        (false, false, false, false, false)
    }
}

/// Detect GPU information using WMI and DXGI.
async fn detect_gpus() -> CoreResult<Vec<GpuInfo>> {
    let mut gpus = Vec::new();

    // Try DXGI first for accurate GPU info
    if let Ok(dxgi_gpus) = detect_gpus_dxgi().await {
        gpus.extend(dxgi_gpus);
    }

    // Fallback to WMI if DXGI failed
    if gpus.is_empty() {
        if let Ok(wmi_gpus) = detect_gpus_wmi().await {
            gpus.extend(wmi_gpus);
        }
    }

    // If still empty, add a generic entry
    if gpus.is_empty() {
        gpus.push(GpuInfo {
            vendor: GpuVendor::Unknown,
            name: "Unknown GPU".to_string(),
            device_id: 0,
            driver_version: "Unknown".to_string(),
            dedicated_memory_mb: 0,
            shared_memory_mb: 0,
            is_integrated: false,
            supports_dx11: false,
            supports_dx12: false,
            supports_vulkan: false,
            supports_cuda: false,
            supports_opencl: false,
        });
    }

    Ok(gpus)
}

/// Detect GPUs using DXGI.
async fn detect_gpus_dxgi() -> CoreResult<Vec<GpuInfo>> {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIFactory1, IDXGIAdapter1, DXGI_ADAPTER_DESC1,
    };
    use windows::core::Interface;

    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let mut gpus = Vec::new();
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
            if desc.Flags & 0x2 != 0 { // DXGI_ADAPTER_FLAG_SOFTWARE
                index += 1;
                continue;
            }

            let vendor_id = desc.VendorId;
            let device_id = desc.DeviceId;
            let name = String::from_utf16_lossy(&desc.Description)
                .trim_end_matches('\0')
                .to_string();

            let vendor = match vendor_id {
                0x8086 => GpuVendor::Intel,
                0x10DE => GpuVendor::Nvidia,
                0x1002 => GpuVendor::Amd,
                0x1414 => GpuVendor::Microsoft, // WARP
                _ => GpuVendor::Unknown,
            };

            let dedicated_memory_mb = (desc.DedicatedVideoMemory / 1024 / 1024) as u64;
            let shared_memory_mb = (desc.SharedSystemMemory / 1024 / 1024) as u64;
            let is_integrated = (desc.DedicatedVideoMemory == 0) || (vendor == GpuVendor::Intel && dedicated_memory_mb < 1024);

            // Check API support (simplified)
            let supports_dx11 = true; // Most modern GPUs support DX11
            let supports_dx12 = vendor != GpuVendor::Unknown && dedicated_memory_mb > 0;
            let supports_vulkan = matches!(vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd);
            let supports_cuda = matches!(vendor, GpuVendor::Nvidia);
            let supports_opencl = matches!(vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd);

            gpus.push(GpuInfo {
                vendor,
                name,
                device_id,
                driver_version: "Unknown".to_string(), // Would need more WMI queries
                dedicated_memory_mb,
                shared_memory_mb,
                is_integrated,
                supports_dx11,
                supports_dx12,
                supports_vulkan,
                supports_cuda,
                supports_opencl,
            });

            index += 1;
        }

        Ok(gpus)
    }
}

/// Detect GPUs using WMI.
async fn detect_gpus_wmi() -> CoreResult<Vec<GpuInfo>> {
    use wmi::{WMIConnection, WMIDateTime};
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Win32VideoController {
        Name: Option<String>,
        AdapterRAM: Option<u64>,
        DriverVersion: Option<String>,
        VideoProcessor: Option<String>,
        PNPDeviceID: Option<String>,
    }

    let conn = WMIConnection::new().map_err(|e| CoreError::internal(format!("WMI connection failed: {e}")))?;
    let results: Vec<Win32VideoController> = conn.query("SELECT Name, AdapterRAM, DriverVersion, VideoProcessor, PNPDeviceID FROM Win32_VideoController")
        .map_err(|e| CoreError::internal(format!("WMI query failed: {e}")))?;

    let mut gpus = Vec::new();
    for controller in results {
        let name = controller.Name.unwrap_or_else(|| "Unknown GPU".to_string());
        let vendor = detect_vendor_from_name(&name);
        let dedicated_memory_mb = controller.AdapterRAM.map(|b| b / 1024 / 1024).unwrap_or(0);

        gpus.push(GpuInfo {
            vendor,
            name,
            device_id: 0,
            driver_version: controller.DriverVersion.unwrap_or_else(|| "Unknown".to_string()),
            dedicated_memory_mb,
            shared_memory_mb: 0,
            is_integrated: matches!(vendor, GpuVendor::Intel) && dedicated_memory_mb < 1024,
            supports_dx11: true,
            supports_dx12: matches!(vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd),
            supports_vulkan: matches!(vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd),
            supports_cuda: matches!(vendor, GpuVendor::Nvidia),
            supports_opencl: matches!(vendor, GpuVendor::Intel | GpuVendor::Nvidia | GpuVendor::Amd),
        });
    }

    Ok(gpus)
}

/// Detect GPU vendor from name string.
fn detect_vendor_from_name(name: &str) -> GpuVendor {
    let name_lower = name.to_lowercase();
    if name_lower.contains("intel") || name_lower.contains("hd graphics") || name_lower.contains("iris") || name_lower.contains("uhd") {
        GpuVendor::Intel
    } else if name_lower.contains("nvidia") || name_lower.contains("geforce") || name_lower.contains("quadro") || name_lower.contains("rtx") || name_lower.contains("gtx") {
        GpuVendor::Nvidia
    } else if name_lower.contains("amd") || name_lower.contains("radeon") || name_lower.contains("rx ") || name_lower.contains("vega") {
        GpuVendor::Amd
    } else if name_lower.contains("microsoft") || name_lower.contains("warp") || name_lower.contains("basic render") {
        GpuVendor::Microsoft
    } else {
        GpuVendor::Unknown
    }
}

/// Find the primary GPU index (prefer dedicated over integrated).
fn find_primary_gpu(gpus: &[GpuInfo]) -> Option<usize> {
    // Prefer dedicated GPU
    for (i, gpu) in gpus.iter().enumerate() {
        if !gpu.is_integrated && gpu.dedicated_memory_mb > 0 {
            return Some(i);
        }
    }

    // Fall back to first GPU with memory
    for (i, gpu) in gpus.iter().enumerate() {
        if gpu.dedicated_memory_mb > 0 || gpu.shared_memory_mb > 0 {
            return Some(i);
        }
    }

    // Last resort: first GPU
    if !gpus.is_empty() {
        Some(0)
    } else {
        None
    }
}

/// Detect memory information.
fn detect_memory() -> CoreResult<MemoryInfo> {
    let mut system = System::new_all();
    system.refresh_memory();

    Ok(MemoryInfo {
        total_physical_mb: system.total_memory() / 1024 / 1024,
        available_physical_mb: system.available_memory() / 1024 / 1024,
        total_virtual_mb: 0, // Would need Windows API
        available_virtual_mb: 0,
    })
}

/// Get OS version string.
fn get_os_version() -> String {
    use windows::Win32::System::SystemInformation::GetVersion;
    use windows::Win32::Foundation::HRESULT;

    // Simplified - would use RtlGetVersion or VersionHelpers in practice
    "Windows 10/11".to_string()
}

/// Detect if running on a laptop.
async fn detect_laptop() -> CoreResult<bool> {
    use wmi::WMIConnection;

    #[derive(serde::Deserialize)]
    struct Win32SystemEnclosure {
        ChassisTypes: Option<Vec<u16>>,
    }

    let conn = WMIConnection::new().map_err(|e| CoreError::internal(format!("WMI connection failed: {e}")))?;
    let results: Vec<Win32SystemEnclosure> = conn.query("SELECT ChassisTypes FROM Win32_SystemEnclosure")
        .map_err(|e| CoreError::internal(format!("WMI query failed: {e}")))?;

    // Chassis types: 8=Portable, 9=Laptop, 10=Notebook, 14=Sub Notebook, 30=Tablet
    let laptop_types = [8, 9, 10, 14, 30];

    for enclosure in results {
        if let Some(types) = enclosure.ChassisTypes {
            if types.iter().any(|t| laptop_types.contains(t)) {
                return Ok(true);
            }
        }
    }

    Ok(false)
}

/// Detect thermal throttling.
async fn detect_thermal_throttling() -> CoreResult<bool> {
    // This would require reading thermal zones or using WMI
    // For now, return false
    Ok(false)
}

/// Global hardware detector instance.
static GLOBAL_DETECTOR: once_cell::sync::Lazy<HardwareDetector> = once_cell::sync::Lazy::new(HardwareDetector::new);

/// Get the global hardware detector.
pub fn global_detector() -> &'static HardwareDetector {
    &GLOBAL_DETECTOR
}

/// Convenience function to get hardware info.
pub async fn get_hardware_info() -> CoreResult<HardwareInfo> {
    global_detector().get_hardware_info().await
}

/// Convenience function to check feature support.
pub async fn supports_feature(feature: HardwareFeature) -> CoreResult<bool> {
    global_detector().supports_feature(feature).await
}