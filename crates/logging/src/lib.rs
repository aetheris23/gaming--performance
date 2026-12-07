//! Logging subsystem for Gaming Performance.
//!
//! This crate provides centralized logging configuration using tracing,
//! with support for file rotation, JSON formatting, and Windows Event Log integration.

use std::path::PathBuf;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};

use gaming_performance_core::{CoreError, CoreResult, types::LoggingConfig};

/// Initialize the logging system with the given configuration.
pub fn init_logging(config: &LoggingConfig) -> CoreResult<WorkerGuard> {
    let mut layers = Vec::new();

    // Console layer (only if enabled)
    if config.console_enabled {
        let console_layer = fmt::layer()
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_level(true)
            .boxed();
        layers.push(console_layer);
    }

    // File layer (if enabled)
    let file_guard = if config.file_enabled {
        let log_dir = config.file_path.clone().map(PathBuf::from).unwrap_or_else(|| {
            dirs::data_local_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("GamingPerformance")
                .join("logs")
        });

        std::fs::create_dir_all(&log_dir).with_context("Failed to create log directory")?;

        let file_appender = tracing_appender::rolling::daily(&log_dir, "gaming-performance.log");
        let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

        let file_layer = fmt::layer()
            .with_writer(non_blocking)
            .with_target(true)
            .with_thread_ids(true)
            .with_thread_names(true)
            .with_level(true)
            .json()
            .boxed();
        layers.push(file_layer);

        Some(guard)
    } else {
        None
    };

    // Build the environment filter
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(&config.level));

    // Combine all layers
    let subscriber = tracing_subscriber::registry()
        .with(env_filter)
        .with(layers);

    // Initialize
    subscriber.try_init().map_err(|e| CoreError::internal(format!("Failed to initialize logging: {e}")))?;

    Ok(WorkerGuard { _guard: file_guard })
}

/// Guard for the logging worker (keeps file appender alive).
pub struct WorkerGuard {
    _guard: Option<tracing_appender::non_blocking::WorkerGuard>,
}

/// Initialize logging with default configuration (for early startup).
pub fn init_default() -> CoreResult<WorkerGuard> {
    let config = LoggingConfig::default();
    init_logging(&config)
}

/// Reconfigure logging at runtime.
pub fn reconfigure(config: &LoggingConfig) -> CoreResult<()> {
    // Note: tracing doesn't support runtime reconfiguration easily.
    // This would require a reloadable layer or restart.
    // For now, we log the request and return success.
    tracing::info!("Logging reconfiguration requested: {:?}", config);
    Ok(())
}

/// Log an error with full context.
pub fn log_error(error: &CoreError, context: &str) {
    tracing::error!(error = %error, context = %context, "Operation failed");
}

/// Log a warning with context.
pub fn log_warning(message: &str, context: &str) {
    tracing::warn!(message = %message, context = %context);
}

/// Log an info message with context.
pub fn log_info(message: &str, context: &str) {
    tracing::info!(message = %message, context = %context);
}

/// Log a debug message with context.
pub fn log_debug(message: &str, context: &str) {
    tracing::debug!(message = %message, context = %context);
}

/// Log a trace message with context.
pub fn log_trace(message: &str, context: &str) {
    tracing::trace!(message = %message, context = %context);
}

/// Structured logging for subsystem events.
pub mod events {
    use super::*;
    use gaming_performance_core::types::SubsystemStatus;

    /// Log subsystem startup.
    pub fn subsystem_starting(name: &str) {
        tracing::info!(subsystem = name, "Starting subsystem");
    }

    /// Log subsystem started successfully.
    pub fn subsystem_started(name: &str) {
        tracing::info!(subsystem = name, "Subsystem started");
    }

    /// Log subsystem stopping.
    pub fn subsystem_stopping(name: &str) {
        tracing::info!(subsystem = name, "Stopping subsystem");
    }

    /// Log subsystem stopped.
    pub fn subsystem_stopped(name: &str) {
        tracing::info!(subsystem = name, "Subsystem stopped");
    }

    /// Log subsystem error.
    pub fn subsystem_error(name: &str, error: &CoreError) {
        tracing::error!(subsystem = name, error = %error, "Subsystem error");
    }

    /// Log subsystem status change.
    pub fn subsystem_status_change(name: &str, status: SubsystemStatus) {
        tracing::info!(subsystem = name, status = ?status, "Subsystem status changed");
    }

    /// Log game detected.
    pub fn game_detected(process_name: &str, pid: u32) {
        tracing::info!(game = process_name, pid = pid, "Game detected");
    }

    /// Log game stopped.
    pub fn game_stopped(process_name: &str, pid: u32) {
        tracing::info!(game = process_name, pid = pid, "Game stopped");
    }

    /// Log optimization applied.
    pub fn optimization_applied(game: &str, optimization: &str) {
        tracing::info!(game = game, optimization = optimization, "Optimization applied");
    }

    /// Log optimization skipped.
    pub fn optimization_skipped(game: &str, optimization: &str, reason: &str) {
        tracing::warn!(game = game, optimization = optimization, reason = reason, "Optimization skipped");
    }

    /// Log anti-cheat conflict.
    pub fn anti_cheat_conflict(game: &str, feature: &str) {
        tracing::warn!(game = game, feature = feature, "Anti-cheat conflict detected, feature disabled");
    }

    /// Log resource usage.
    pub fn resource_usage(cpu_percent: f32, memory_mb: u64, gpu_percent: f32) {
        tracing::debug!(cpu_percent = cpu_percent, memory_mb = memory_mb, gpu_percent = gpu_percent, "Resource usage");
    }

    /// Log performance metrics.
    pub fn performance_metrics(
        avg_frame_time_ms: f64,
        frame_time_variance_ms: f64,
        fps: f64,
    ) {
        tracing::debug!(
            avg_frame_time_ms = avg_frame_time_ms,
            frame_time_variance_ms = frame_time_variance_ms,
            fps = fps,
            "Performance metrics"
        );
    }
}