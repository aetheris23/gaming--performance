//! Resource management for Gaming Performance.
//!
//! This crate manages system resources (CPU, memory, GPU) and implements
//! adaptive resource allocation based on current system state and game requirements.

use std::sync::Arc;
use std::time::{Duration, Instant};
use parking_lot::RwLock;
use sysinfo::{System, SystemExt, CpuExt, PidExt, ProcessExt};
use tokio::sync::broadcast;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{PerformanceMetrics, HardwareInfo, GpuVendor}};
use gaming_performance_hardware_detection::HardwareDetector;

/// Resource pressure level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ResourcePressure {
    Low,
    Medium,
    High,
    Critical,
}

/// Resource budget for a subsystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceBudget {
    pub cpu_percent: u8,
    pub memory_mb: u64,
    pub gpu_percent: u8,
}

/// Resource allocation for a subsystem.
#[derive(Debug, Clone)]
pub struct ResourceAllocation {
    pub subsystem: String,
    pub budget: ResourceBudget,
    pub current_usage: ResourceUsage,
    pub priority: i32,
}

/// Current resource usage.
#[derive(Debug, Clone, Copy, Default)]
pub struct ResourceUsage {
    pub cpu_percent: f32,
    pub memory_mb: u64,
    pub gpu_percent: f32,
}

/// Resource manager configuration.
#[derive(Debug, Clone)]
pub struct ResourceManagerConfig {
    pub update_interval: Duration,
    pub idle_cpu_threshold: f32,
    pub idle_memory_threshold_mb: u64,
    pub idle_gpu_threshold: f32,
    pub pressure_high_threshold: f32,
    pub pressure_critical_threshold: f32,
    pub enable_adaptive_allocation: bool,
}

impl Default for ResourceManagerConfig {
    fn default() -> Self {
        Self {
            update_interval: Duration::from_millis(1000),
            idle_cpu_threshold: 5.0,
            idle_memory_threshold_mb: 100,
            idle_gpu_threshold: 2.0,
            pressure_high_threshold: 75.0,
            pressure_critical_threshold: 90.0,
            enable_adaptive_allocation: true,
        }
    }
}

/// Resource manager for adaptive resource allocation.
pub struct ResourceManager {
    config: ResourceManagerConfig,
    hardware_info: HardwareInfo,
    system: Arc<RwLock<System>>,
    allocations: Arc<RwLock<Vec<ResourceAllocation>>>,
    current_metrics: Arc<RwLock<PerformanceMetrics>>,
    pressure_level: Arc<RwLock<ResourcePressure>>,
    metrics_tx: broadcast::Sender<PerformanceMetrics>,
    pressure_tx: broadcast::Sender<ResourcePressure>,
    running: Arc<RwLock<bool>>,
}

impl ResourceManager {
    /// Create a new resource manager.
    pub async fn new(config: ResourceManagerConfig) -> CoreResult<Self> {
        let hardware_info = HardwareDetector::new().get_hardware_info().await?;
        let system = Arc::new(RwLock::new(System::new_all()));
        let (metrics_tx, _) = broadcast::channel(100);
        let (pressure_tx, _) = broadcast::channel(100);

        Ok(Self {
            config,
            hardware_info,
            system,
            allocations: Arc::new(RwLock::new(Vec::new())),
            current_metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            pressure_level: Arc::new(RwLock::new(ResourcePressure::Low)),
            metrics_tx,
            pressure_tx,
            running: Arc::new(RwLock::new(false)),
        })
    }

    /// Start the resource monitoring loop.
    pub async fn start(&self) -> CoreResult<()> {
        info!("Starting resource manager");
        *self.running.write() = true;

        let config = self.config.clone();
        let system = self.system.clone();
        let allocations = self.allocations.clone();
        let current_metrics = self.current_metrics.clone();
        let pressure_level = self.pressure_level.clone();
        let metrics_tx = self.metrics_tx.clone();
        let pressure_tx = self.pressure_tx.clone();
        let running = self.running.clone();
        let hardware_info = self.hardware_info.clone();

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(config.update_interval);

            while *running.read() {
                interval.tick().await;

                if let Err(e) = update_resources(
                    &config,
                    &system,
                    &allocations,
                    &current_metrics,
                    &pressure_level,
                    &metrics_tx,
                    &pressure_tx,
                    &hardware_info,
                ).await {
                    warn!("Resource update failed: {}", e);
                }
            }

            info!("Resource manager stopped");
        });

        Ok(())
    }

    /// Stop the resource manager.
    pub async fn stop(&self) -> CoreResult<()> {
        info!("Stopping resource manager");
        *self.running.write() = false;
        Ok(())
    }

    /// Register a subsystem for resource allocation.
    pub fn register_subsystem(&self, subsystem: String, budget: ResourceBudget, priority: i32) {
        let allocation = ResourceAllocation {
            subsystem,
            budget,
            current_usage: ResourceUsage::default(),
            priority,
        };
        self.allocations.write().push(allocation);
    }

    /// Unregister a subsystem.
    pub fn unregister_subsystem(&self, subsystem: &str) {
        self.allocations.write().retain(|a| a.subsystem != subsystem);
    }

    /// Get current performance metrics.
    pub fn get_metrics(&self) -> PerformanceMetrics {
        self.current_metrics.read().clone()
    }

    /// Get current resource pressure level.
    pub fn get_pressure_level(&self) -> ResourcePressure {
        *self.pressure_level.read()
    }

    /// Subscribe to metrics updates.
    pub fn subscribe_metrics(&self) -> broadcast::Receiver<PerformanceMetrics> {
        self.metrics_tx.subscribe()
    }

    /// Subscribe to pressure level changes.
    pub fn subscribe_pressure(&self) -> broadcast::Receiver<ResourcePressure> {
        self.pressure_tx.subscribe()
    }

    /// Get recommended quality settings based on current pressure.
    pub fn get_quality_recommendation(&self) -> QualityRecommendation {
        let pressure = self.get_pressure_level();
        let metrics = self.get_metrics();

        match pressure {
            ResourcePressure::Low => QualityRecommendation {
                upscaling_quality: crate::QualityLevel::Quality,
                sharpening_intensity: 0.5,
                frame_generation_enabled: true,
                target_fps: 144,
            },
            ResourcePressure::Medium => QualityRecommendation {
                upscaling_quality: crate::QualityLevel::Balanced,
                sharpening_intensity: 0.4,
                frame_generation_enabled: metrics.gpu_usage_percent < 70.0,
                target_fps: 120,
            },
            ResourcePressure::High => QualityRecommendation {
                upscaling_quality: crate::QualityLevel::Performance,
                sharpening_intensity: 0.3,
                frame_generation_enabled: false,
                target_fps: 60,
            },
            ResourcePressure::Critical => QualityRecommendation {
                upscaling_quality: crate::QualityLevel::UltraPerformance,
                sharpening_intensity: 0.0,
                frame_generation_enabled: false,
                target_fps: 30,
            },
        }
    }

    /// Check if a new workload can be admitted.
    pub fn can_admit_workload(&self, cpu_percent: f32, memory_mb: u64, gpu_percent: f32) -> bool {
        let pressure = self.get_pressure_level();
        let metrics = self.get_metrics();

        match pressure {
            ResourcePressure::Low => true,
            ResourcePressure::Medium => {
                metrics.cpu_usage_percent + cpu_percent < 80.0 &&
                metrics.memory_usage_mb + memory_mb < self.hardware_info.memory.total_physical_mb * 85 / 100 &&
                metrics.gpu_usage_percent + gpu_percent < 80.0
            }
            ResourcePressure::High => {
                metrics.cpu_usage_percent + cpu_percent < 70.0 &&
                metrics.memory_usage_mb + memory_mb < self.hardware_info.memory.total_physical_mb * 75 / 100 &&
                metrics.gpu_usage_percent + gpu_percent < 70.0
            }
            ResourcePressure::Critical => false,
        }
    }
}

/// Quality levels for adaptive scaling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}

/// Quality recommendation based on resource pressure.
#[derive(Debug, Clone)]
pub struct QualityRecommendation {
    pub upscaling_quality: QualityLevel,
    pub sharpening_intensity: f32,
    pub frame_generation_enabled: bool,
    pub target_fps: u32,
}

/// Update resource metrics and pressure level.
async fn update_resources(
    config: &ResourceManagerConfig,
    system: &Arc<RwLock<System>>,
    allocations: &Arc<RwLock<Vec<ResourceAllocation>>>,
    current_metrics: &Arc<RwLock<PerformanceMetrics>>,
    pressure_level: &Arc<RwLock<ResourcePressure>>,
    metrics_tx: &broadcast::Sender<PerformanceMetrics>,
    pressure_tx: &broadcast::Sender<ResourcePressure>,
    hardware_info: &HardwareInfo,
) -> CoreResult<()> {
    // Refresh system info
    {
        let mut sys = system.write();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    }

    let sys = system.read();

    // Calculate CPU usage
    let cpu_usage = sys.global_cpu_info().cpu_usage() as f32;

    // Calculate memory usage
    let total_mem = sys.total_memory();
    let used_mem = total_mem - sys.available_memory();
    let memory_usage_mb = used_mem / 1024 / 1024;
    let memory_usage_percent = (used_mem as f32 / total_mem as f32) * 100.0;

    // Calculate GPU usage (simplified - would use DXGI/Win32 APIs in practice)
    let gpu_usage = estimate_gpu_usage(&sys, hardware_info).await;

    // Update allocations with current usage
    let mut allocs = allocations.write();
    for alloc in allocs.iter_mut() {
        // Find process by name and get its resource usage
        if let Some(process) = sys.processes_by_name(&alloc.subsystem).next() {
            alloc.current_usage.cpu_percent = process.cpu_usage() as f32;
            alloc.current_usage.memory_mb = process.memory() / 1024 / 1024;
        }
    }

    // Determine pressure level
    let new_pressure = if cpu_usage > config.pressure_critical_threshold
        || memory_usage_percent > config.pressure_critical_threshold
        || gpu_usage > config.pressure_critical_threshold
    {
        ResourcePressure::Critical
    } else if cpu_usage > config.pressure_high_threshold
        || memory_usage_percent > config.pressure_high_threshold
        || gpu_usage > config.pressure_high_threshold
    {
        ResourcePressure::High
    } else if cpu_usage > config.idle_cpu_threshold
        || memory_usage_mb > config.idle_memory_threshold_mb
        || gpu_usage > config.idle_gpu_threshold
    {
        ResourcePressure::Medium
    } else {
        ResourcePressure::Low
    };

    let old_pressure = *pressure_level.read();
    if new_pressure != old_pressure {
        *pressure_level.write() = new_pressure;
        let _ = pressure_tx.send(new_pressure);
        debug!("Resource pressure changed: {:?} -> {:?}", old_pressure, new_pressure);
    }

    // Update metrics
    let metrics = PerformanceMetrics {
        cpu_usage_percent: cpu_usage,
        memory_usage_mb,
        gpu_usage_percent: gpu_usage,
        gpu_memory_usage_mb: 0, // Would need GPU-specific query
        ..current_metrics.read().clone()
    };

    *current_metrics.write() = metrics.clone();
    let _ = metrics_tx.send(metrics);

    Ok(())
}

/// Estimate GPU usage (placeholder - would use actual GPU monitoring).
async fn estimate_gpu_usage(sys: &System, hardware_info: &HardwareInfo) -> f32 {
    // In a real implementation, this would use:
    // - DXGI QueryVideoMemoryInfo
    // - NVAPI for NVIDIA
    // - ADL for AMD
    // - Intel GPU Performance API
    // For now, return a low estimate based on process GPU usage if available

    // Check if any known GPU-intensive processes are running
    let gpu_processes = ["dwm.exe", "explorer.exe"]; // Simplified
    let mut total_gpu = 0.0f32;

    for name in gpu_processes {
        for process in sys.processes_by_name(name) {
            total_gpu += process.cpu_usage() as f32 * 0.1; // Rough estimate
        }
    }

    total_gpu.min(100.0)
}

/// Global resource manager instance.
static GLOBAL_MANAGER: once_cell::sync::Lazy<tokio::sync::RwLock<Option<ResourceManager>>> =
    once_cell::sync::Lazy::new(|| tokio::sync::RwLock::new(None));

/// Initialize the global resource manager.
pub async fn init_resource_manager(config: ResourceManagerConfig) -> CoreResult<()> {
    let manager = ResourceManager::new(config).await?;
    manager.start().await?;
    *GLOBAL_MANAGER.write().await = Some(manager);
    Ok(())
}

/// Get the global resource manager.
pub async fn get_resource_manager() -> Option<ResourceManager> {
    GLOBAL_MANAGER.read().await.clone()
}

/// Shutdown the global resource manager.
pub async fn shutdown_resource_manager() -> CoreResult<()> {
    if let Some(manager) = GLOBAL_MANAGER.write().await.take() {
        manager.stop().await?;
    }
    Ok(())
}