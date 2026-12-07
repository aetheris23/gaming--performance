//! Configuration management for Gaming Performance.
//!
//! This crate handles loading, saving, and managing application configuration
//! using TOML files with support for default values and validation.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use config::{Config, File, FileFormat};
use dirs;
use gaming_performance_core::{CoreError, CoreResult, types::AppConfig};
use once_cell::sync::Lazy;

/// Global configuration instance.
static GLOBAL_CONFIG: Lazy<Arc<parking_lot::RwLock<Option<AppConfig>>>> =
    Lazy::new(|| Arc::new(parking_lot::RwLock::new(None)));

/// Get the default configuration file path.
fn default_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("GamingPerformance")
        .join("config.toml")
}

/// Load configuration from file, falling back to defaults.
pub fn load_config() -> CoreResult<AppConfig> {
    let config_path = default_config_path();

    let mut builder = Config::builder()
        .add_source(File::from_str(
            include_str!("../../../../default_config.toml"),
            FileFormat::Toml,
        ))
        .add_source(File::from(config_path).required(false))
        .add_source(config::Environment::with_prefix("GP").separator("__"));

    let config = builder.build().map_err(|e| CoreError::config(format!("Failed to build config: {e}")))?;
    let app_config: AppConfig = config.try_deserialize().map_err(|e| CoreError::config(format!("Failed to deserialize config: {e}")))?;

    validate_config(&app_config)?;

    Ok(app_config)
}

/// Load configuration and store it globally.
pub fn init_config() -> CoreResult<AppConfig> {
    let config = load_config()?;
    *GLOBAL_CONFIG.write() = Some(config.clone());
    Ok(config)
}

/// Get the current global configuration.
pub fn get_config() -> Option<AppConfig> {
    GLOBAL_CONFIG.read().clone()
}

/// Update the global configuration.
pub fn set_config(config: AppConfig) -> CoreResult<()> {
    validate_config(&config)?;
    *GLOBAL_CONFIG.write() = Some(config);
    Ok(())
}

/// Save the current configuration to file.
pub fn save_config(config: &AppConfig) -> CoreResult<()> {
    let config_path = default_config_path();
    let config_dir = config_path.parent().unwrap();

    std::fs::create_dir_all(config_dir).with_context("Failed to create config directory")?;

    let toml = toml::to_string_pretty(config).map_err(|e| CoreError::config(format!("Failed to serialize config: {e}")))?;
    std::fs::write(&config_path, toml).with_context("Failed to write config file")?;

    Ok(())
}

/// Validate configuration values.
fn validate_config(config: &AppConfig) -> CoreResult<()> {
    // Validate service config
    if config.service.name.is_empty() {
        return Err(CoreError::config("Service name cannot be empty"));
    }

    // Validate agent config
    if config.agent.detection_interval_ms == 0 {
        return Err(CoreError::config("Detection interval must be greater than 0"));
    }
    if config.agent.metrics_interval_ms == 0 {
        return Err(CoreError::config("Metrics interval must be greater than 0"));
    }

    // Validate graphics config
    if config.graphics.capture.target_fps == 0 {
        return Err(CoreError::config("Capture target FPS must be greater than 0"));
    }
    if config.graphics.upscaling.target_scale_factor <= 1.0 {
        return Err(CoreError::config("Upscaling scale factor must be greater than 1.0"));
    }
    if config.graphics.frame_generation.min_input_fps == 0 {
        return Err(CoreError::config("Frame generation min input FPS must be greater than 0"));
    }

    // Validate audio config
    if config.audio.processing_latency_ms == 0 {
        return Err(CoreError::config("Audio processing latency must be greater than 0"));
    }

    // Validate network config
    if config.network.ping_interval_ms == 0 {
        return Err(CoreError::config("Network ping interval must be greater than 0"));
    }

    // Validate system optimizer config
    if config.system_optimizer.idle_cpu_threshold_percent > 100.0 {
        return Err(CoreError::config("Idle CPU threshold must be <= 100%"));
    }
    if config.system_optimizer.idle_gpu_threshold_percent > 100.0 {
        return Err(CoreError::config("Idle GPU threshold must be <= 100%"));
    }

    // Validate logging config
    let valid_levels = ["trace", "debug", "info", "warn", "error"];
    if !valid_levels.contains(&config.logging.level.to_lowercase().as_str()) {
        return Err(CoreError::config(format!("Invalid log level: {}", config.logging.level)));
    }

    Ok(())
}

/// Get a configuration value by key path (e.g., "graphics.capture.target_fps").
pub fn get_config_value(key: &str) -> Option<serde_json::Value> {
    let config = get_config()?;
    let value = serde_json::to_value(config).ok()?;
    get_nested_value(&value, key)
}

/// Set a configuration value by key path.
pub fn set_config_value(key: &str, value: serde_json::Value) -> CoreResult<()> {
    let mut config = get_config().ok_or_else(|| CoreError::config("Configuration not initialized"))?;
    let mut json = serde_json::to_value(&config).map_err(|e| CoreError::config(format!("Failed to serialize config: {e}")))?;
    set_nested_value(&mut json, key, value)?;
    let new_config: AppConfig = serde_json::from_value(json).map_err(|e| CoreError::config(format!("Failed to deserialize config: {e}")))?;
    set_config(new_config)
}

/// Helper to get a nested value from JSON using dot notation.
fn get_nested_value(value: &serde_json::Value, key: &str) -> Option<serde_json::Value> {
    let parts: Vec<&str> = key.split('.').collect();
    let mut current = value;

    for part in parts {
        current = current.get(part)?;
    }

    Some(current.clone())
}

/// Helper to set a nested value in JSON using dot notation.
fn set_nested_value(value: &mut serde_json::Value, key: &str, new_value: serde_json::Value) -> CoreResult<()> {
    let parts: Vec<&str> = key.split('.').collect();
    let mut current = value;

    for (i, part) in parts.iter().enumerate() {
        if i == parts.len() - 1 {
            if let serde_json::Value::Object(obj) = current {
                obj.insert(part.to_string(), new_value);
                return Ok(());
            }
            return Err(CoreError::config("Cannot set value: parent is not an object"));
        }

        current = current.get_mut(part).ok_or_else(|| CoreError::config(format!("Key not found: {part}")))?;
    }

    Ok(())
}

/// Reset configuration to defaults.
pub fn reset_config() -> CoreResult<()> {
    let default_config = AppConfig::default();
    set_config(default_config)?;
    save_config(&AppConfig::default())
}

/// Watch for configuration file changes (returns a receiver for reload notifications).
pub fn watch_config() -> CoreResult<tokio::sync::watch::Receiver<()>> {
    let (tx, rx) = tokio::sync::watch::channel(());

    let config_path = default_config_path();
    let config_dir = config_path.parent().unwrap_or(Path::new(".")).to_path_buf();

    tokio::spawn(async move {
        use tokio::fs;
        use tokio::time::{interval, Duration};

        let mut last_modified = fs::metadata(&config_path)
            .await
            .ok()
            .and_then(|m| m.modified().ok());

        let mut check_interval = interval(Duration::from_secs(5));

        loop {
            check_interval.tick().await;

            if let Ok(metadata) = fs::metadata(&config_path).await {
                if let Ok(modified) = metadata.modified() {
                    if last_modified != Some(modified) {
                        last_modified = Some(modified);
                        let _ = tx.send(());
                    }
                }
            }
        }
    });

    Ok(rx)
}

use parking_lot;