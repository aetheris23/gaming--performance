//! Windows Service for Gaming Performance.
//!
//! This crate implements the Windows Service that runs in Session 0
//! and manages the overall lifecycle of the Gaming Performance system.

mod service;
mod manager;

pub use service::GamingPerformanceService;
pub use manager::ServiceManager;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{AppConfig, ServiceConfig, SubsystemStatus}};
use gaming_performance_logging::events;
use gaming_performance_ipc::IpcServer;
use gaming_performance_config::load_config;
use gaming_performance_hardware_detection::HardwareDetector;
use gaming_performance_resource_manager::{ResourceManager, ResourceManagerConfig};

/// Main service state.
pub struct ServiceState {
    config: AppConfig,
    ipc_server: Option<IpcServer>,
    hardware_detector: HardwareDetector,
    resource_manager: Option<ResourceManager>,
    subsystem_status: std::collections::HashMap<String, SubsystemStatus>,
    shutdown_requested: bool,
}

impl ServiceState {
    /// Create a new service state.
    pub async fn new() -> CoreResult<Self> {
        let config = load_config()?;
        let hardware_detector = HardwareDetector::new();

        // Initialize resource manager
        let resource_manager = ResourceManager::new(ResourceManagerConfig::default()).await?;
        resource_manager.start().await?;

        Ok(Self {
            config,
            ipc_server: None,
            hardware_detector,
            resource_manager: Some(resource_manager),
            subsystem_status: std::collections::HashMap::new(),
            shutdown_requested: false,
        })
    }

    /// Get the configuration.
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Get mutable configuration.
    pub fn config_mut(&mut self) -> &mut AppConfig {
        &mut self.config
    }

    /// Get the IPC server.
    pub fn ipc_server(&self) -> Option<&IpcServer> {
        self.ipc_server.as_ref()
    }

    /// Set the IPC server.
    pub fn set_ipc_server(&mut self, server: IpcServer) {
        self.ipc_server = Some(server);
    }

    /// Get the hardware detector.
    pub fn hardware_detector(&self) -> &HardwareDetector {
        &self.hardware_detector
    }

    /// Get the resource manager.
    pub fn resource_manager(&self) -> Option<&ResourceManager> {
        self.resource_manager.as_ref()
    }

    /// Update subsystem status.
    pub fn set_subsystem_status(&mut self, subsystem: String, status: SubsystemStatus) {
        self.subsystem_status.insert(subsystem.clone(), status);
        events::subsystem_status_change(&subsystem, status);
    }

    /// Get subsystem status.
    pub fn get_subsystem_status(&self, subsystem: &str) -> Option<SubsystemStatus> {
        self.subsystem_status.get(subsystem).copied()
    }

    /// Check if shutdown was requested.
    pub fn is_shutdown_requested(&self) -> bool {
        self.shutdown_requested
    }

    /// Request shutdown.
    pub fn request_shutdown(&mut self) {
        self.shutdown_requested = true;
    }
}

/// Service entry point.
pub async fn run_service() -> CoreResult<()> {
    info!("Starting Gaming Performance Service");

    // Initialize logging
    let config = load_config()?;
    let _guard = gaming_performance_logging::init_logging(&config.logging)?;

    // Load hardware info
    let hardware_info = HardwareDetector::new().get_hardware_info().await?;
    info!("Hardware: {} CPUs, {} GPUs, {} MB RAM",
        hardware_info.cpu.logical_processors,
        hardware_info.gpus.len(),
        hardware_info.memory.total_physical_mb);

    // Create service state
    let mut state = ServiceState::new().await?;

    // Start IPC server
    let mut ipc_server = gaming_performance_ipc::build_server(None);
    ipc_server.set_handler(Arc::new(ServiceMessageHandler { state: Arc::new(tokio::sync::RwLock::new(state)) }));
    ipc_server.start().await?;

    info!("Service started successfully");

    // Wait for shutdown signal
    tokio::signal::ctrl_c().await.map_err(|e| CoreError::internal(format!("Failed to wait for shutdown: {e}")))?;

    info!("Shutdown signal received");
    ipc_server.stop().await?;

    // Stop resource manager
    if let Some(rm) = state.resource_manager.take() {
        rm.stop().await?;
    }

    info!("Service stopped");
    Ok(())
}

/// Message handler for the service.
struct ServiceMessageHandler {
    state: Arc<tokio::sync::RwLock<ServiceState>>,
}

#[async_trait::async_trait]
impl gaming_performance_ipc::MessageHandler for ServiceMessageHandler {
    async fn handle_message(&self, message: gaming_performance_core::types::IpcMessage) -> CoreResult<Option<gaming_performance_core::types::IpcMessage>> {
        let mut state = self.state.write().await;

        match message {
            gaming_performance_core::types::IpcMessage::GameDetected(game_info) => {
                events::game_detected(&game_info.process_name, game_info.process_id.0);
                state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Running);
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::GameStopped(pid) => {
                events::game_stopped("unknown", pid.0);
                state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Running);
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::MetricsUpdate(metrics) => {
                // Forward to resource manager
                if let Some(rm) = state.resource_manager() {
                    // Resource manager updates internally
                }
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::StatusUpdate { subsystem, status } => {
                state.set_subsystem_status(subsystem, status);
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::Error { subsystem, error } => {
                error!(subsystem = %subsystem, error = %error, "Subsystem error reported");
                state.set_subsystem_status(subsystem, SubsystemStatus::Error);
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::Shutdown => {
                info!("Shutdown requested via IPC");
                state.request_shutdown();
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::ReloadConfig => {
                info!("Reloading configuration");
                match load_config() {
                    Ok(new_config) => {
                        *state.config_mut() = new_config;
                        Ok(None)
                    }
                    Err(e) => {
                        error!("Failed to reload config: {}", e);
                        Err(e)
                    }
                }
            }
            gaming_performance_core::types::IpcMessage::SetSubsystemEnabled { subsystem, enabled } => {
                info!("Setting subsystem {} enabled={}", subsystem, enabled);
                if let Some(cfg) = state.config_mut().graphics.capture.fallback_backends.iter_mut().find(|_| false) {
                    // Placeholder for actual subsystem enabling
                }
                Ok(None)
            }
            gaming_performance_core::types::IpcMessage::Heartbeat => {
                Ok(Some(gaming_performance_core::types::IpcMessage::Heartbeat))
            }
            gaming_performance_core::types::IpcMessage::Ping(timestamp) => {
                Ok(Some(gaming_performance_core::types::IpcMessage::Pong(timestamp)))
            }
            gaming_performance_core::types::IpcMessage::Pong(_) => {
                Ok(None)
            }
        }
    }
}

use async_trait::async_trait;
use gaming_performance_core::types::IpcMessage;