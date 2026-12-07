//! Agent coordinator for managing subsystem interactions.

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{GameInfo, SubsystemStatus, PerformanceMetrics}};
use crate::AgentState;

/// Coordinates the agent subsystems.
pub struct AgentCoordinator {
    state: Arc<RwLock<AgentState>>,
}

impl AgentCoordinator {
    /// Create a new coordinator.
    pub fn new(state: Arc<RwLock<AgentState>>) -> Self {
        Self { state }
    }

    /// Handle game detection event.
    pub async fn on_game_detected(&self, game_info: GameInfo) -> CoreResult<()> {
        info!("Coordinator: Game detected - {}", game_info.process_name);

        let mut state = self.state.write().await;
        state.set_game_state(gaming_performance_core::types::GameState::Detected);
        state.set_game_info(Some(game_info.clone()));

        // Initialize subsystems for this game
        self.initialize_subsystems_for_game(&mut state, &game_info).await?;

        state.set_game_state(gaming_performance_core::types::GameState::Active);
        Ok(())
    }

    /// Handle game stopped event.
    pub async fn on_game_stopped(&self, process_id: u32) -> CoreResult<()> {
        info!("Coordinator: Game stopped - PID {}", process_id);

        let mut state = self.state.write().await;
        if let Some(old_info) = state.current_game_info.take() {
            if old_info.process_id.0 == process_id {
                self.cleanup_subsystems_for_game(&mut state).await?;
            }
        }
        state.set_game_state(gaming_performance_core::types::GameState::Idle);
        Ok(())
    }

    /// Initialize subsystems for a specific game.
    async fn initialize_subsystems_for_game(
        &self,
        state: &mut AgentState,
        game_info: &GameInfo,
    ) -> CoreResult<()> {
        // Graphics
        if let Some(graphics) = state.graphics_engine() {
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Initializing);
            graphics.start_capture(game_info).await?;
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Running);
        }

        // Audio
        if let Some(audio) = state.audio_engine() {
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Initializing);
            audio.start_processing(game_info).await?;
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Running);
        }

        // Network
        if let Some(network) = state.network_engine() {
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Initializing);
            network.start_monitoring(game_info).await?;
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Running);
        }

        // System optimizer
        if let Some(optimizer) = state.system_optimizer() {
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Initializing);
            optimizer.on_game_start(game_info).await?;
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Running);
        }

        Ok(())
    }

    /// Cleanup subsystems for a game.
    async fn cleanup_subsystems_for_game(&self, state: &mut AgentState) -> CoreResult<()> {
        // Graphics
        if let Some(graphics) = state.graphics_engine() {
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopping);
            graphics.stop_capture().await?;
            state.set_subsystem_status("graphics".to_string(), SubsystemStatus::Stopped);
        }

        // Audio
        if let Some(audio) = state.audio_engine() {
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopping);
            audio.stop_processing().await?;
            state.set_subsystem_status("audio".to_string(), SubsystemStatus::Stopped);
        }

        // Network
        if let Some(network) = state.network_engine() {
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopping);
            network.stop_monitoring().await?;
            state.set_subsystem_status("network".to_string(), SubsystemStatus::Stopped);
        }

        // System optimizer
        if let Some(optimizer) = state.system_optimizer() {
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopping);
            optimizer.on_game_stop().await?;
            state.set_subsystem_status("system_optimizer".to_string(), SubsystemStatus::Stopped);
        }

        Ok(())
    }

    /// Update subsystem status.
    pub async fn update_subsystem_status(&self, subsystem: String, status: SubsystemStatus) {
        let mut state = self.state.write().await;
        state.set_subsystem_status(subsystem, status);
    }

    /// Get aggregated performance metrics.
    pub async fn get_aggregated_metrics(&self) -> PerformanceMetrics {
        let state = self.state.read().await;
        let mut metrics = PerformanceMetrics::default();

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

        metrics
    }

    /// Check if a subsystem is healthy.
    pub async fn is_subsystem_healthy(&self, subsystem: &str) -> bool {
        let state = self.state.read().await;
        matches!(state.get_subsystem_status(subsystem), Some(SubsystemStatus::Running))
    }

    /// Restart a specific subsystem.
    pub async fn restart_subsystem(&self, subsystem: &str) -> CoreResult<()> {
        warn!("Restarting subsystem: {}", subsystem);

        let mut state = self.state.write().await;
        state.set_subsystem_status(subsystem.to_string(), SubsystemStatus::Stopping);

        // Subsystem-specific restart logic would go here
        // For now, just mark as running again
        state.set_subsystem_status(subsystem.to_string(), SubsystemStatus::Running);

        Ok(())
    }

    /// Apply quality recommendations based on resource pressure.
    pub async fn apply_quality_recommendation(&self) -> CoreResult<()> {
        let state = self.state.read().await;
        if let Some(rm) = state.resource_manager() {
            let recommendation = rm.get_quality_recommendation();

            // Apply to graphics
            if let Some(graphics) = state.graphics_engine() {
                graphics.apply_quality_settings(recommendation).await?;
            }

            // Apply to audio
            if let Some(audio) = state.audio_engine() {
                audio.apply_quality_settings(recommendation).await?;
            }
        }
        Ok(())
    }
}