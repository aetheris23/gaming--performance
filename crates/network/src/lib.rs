//! Network optimization engine.

mod engine;
mod ping;
mod packet_loss;
mod jitter;
mod qos;

pub use engine::NetworkEngine;
pub use ping::PingMonitor;
pub use packet_loss::PacketLossMonitor;
pub use jitter::JitterMonitor;
pub use qos::QosManager;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{NetworkConfig, GameInfo, PerformanceMetrics}};
use gaming_performance_hardware_detection::HardwareDetector;

/// Network engine for monitoring and optimization.
pub struct NetworkEngine {
    config: NetworkConfig,
    hardware_detector: Arc<HardwareDetector>,
    ping_monitor: Option<PingMonitor>,
    packet_loss_monitor: Option<PacketLossMonitor>,
    jitter_monitor: Option<JitterMonitor>,
    qos_manager: Option<QosManager>,
    metrics: Arc<RwLock<PerformanceMetrics>>,
    running: bool,
    active_game: Option<GameInfo>,
    target_endpoints: Vec<String>,
}

impl NetworkEngine {
    /// Create a new network engine.
    pub async fn new(config: &NetworkConfig) -> CoreResult<Self> {
        info!("Creating network engine");

        let mut ping_monitor = None;
        let mut packet_loss_monitor = None;
        let mut jitter_monitor = None;
        let mut qos_manager = None;

        if config.enabled {
            ping_monitor = Some(PingMonitor::new(config.ping_interval_ms).await?);
            packet_loss_monitor = Some(PacketLossMonitor::new().await?);
            jitter_monitor = Some(JitterMonitor::new().await?);

            if config.enable_qos {
                qos_manager = Some(QosManager::new().await?);
            }
        }

        Ok(Self {
            config: config.clone(),
            hardware_detector: Arc::new(HardwareDetector::new()),
            ping_monitor,
            packet_loss_monitor,
            jitter_monitor,
            qos_manager,
            metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            running: false,
            active_game: None,
            target_endpoints: Vec::new(),
        })
    }

    /// Initialize the network engine.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing network engine");

        if let Some(pm) = &mut self.ping_monitor {
            pm.initialize().await?;
        }

        if let Some(plm) = &mut self.packet_loss_monitor {
            plm.initialize().await?;
        }

        if let Some(jm) = &mut self.jitter_monitor {
            jm.initialize().await?;
        }

        if let Some(qos) = &mut self.qos_manager {
            qos.initialize().await?;
        }

        info!("Network engine initialized");
        Ok(())
    }

    /// Start monitoring for a game.
    pub async fn start_monitoring(&mut self, game_info: &GameInfo) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting network monitoring for: {}", game_info.process_name);

        self.active_game = Some(game_info.clone());

        // Add game-specific endpoints
        self.target_endpoints = Self::get_game_endpoints(&game_info.process_name);

        if let Some(pm) = &mut self.ping_monitor {
            pm.add_endpoints(self.target_endpoints.clone()).await?;
            pm.start().await?;
        }

        if let Some(plm) = &mut self.packet_loss_monitor {
            plm.start().await?;
        }

        if let Some(jm) = &mut self.jitter_monitor {
            jm.start().await?;
        }

        self.running = true;
        Ok(())
    }

    /// Stop monitoring.
    pub async fn stop_monitoring(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping network monitoring");

        if let Some(pm) = &mut self.ping_monitor {
            pm.stop().await?;
        }

        if let Some(plm) = &mut self.packet_loss_monitor {
            plm.stop().await?;
        }

        if let Some(jm) = &mut self.jitter_monitor {
            jm.stop().await?;
        }

        self.active_game = None;
        self.target_endpoints.clear();
        self.running = false;
        Ok(())
    }

    /// Shutdown the network engine.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down network engine");
        self.stop_monitoring().await?;

        if let Some(pm) = &mut self.ping_monitor {
            pm.shutdown().await?;
        }
        if let Some(plm) = &mut self.packet_loss_monitor {
            plm.shutdown().await?;
        }
        if let Some(jm) = &mut self.jitter_monitor {
            jm.shutdown().await?;
        }
        if let Some(qos) = &mut self.qos_manager {
            qos.shutdown().await?;
        }

        Ok(())
    }

    /// Get current metrics.
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Get game-specific endpoints.
    fn get_game_endpoints(process_name: &str) -> Vec<String> {
        match process_name.to_lowercase().as_str() {
            "valorant.exe" => vec!["val.riotgames.com".to_string(), "162.249.73.1".to_string()],
            "league of legends.exe" => vec!["lol.riotgames.com".to_string(), "162.249.73.1".to_string()],
            "cs2.exe" | "csgo.exe" => vec!["steamcommunity.com".to_string(), "api.steampowered.com".to_string()],
            "dota2.exe" => vec!["dota2.gamecoordinator.com".to_string()],
            _ => vec!["8.8.8.8".to_string(), "1.1.1.1".to_string()], // Default to Google/Cloudflare DNS
        }
    }
}