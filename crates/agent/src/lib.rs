//! User-session Agent for Gaming Performance.
//!
//! This crate implements the background agent that runs in the user session,
//! detects games, and coordinates optimization subsystems.

mod coordinator;
mod lifecycle;

pub use coordinator::AgentCoordinator;
pub use lifecycle::AgentLifecycle;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{AppConfig, AgentConfig, GameState, SubsystemStatus}};
use gaming_performance_logging::events;
use gaming_performance_ipc::{IpcClient, IpcEndpoint};
use gaming_performance_config::load_config;
use gaming_performance_game_detection::GameDetector;
use gaming_performance_graphics::GraphicsEngine;
use gaming_performance_audio::AudioEngine;
use gaming_performance_network::NetworkEngine;
use gaming_performance_system_optimizer::SystemOptimizer;
use gaming_performance_hardware_detection::HardwareDetector;
use gaming_performance_resource_manager::ResourceManager;

/// Agent state.
pub struct AgentState {
    config: AppConfig,
    ipc_client: Option<IpcClient>,
    ipc_endpoint: Arc<IpcEndpoint>,
    game_detector: GameDetector,
    graphics_engine: Option<GraphicsEngine>,
    audio_engine: Option<AudioEngine>,
    network_engine: Option<NetworkEngine>,
    system_optimizer: Option<SystemOptimizer>,
    hardware_detector: HardwareDetector,
    resource_manager: Option<ResourceManager>,
    current_game_state: GameState,
    current_game_info: Option<gaming_performance_core::types::GameInfo>,
    subsystem_status: std::collections::HashMap<String, SubsystemStatus>,
    shutdown_requested: bool,
}

impl AgentState {
    /// Create a new agent state.
    pub async fn new() -> CoreResult<Self> {
        let config = load_config()?;
        let ipc_endpoint = Arc::new(IpcEndpoint::new());
        let hardware_detector = HardwareDetector::new();

        Ok(Self {
            config,
            ipc_client: None,
            ipc_endpoint,
            game_detector: GameDetector::new().await?,
            graphics_engine: None,
            audio_engine: None,
            network_engine: None,
            system_optimizer: None,
            hardware_detector,
            resource_manager: None,
            current_game_state: GameState::Idle,
            current_game_info: None,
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

    /// Get the IPC endpoint.
    pub fn ipc_endpoint(&self) -> Arc<IpcEndpoint> {
        self.ipc_endpoint.clone()
    }

    /// Set the IPC client.
    pub fn set_ipc_client(&mut self, client: IpcClient) {
        self.ipc_client = Some(client);
    }

    /// Get the game detector.
    pub fn game_detector(&mut self) -> &mut GameDetector {
        &mut self.game_detector
    }

    /// Get the graphics engine.
    pub fn graphics_engine(&mut self) -> &mut Option<GraphicsEngine> {
        &mut self.graphics_engine
    }

    /// Get the audio engine.
    pub fn audio_engine(&mut self) -> &mut Option<AudioEngine> {
        &mut self.audio_engine
    }

    /// Get the network engine.
    pub fn network_engine(&mut self) -> &mut Option<NetworkEngine> {
        &mut self.network_engine
    }

    /// Get the system optimizer.
    pub fn system_optimizer(&mut self) -> &mut Option<SystemOptimizer> {
        &mut self.system_optimizer
    }

    /// Get the hardware detector.
    pub fn hardware_detector(&self) -> &HardwareDetector {
        &self.hardware_detector
    }

    /// Get the resource manager.
    pub fn resource_manager(&self) -> Option<&ResourceManager> {
        self.resource_manager.as_ref()
    }

    /// Set the resource manager.
    pub fn set_resource_manager(&mut self, manager: ResourceManager) {
        self.resource_manager = Some(manager);
    }

    /// Get current game state.
    pub fn game_state(&self) -> GameState {
        self.current_game_state
    }

    /// Set current game state.
    pub fn set_game_state(&mut self, state: GameState) {
        self.current_game_state = state;
    }

    /// Get current game info.
    pub fn game_info(&self) -> Option<&gaming_performance_core::types::GameInfo> {
        self.current_game_info.as_ref()
    }

    /// Set current game info.
    pub fn set_game_info(&mut self, info: Option<gaming_performance_core::types::GameInfo>) {
        self.current_game_info = info;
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

/// Run the agent.
pub async fn run_agent() -> CoreResult<()> {
    info!("Starting Gaming Performance Agent");

    // Initialize logging
    let config = load_config()?;
    let _guard = gaming_performance_logging::init_logging(&config.logging)?;

    // Load hardware info
    let hardware_info = HardwareDetector::new().get_hardware_info().await?;
    info!("Hardware: {} CPUs, {} GPUs, {} MB RAM",
        hardware_info.cpu.logical_processors,
        hardware_info.gpus.len(),
        hardware_info.memory.total_physical_mb);

    // Create agent state
    let mut state = AgentState::new().await?;

    // Connect to IPC server
    let mut ipc_client = gaming_performance_ipc::build_client(None);
    ipc_client.connect().await?;
    state.set_ipc_client(ipc_client);

    // Initialize subsystems
    initialize_subsystems(&mut state).await?;

    // Start main loop
    run_agent_loop(&mut state).await?;

    // Cleanup
    cleanup_subsystems(&mut state).await?;

    info!("Agent stopped");
    Ok(())
}

/// Initialize all subsystems.
async fn initialize_subsystems(state: &mut AgentState) -> CoreResult<()> {
    info!("Initializing subsystems");

    // Game detector
    state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Initializing);
    state.game_detector().initialize().await?;
    state.set_subsystem_status("game_detection".to_string(), SubsystemStatus::Running);

    // Graphics engine
    if state.config().graphics.capture.target_fps > 0 {
        state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Initializing);
        let mut graphics = GraphicsEngine::new(&state.config().graphics).await?;
        graphics.initialize(state.hardware_detector()).await?;
        *state.graphics_engine() = Some(graphics);
        state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Running);
    }

    // Audio engine
    if state.config().audio.enabled {
        state.set_subsystem_status("audio".to_string(), SubsystemStatus::Initializing);
        let mut audio = AudioEngine::new(&state.config().audio).await?;
        audio.initialize().await?;
        *state.audio_engine() = Some(audio);
        state.set_subsystem_status("audio".to_string(), SubsystemStatus::Running);
    }

    // Network engine
    if state.config().network.enabled {
        state.set_subsystem_status("network".to_string(), SubsystemStatus::Initializing);
        let mut network = NetworkEngine::new(&state.config().network).await?;
        network.initialize().await?;
        *state.network_engine() = Some(network);
        state.set_subsystem_status("network".to_string(), SubsystemStatus::Running);
    }

    // System optimizer
    if state.config().system_optimizer.enabled {
        state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Initializing);
        let mut optimizer = SystemOptimizer::new(&state.config().system_optimizer).await?;
        optimizer.initialize().await?;
        *state.system_optimizer() = Some(optimizer);
        state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Running);
    }

    info!("All subsystems initialized");
    Ok(())
}

/// Cleanup all subsystems.
async fn cleanup_subsystems(state: &mut AgentState) -> CoreResult<()> {
    info!("Cleaning up subsystems");

    // Stop graphics
    if let Some(mut graphics) = state.graphics_engine().take() {
        state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopping);
        graphics.shutdown().await?;
        state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopped);
    }

    // Stop audio
    if let Some(mut audio) = state.audio_engine().take() {
        state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopping);
        audio.shutdown().await?;
        state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopped);
    }

    // Stop network
    if let Some(mut network) = state.network_engine().take() {
        state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopping);
        network.shutdown().await?;
        state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopped);
    }

    // Stop system optimizer
    if let Some(mut optimizer) = state.system_optimizer().take() {
        state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopping);
        optimizer.shutdown().await?;
        state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopped);
    }

    // Disconnect IPC
    if let Some(mut client) = state.ipc_client.take() {
        client.disconnect().await?;
    }

    info!("All subsystems cleaned up");
    Ok(())
}

/// Main agent loop.
async fn run_agent_loop(state: &mut AgentState) -> CoreResult<()> {
    info!("Starting agent main loop");

    let mut detection_interval = tokio::time::interval(
        std::time::Duration::from_millis(state.config().agent.detection_interval_ms)
    );
    let mut metrics_interval = tokio::time::interval(
        std::time::Duration::from_millis(state.config().agent.metrics_interval_ms)
    );

    loop {
        tokio::select! {
            _ = detection_interval.tick() => {
                if let Err(e) = run_detection_cycle(state).await {
                    error!("Detection cycle failed: {}", e);
                }
            }
            _ = metrics_interval.tick() => {
                if let Err(e) = send_metrics(state).await {
                    error!("Failed to send metrics: {}", e);
                }
            }
            _ = tokio::signal::ctrl_c() => {
                info!("Shutdown signal received");
                state.request_shutdown();
            }
        }

        if state.is_shutdown_requested() {
            break;
        }
    }

    Ok(())
}

/// Run a single detection cycle.
async fn run_detection_cycle(state: &mut AgentState) -> CoreResult<()> {
    let detector = state.game_detector();
    let game_info = detector.detect().await?;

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
            initialize_game_optimizations(state, &info).await?;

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
                cleanup_game_optimizations(state).await?;
            }
            state.set_game_state(GameState::Idle);
        }
        _ => {}
    }

    Ok(())
}

/// Initialize optimizations for a specific game.
async fn initialize_game_optimizations(state: &mut AgentState, game_info: &gaming_performance_core::types::GameInfo) -> CoreResult<()> {
    info!("Initializing optimizations for {}", game_info.process_name);

    // Initialize graphics for this game
    if let Some(graphics) = state.graphics_engine() {
        graphics.start_capture(game_info).await?;
    }

    // Initialize audio for this game
    if let Some(audio) = state.audio_engine() {
        audio.start_processing(game_info).await?;
    }

    // Notify system optimizer
    if let Some(optimizer) = state.system_optimizer() {
        optimizer.on_game_start(game_info).await?;
    }

    Ok(())
}

/// Cleanup optimizations when game stops.
async fn cleanup_game_optimizations(state: &mut AgentState) -> CoreResult<()> {
    info!("Cleaning up game optimizations");

    // Stop graphics capture
    if let Some(graphics) = state.graphics_engine() {
        graphics.stop_capture().await?;
    }

    // Stop audio processing
    if let Some(audio) = state.audio_engine() {
        audio.stop_processing().await?;
    }

    // Notify system optimizer
    if let Some(optimizer) = state.system_optimizer() {
        optimizer.on_game_stop().await?;
    }

    Ok(())
}

/// Send metrics to service.
async fn send_metrics(state: &mut AgentState) -> CoreResult<()> {
    let mut metrics = gaming_performance_core::types::PerformanceMetrics::default();

    // Collect metrics from subsystems
    if let Some(graphics) = state.graphics_engine() {
        let gfx_metrics = graphics.get_metrics().await;
        metrics.cpu_usage_percent += gfx_metrics.cpu_usage_percent;
        metrics.memory_usage_mb += gfx_metrics.memory_usage_mb;
        metrics.gpu_usage_percent += gfx_metrics.gpu_usage_percent;
        metrics.average_frame_time_ms = gfx_metrics.average_frame_time_ms;
        metrics.frame_time_variance_ms = gfx_metrics.frame_time_variance_ms;
    }

    if let Some(audio) = state.audio_engine() {
        let aud_metrics = audio.get_metrics().await;
        metrics.cpu_usage_percent += aud_metrics.cpu_usage_percent;
        metrics.memory_usage_mb += aud_metrics.memory_usage_mb;
    }

    if let Some(network) = state.network_engine() {
        let net_metrics = network.get_metrics().await;
        metrics.cpu_usage_percent += net_metrics.cpu_usage_percent;
        metrics.memory_usage_mb += net_metrics.memory_usage_mb;
    }

    if let Some(optimizer) = state.system_optimizer() {
        let sys_metrics = optimizer.get_metrics().await;
        metrics.cpu_usage_percent += sys_metrics.cpu_usage_percent;
        metrics.memory_usage_mb += sys_metrics.memory_usage_mb;
        metrics.gpu_usage_percent += sys_metrics.gpu_usage_percent;
    }

    // Send to service
    if let Some(client) = &state.ipc_client {
        client.send(gaming_performance_core::types::IpcMessage::MetricsUpdate(metrics)).await?;
    }

    Ok(())
}