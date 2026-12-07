//! Agent lifecycle management.

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{AppConfig, AgentConfig, SubsystemStatus}};
use gaming_performance_logging::events;
use gaming_performance_ipc::IpcClient;
use gaming_performance_game_detection::GameDetector;
use gaming_performance_graphics::GraphicsEngine;
use gaming_performance_audio::AudioEngine;
use gaming_performance_network::NetworkEngine;
use gaming_performance_system_optimizer::SystemOptimizer;
use gaming_performance_hardware_detection::HardwareDetector;
use gaming_performance_resource_manager::ResourceManager;
use crate::AgentState;

/// Manages the agent lifecycle.
pub struct AgentLifecycle {
    state: Arc<RwLock<AgentState>>,
    config: AppConfig,
}

impl AgentLifecycle {
    /// Create a new lifecycle manager.
    pub fn new(state: Arc<RwLock<AgentState>>, config: AppConfig) -> Self {
        Self { state, config }
    }

    /// Initialize the agent.
    pub async fn initialize(&self) -> CoreResult<()> {
        info!("Initializing agent lifecycle");

        let mut state = self.state.write().await;

        // Initialize IPC connection
        self.initialize_ipc(&mut state).await?;

        // Initialize hardware detector
        state.hardware_detector = HardwareDetector::new();

        // Initialize resource manager
        let resource_manager = ResourceManager::new(gaming_performance_resource_manager::ResourceManagerConfig::default()).await?;
        resource_manager.start().await?;
        state.set_resource_manager(resource_manager);

        // Initialize subsystems
        self.initialize_subsystems(&mut state).await?;

        info!("Agent lifecycle initialized");
        Ok(())
    }

    /// Initialize IPC connection.
    async fn initialize_ipc(&self, state: &mut AgentState) -> CoreResult<()> {
        info!("Connecting to service via IPC");
        let mut client = gaming_performance_ipc::build_client(None);
        client.connect().await?;
        state.set_ipc_client(client);
        Ok(())
    }

    /// Initialize all subsystems.
    async fn initialize_subsystems(&self, state: &mut AgentState) -> CoreResult<()> {
        // Game detector
        state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Initializing);
        let mut detector = GameDetector::new().await?;
        detector.initialize().await?;
        *state.game_detector() = detector;
        state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Running);

        // Graphics engine
        if self.config.graphics.capture.target_fps > 0 {
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Initializing);
            let mut graphics = GraphicsEngine::new(&self.config.graphics).await?;
            graphics.initialize(state.hardware_detector()).await?;
            *state.graphics_engine() = Some(graphics);
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Running);
        }

        // Audio engine
        if self.config.audio.enabled {
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Initializing);
            let mut audio = AudioEngine::new(&self.config.audio).await?;
            audio.initialize().await?;
            *state.audio_engine() = Some(audio);
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Running);
        }

        // Network engine
        if self.config.network.enabled {
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Initializing);
            let mut network = NetworkEngine::new(&self.config.network).await?;
            network.initialize().await?;
            *state.network_engine() = Some(network);
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Running);
        }

        // System optimizer
        if self.config.system_optimizer.enabled {
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Initializing);
            let mut optimizer = SystemOptimizer::new(&self.config.system_optimizer).await?;
            optimizer.initialize().await?;
            *state.system_optimizer() = Some(optimizer);
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Running);
        }
    }

    /// Run the agent main loop.
    pub async fn run(&self) -> CoreResult<()> {
        info!("Starting agent main loop");

        let mut detection_interval = tokio::time::interval(
            std::time::Duration::from_millis(self.config.agent.detection_interval_ms)
        );
        let mut metrics_interval = tokio::time::interval(
            std::time::Duration::from_millis(self.config.agent.metrics_interval_ms)
        );
        let mut health_check_interval = tokio::time::interval(std::time::Duration::from_secs(30));

        loop {
            tokio::select! {
                _ = detection_interval.tick() => {
                    if let Err(e) = self.run_detection_cycle().await {
                        error!("Detection cycle failed: {}", e);
                        self.handle_detection_failure().await?;
                    }
                }
                _ = metrics_interval.tick() => {
                    if let Err(e) = self.collect_and_send_metrics().await {
                        error!("Failed to send metrics: {}", e);
                    }
                }
                _ = health_check_interval.tick() => {
                    if let Err(e) = self.run_health_check().await {
                        error!("Health check failed: {}", e);
                    }
                }
                _ = tokio::signal::ctrl_c() => {
                    info!("Shutdown signal received");
                    break;
                }
            }

            if self.state.read().await.is_shutdown_requested() {
                break;
            }
        }

        Ok(())
    }

    /// Run a single detection cycle.
    async fn run_detection_cycle(&self) -> CoreResult<()> {
        let mut state = self.state.write().await;
        let detector = state.game_detector();
        let game_info = detector.detect().await?;

        use gaming_performance_core::types::GameState;

        match (state.game_state(), game_info) {
            (GameState::Idle, Some(info)) => {
                // Game detected
                events::game_detected(&info.process_name, info.process_id.0);
                state.set_game_state(GameState::Detected);
                state.set_game_info(Some(info.clone()));

                // Notify service
                if let Some(client) = &state.ipc_client {
                    client.send(gaming_performance_core::types::IpcMessage::GameDetected(info.clone())).await?;
                }

                // Initialize game-specific optimizations
                self.initialize_game_optimizations(&mut state, &info).await?;

                state.set_game_state(GameState::Active);
            }
            (GameState::Active | GameState::Detected, Some(info)) => {
                // Game still running, update info
                state.set_game_info(Some(info));
            }
            (GameState::Active | GameState::Detected, None) => {
                // Game stopped
                if let Some(old_info) = state.current_game_info.take() {
                    events::game_stopped(&old_info.process_name, old_info.process_id.0);

                    // Notify service
                    if let Some(client) = &state.ipc_client {
                        client.send(gaming_performance_core::types::IpcMessage::GameStopped(old_info.process_id)).await?;
                    }

                    // Cleanup game-specific optimizations
                    self.cleanup_game_optimizations(&mut state).await?;
                }
                state.set_game_state(GameState::Idle);
            }
            _ => {}
        }

        Ok(())
    }

    /// Initialize optimizations for a specific game.
    async fn initialize_game_optimizations(&self, state: &mut AgentState, game_info: &gaming_performance_core::types::GameInfo) -> CoreResult<()> {
        info!("Initializing optimizations for {}", game_info.process_name);

        if let Some(graphics) = state.graphics_engine() {
            graphics.start_capture(game_info).await?;
        }

        if let Some(audio) = state.audio_engine() {
            audio.start_processing(game_info).await?;
        }

        if let Some(network) = state.network_engine() {
            network.start_monitoring(game_info).await?;
        }

        if let Some(optimizer) = state.system_optimizer() {
            optimizer.on_game_start(game_info).await?;
        }

        Ok(())
    }

    /// Cleanup optimizations when game stops.
    async fn cleanup_game_optimizations(&self, state: &mut AgentState) -> CoreResult<()> {
        info!("Cleaning up game optimizations");

        if let Some(graphics) = state.graphics_engine() {
            graphics.stop_capture().await?;
        }

        if let Some(audio) = state.audio_engine() {
            audio.stop_processing().await?;
        }

        if let Some(network) = state.network_engine() {
            network.stop_monitoring().await?;
        }

        if let Some(optimizer) = state.system_optimizer() {
            optimizer.on_game_stop().await?;
        }

        Ok(())
    }

    /// Collect and send metrics.
    async fn collect_and_send_metrics(&self) -> CoreResult<()> {
        let state = self.state.read().await;
        let mut metrics = gaming_performance_core::types::PerformanceMetrics::default();

        if let Some(graphics) = state.graphics_engine() {
            let gfx = graphics.get_metrics().await;
            metrics.cpu_usage_percent += gfx.cpu_usage_percent;
            metrics.memory_usage_mb += gfx.memory_usage_mb;
            metrics.gpu_usage_percent += gfx.gpu_usage_percent;
            metrics.average_frame_time_ms = gfx.average_frame_time_ms;
            metrics.frame_time_variance_ms = gfx.frame_time_variance_ms;
        }

        if let Some(audio) = state.audio_engine() {
            let aud = audio.get_metrics().await;
            metrics.cpu_usage_percent += aud.cpu_usage_percent;
            metrics.memory_usage_mb += aud.memory_usage_mb;
        }

        if let Some(network) = state.network_engine() {
            let net = network.get_metrics().await;
            metrics.cpu_usage_percent += net.cpu_usage_percent;
            metrics.memory_usage_mb += net.memory_usage_mb;
        }

        if let Some(optimizer) = state.system_optimizer() {
            let sys = optimizer.get_metrics().await;
            metrics.cpu_usage_percent += sys.cpu_usage_percent;
            metrics.memory_usage_mb += sys.memory_usage_mb;
            metrics.gpu_usage_percent += sys.gpu_usage_percent;
        }

        if let Some(client) = &state.ipc_client {
            client.send(gaming_performance_core::types::IpcMessage::MetricsUpdate(metrics)).await?;
        }

        Ok(())
    }

    /// Run health check on all subsystems.
    async fn run_health_check(&self) -> CoreResult<()> {
        let mut state = self.state.write().await;

        let subsystems = ["game_detection", "graphics", "audio", "network", "system_optimizer"];

        for subsystem in subsystems {
            let status = state.get_subsystem_status(subsystem);
            if matches!(status, Some(SubsystemStatus::Error) | Some(SubsystemStatus::Stopped)) {
                warn!("Subsystem {} is unhealthy: {:?}, attempting restart", subsystem, status);
                self.restart_subsystem(&mut state, subsystem).await?;
            }
        }

        Ok(())
    }

    /// Restart a specific subsystem.
    async fn restart_subsystem(&self, state: &mut AgentState, subsystem: &str) -> CoreResult<()> {
        state.set_subsystem_status(subsystem.to_string(), SubsystemStatus::Stopping);

        match subsystem {
            "game_detection" => {
                let mut detector = GameDetector::new().await?;
                detector.initialize().await?;
                *state.game_detector() = detector;
            }
            "graphics" => {
                if let Some(graphics) = state.graphics_engine() {
                    graphics.shutdown().await?;
                }
                let mut graphics = GraphicsEngine::new(&self.config.graphics).await?;
                graphics.initialize(state.hardware_detector()).await?;
                *state.graphics_engine() = Some(graphics);
            }
            "audio" => {
                if let Some(audio) = state.audio_engine() {
                    audio.shutdown().await?;
                }
                let mut audio = AudioEngine::new(&self.config.audio).await?;
                audio.initialize().await?;
                *state.audio_engine() = Some(audio);
            }
            "network" => {
                if let Some(network) = state.network_engine() {
                    network.shutdown().await?;
                }
                let mut network = NetworkEngine::new(&self.config.network).await?;
                network.initialize().await?;
                *state.network_engine() = Some(network);
            }
            "system_optimizer" => {
                if let Some(optimizer) = state.system_optimizer() {
                    optimizer.shutdown().await?;
                }
                let mut optimizer = SystemOptimizer::new(&self.config.system_optimizer).await?;
                optimizer.initialize().await?;
                *state.system_optimizer() = Some(optimizer);
            }
            _ => {}
        }

        state.set_subsystem_status(subsystem.to_string(), SubsystemStatus::Running);
        Ok(())
    }

    /// Handle detection failure.
    async fn handle_detection_failure(&self) -> CoreResult<()> {
        let mut state = self.state.write().await;
        state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Error);

        // Try to restart detector
        let mut detector = GameDetector::new().await?;
        detector.initialize().await?;
        *state.game_detector() = detector;
        state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Running);

        Ok(())
    }

    /// Shutdown the agent.
    pub async fn shutdown(&self) -> CoreResult<()> {
        info!("Shutting down agent");

        let mut state = self.state.write().await;
        state.request_shutdown();

        // Cleanup subsystems
        if let Some(mut graphics) = state.graphics_engine().take() {
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopping);
            graphics.shutdown().await?;
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopped);
        }

        if let Some(mut audio) = state.audio_engine().take() {
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopping);
            audio.shutdown().await?;
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopped);
        }

        if let Some(mut network) = state.network_engine().take() {
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopping);
            network.shutdown().await?;
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopped);
        }

        if let Some(mut optimizer) = state.system_optimizer().take() {
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopping);
            optimizer.shutdown().await?;
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopped);
        }

        if let Some(client) = state.ipc_client.take() {
            client.disconnect().await?;
        }

        if let Some(rm) = state.resource_manager.take() {
            rm.stop().await?;
        }

        info!("Agent shutdown complete");
        Ok(())
    }
}