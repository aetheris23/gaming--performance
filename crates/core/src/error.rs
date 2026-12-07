//! Error types for Gaming Performance.

use std::fmt;
use thiserror::Error;
use windows::core::Error as WindowsError;

/// Result type alias for core operations.
pub type CoreResult<T> = Result<T, CoreError>;

/// Core error types that can occur across all subsystems.
#[derive(Error, Debug)]
pub enum CoreError {
    /// Windows API error.
    #[error("Windows API error: {0}")]
    Windows(#[from] WindowsError),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization/deserialization error.
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    /// Configuration error.
    #[error("Configuration error: {0}")]
    Config(String),

    /// Hardware not supported.
    #[error("Hardware not supported: {0}")]
    HardwareNotSupported(String),

    /// Feature not available on current system.
    #[error("Feature not available: {0}")]
    FeatureNotAvailable(String),

    /// Resource exhausted.
    #[error("Resource exhausted: {0}")]
    ResourceExhausted(String),

    /// Operation timeout.
    #[error("Operation timeout: {0}")]
    Timeout(String),

    /// Invalid state for operation.
    #[error("Invalid state: {0}")]
    InvalidState(String),

    /// Permission denied.
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    /// Subsystem not initialized.
    #[error("Subsystem not initialized: {0}")]
    NotInitialized(String),

    /// Subsystem already running.
    #[error("Subsystem already running: {0}")]
    AlreadyRunning(String),

    /// Subsystem stopped.
    #[error("Subsystem stopped: {0}")]
    Stopped(String),

    /// Anti-cheat compatibility conflict.
    #[error("Anti-cheat conflict detected: {0}")]
    AntiCheatConflict(String),

    /// Game process not found.
    #[error("Game process not found: {0}")]
    GameNotFound(String),

    /// Capture failed.
    #[error("Capture failed: {0}")]
    CaptureFailed(String),

    /// Graphics device lost.
    #[error("Graphics device lost: {0}")]
    DeviceLost(String),

    /// Audio device error.
    #[error("Audio device error: {0}")]
    AudioDeviceError(String),

    /// Network error.
    #[error("Network error: {0}")]
    NetworkError(String),

    /// IPC communication error.
    #[error("IPC error: {0}")]
    IpcError(String),

    /// Generic internal error.
    #[error("Internal error: {0}")]
    Internal(String),
}

impl CoreError {
    /// Create a new configuration error.
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }

    /// Create a new hardware not supported error.
    pub fn hardware_not_supported(msg: impl Into<String>) -> Self {
        Self::HardwareNotSupported(msg.into())
    }

    /// Create a new feature not available error.
    pub fn feature_not_available(msg: impl Into<String>) -> Self {
        Self::FeatureNotAvailable(msg.into())
    }

    /// Create a new resource exhausted error.
    pub fn resource_exhausted(msg: impl Into<String>) -> Self {
        Self::ResourceExhausted(msg.into())
    }

    /// Create a new timeout error.
    pub fn timeout(msg: impl Into<String>) -> Self {
        Self::Timeout(msg.into())
    }

    /// Create a new invalid state error.
    pub fn invalid_state(msg: impl Into<String>) -> Self {
        Self::InvalidState(msg.into())
    }

    /// Create a new permission denied error.
    pub fn permission_denied(msg: impl Into<String>) -> Self {
        Self::PermissionDenied(msg.into())
    }

    /// Create a new not initialized error.
    pub fn not_initialized(msg: impl Into<String>) -> Self {
        Self::NotInitialized(msg.into())
    }

    /// Create a new already running error.
    pub fn already_running(msg: impl Into<String>) -> Self {
        Self::AlreadyRunning(msg.into())
    }

    /// Create a new stopped error.
    pub fn stopped(msg: impl Into<String>) -> Self {
        Self::Stopped(msg.into())
    }

    /// Create a new anti-cheat conflict error.
    pub fn anti_cheat_conflict(msg: impl Into<String>) -> Self {
        Self::AntiCheatConflict(msg.into())
    }

    /// Create a new game not found error.
    pub fn game_not_found(msg: impl Into<String>) -> Self {
        Self::GameNotFound(msg.into())
    }

    /// Create a new capture failed error.
    pub fn capture_failed(msg: impl Into<String>) -> Self {
        Self::CaptureFailed(msg.into())
    }

    /// Create a new device lost error.
    pub fn device_lost(msg: impl Into<String>) -> Self {
        Self::DeviceLost(msg.into())
    }

    /// Create a new audio device error.
    pub fn audio_device_error(msg: impl Into<String>) -> Self {
        Self::AudioDeviceError(msg.into())
    }

    /// Create a new network error.
    pub fn network_error(msg: impl Into<String>) -> Self {
        Self::NetworkError(msg.into())
    }

    /// Create a new IPC error.
    pub fn ipc_error(msg: impl Into<String>) -> Self {
        Self::IpcError(msg.into())
    }

    /// Create a new internal error.
    pub fn internal(msg: impl Into<String>) -> Self {
        Self::Internal(msg.into())
    }

    /// Check if this error is recoverable.
    pub fn is_recoverable(&self) -> bool {
        matches!(
            self,
            CoreError::Timeout(_)
                | CoreError::ResourceExhausted(_)
                | CoreError::CaptureFailed(_)
                | CoreError::DeviceLost(_)
                | CoreError::NetworkError(_)
                | CoreError::IpcError(_)
        )
    }

    /// Check if this error indicates a permanent failure.
    pub fn is_permanent(&self) -> bool {
        matches!(
            self,
            CoreError::HardwareNotSupported(_)
                | CoreError::FeatureNotAvailable(_)
                | CoreError::PermissionDenied(_)
                | CoreError::AntiCheatConflict(_)
        )
    }
}

/// Trait for converting errors into CoreError with context.
pub trait IntoCoreError<T> {
    /// Convert with additional context.
    fn with_context(self, context: &str) -> CoreResult<T>;
}

impl<T, E> IntoCoreError<T> for Result<T, E>
where
    E: Into<CoreError>,
{
    fn with_context(self, context: &str) -> CoreResult<T> {
        self.map_err(|e| {
            let core_error: CoreError = e.into();
            CoreError::internal(format!("{context}: {core_error}"))
        })
    }
}