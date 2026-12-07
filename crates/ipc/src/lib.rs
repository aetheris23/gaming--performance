//! IPC (Inter-Process Communication) for Gaming Performance.
//!
//! This crate provides communication between the Windows Service and the
//! user-session Agent using named pipes with JSON message serialization.

mod client;
mod server;
mod transport;

pub use client::IpcClient;
pub use server::IpcServer;
pub use transport::{MessageReader, MessageWriter};

use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::IpcMessage};

/// Default pipe name for IPC communication.
const DEFAULT_PIPE_NAME: &str = r"\\.\pipe\GamingPerformanceIPC";

/// Maximum message size (1 MB).
const MAX_MESSAGE_SIZE: usize = 1024 * 1024;

/// IPC connection state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Disconnecting,
}

/// Trait for handling incoming IPC messages.
#[async_trait::async_trait]
pub trait MessageHandler: Send + Sync {
    /// Handle an incoming message.
    async fn handle_message(&self, message: IpcMessage) -> CoreResult<Option<IpcMessage>>;
}

/// IPC endpoint that can both send and receive messages.
pub struct IpcEndpoint {
    sender: mpsc::Sender<IpcMessage>,
    receiver: Arc<RwLock<Option<mpsc::Receiver<IpcMessage>>>>,
    state: Arc<RwLock<ConnectionState>>,
    handler: Option<Arc<dyn MessageHandler>>,
}

impl IpcEndpoint {
    /// Create a new IPC endpoint.
    pub fn new() -> Self {
        let (sender, receiver) = mpsc::channel(100);
        Self {
            sender,
            receiver: Arc::new(RwLock::new(Some(receiver))),
            state: Arc::new(RwLock::new(ConnectionState::Disconnected)),
            handler: None,
        }
    }

    /// Set the message handler.
    pub fn set_handler(&mut self, handler: Arc<dyn MessageHandler>) {
        self.handler = Some(handler);
    }

    /// Get the current connection state.
    pub async fn state(&self) -> ConnectionState {
        *self.state.read().await
    }

    /// Send a message.
    pub async fn send(&self, message: IpcMessage) -> CoreResult<()> {
        if *self.state.read().await != ConnectionState::Connected {
            return Err(CoreError::ipc_error("Not connected"));
        }

        self.sender
            .send(message)
            .await
            .map_err(|e| CoreError::ipc_error(format!("Failed to send message: {e}")))?;

        Ok(())
    }

    /// Take the receiver for processing messages.
    pub async fn take_receiver(&self) -> Option<mpsc::Receiver<IpcMessage>> {
        self.receiver.write().await.take()
    }

    /// Set connection state.
    pub async fn set_state(&self, state: ConnectionState) {
        *self.state.write().await = state;
    }
}

impl Default for IpcEndpoint {
    fn default() -> Self {
        Self::new()
    }
}

/// Build an IPC server.
pub fn build_server(pipe_name: Option<String>) -> IpcServer {
    IpcServer::new(pipe_name.unwrap_or_else(|| DEFAULT_PIPE_NAME.to_string()))
}

/// Build an IPC client.
pub fn build_client(pipe_name: Option<String>) -> IpcClient {
    IpcClient::new(pipe_name.unwrap_or_else(|| DEFAULT_PIPE_NAME.to_string()))
}

/// Simple request-response client for one-off queries.
pub struct RequestClient {
    client: IpcClient,
}

impl RequestClient {
    /// Create a new request client.
    pub async fn connect(pipe_name: Option<String>) -> CoreResult<Self> {
        let client = build_client(pipe_name);
        client.connect().await?;
        Ok(Self { client })
    }

    /// Send a request and wait for a response.
    pub async fn request(&mut self, message: IpcMessage, timeout: std::time::Duration) -> CoreResult<Option<IpcMessage>> {
        self.client.send(message).await?;

        let response = tokio::time::timeout(timeout, self.client.next_message()).await
            .map_err(|_| CoreError::timeout("Request timed out"))?;

        Ok(response)
    }

    /// Close the connection.
    pub async fn close(self) -> CoreResult<()> {
        self.client.disconnect().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaming_performance_core::types::IpcMessage;

    #[tokio::test]
    async fn test_endpoint_creation() {
        let endpoint = IpcEndpoint::new();
        assert_eq!(endpoint.state().await, ConnectionState::Disconnected);
    }

    #[test]
    fn test_message_serialization() {
        let msg = IpcMessage::Heartbeat;
        let json = serde_json::to_string(&msg).unwrap();
        let decoded: IpcMessage = serde_json::from_str(&json).unwrap();
        assert_eq!(msg, decoded);
    }
}