//! System optimization engine.

mod cpu;
mod memory;
mod gpu;
mod thermal;

pub use cpu::CpuOptimizer;
pub use memory::MemoryOptimizer;
pub use gpu::GpuOptimizer;
pub use thermal::ThermalMonitor;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{SystemOptimizerConfig, GameInfo, PerformanceMetrics}};
use gaming_performance_hardware_detection::HardwareDetector;
use gaming_performance_resource_manager::ResourceManager;

/// System optimizer for CPU, memory, GPU, and thermal management.
pub struct SystemOptimizer {
    config: SystemOptimizerConfig,
    hardware_detector: Arc<HardwareDetector>,
    cpu_optimizer: Option<CpuOptimizer>,
    memory_optimizer: Option<MemoryOptimizer>,
    gpu_optimizer: Option<GpuOptimizer>,
    thermal_monitor: Option<ThermalMonitor>,
    resource_manager: Option<ResourceManager>,
    metrics: Arc<RwLock<PerformanceMetrics>>,
    running: bool,
    active_game: Option<GameInfo>,
}

impl SystemOptimizer {
    /// Create a new system optimizer.
    pub async fn new(config: &SystemOptimizerConfig) -> CoreResult<Self> {
        info!("Creating system optimizer");

        let mut cpu_optimizer = None;
        let mut memory_optimizer = None;
        let mut gpu_optimizer = None;
        let mut thermal_monitor = None;

        if config.cpu_monitoring {
            cpu_optimizer = Some(CpuOptimizer::new().await?);
        }

        if config.memory_management {
            memory_optimizer = Some(MemoryOptimizer::new().await?);
        }

        if config.gpu_monitoring {
            gpu_optimizer = Some(GpuOptimizer::new().await?);
        }

        if config.thermal_awareness {
            thermal_monitor = Some(ThermalMonitor::new().await?);
        }

        Ok(Self {
            config: config.clone(),
            hardware_detector: Arc::new(HardwareDetector::new()),
            cpu_optimizer,
            memory_optimizer,
            gpu_optimizer,
            thermal_monitor,
            resource_manager: None,
            metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            running: false,
            active_game: None,
        })
    }

    /// Initialize the system optimizer.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing system optimizer");

        if let Some(cpu) = &mut self.cpu_optimizer {
            cpu.initialize().await?;
        }

        if let Some(mem) = &mut self.memory_optimizer {
            mem.initialize().await?;
        }

        if let Some(gpu) = &mut self.gpu_optimizer {
            gpu.initialize().await?;
        }

        if let Some(thermal) = &mut self.thermal_monitor {
            thermal.initialize().await?;
        }

        info!("System optimizer initialized");
        Ok(())
    }

    /// Set resource manager reference.
    pub fn set_resource_manager(&mut self, manager: ResourceManager) {
        self.resource_manager = Some(manager);
    }

    /// Called when a game starts.
    pub async fn on_game_start(&mut self, game_info: &GameInfo) -> CoreResult<()> {
        info!("System optimizer: Game started - {}", game_info.process_name);

        self.active_game = Some(game_info.clone());

        // Apply game-specific optimizations
        if let Some(cpu) = &mut self.cpu_optimizer {
            cpu.on_game_start(game_info).await?;
        }

        if let Some(mem) = &mut self.memory_optimizer {
            mem.on_game_start(game_info).await?;
        }

        if let Some(gpu) = &mut self.gpu_optimizer {
            gpu.on_game_start(game_info).await?;
        }

        Ok(())
    }

    /// Called when a game stops.
    pub async fn on_game_stop(&mut self) -> CoreResult<()> {
        info!("System optimizer: Game stopped");

        if let Some(cpu) = &mut self.cpu_optimizer {
            cpu.on_game_stop().await?;
        }

        if let Some(mem) = &mut self.memory_optimizer {
            mem.on_game_stop().await?;
        }

        if let Some(gpu) = &mut self.gpu_optimizer {
            gpu.on_game_stop().await?;
        }

        self.active_game = None;
        Ok(())
    }

    /// Shutdown the system optimizer.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down system optimizer");
        self.on_game_stop().await?;

        if let Some(cpu) = &mut self.cpu_optimizer {
            cpu.shutdown().await?;
        }
        if let Some(mem) = &mut self.memory_optimizer {
            mem.shutdown().await?;
        }
        if let Some(gpu) = &mut self.gpu_optimizer {
            gpu.shutdown().await?;
        }
        if let Some(thermal) = &mut self.thermal_monitor {
            thermal.shutdown().await?;
        }

        Ok(())
    }

    /// Get current metrics.
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Check if running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}