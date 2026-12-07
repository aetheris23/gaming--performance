//! IPC Server implementation.

use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::IpcMessage};
use crate::transport::{NamedPipeServer, MessageReader, MessageWriter, read_message, write_message};
use super::{ConnectionState, IpcEndpoint, MessageHandler};

/// IPC Server that accepts connections from clients.
pub struct IpcServer {
    pipe_name: String,
    endpoint: Arc<IpcEndpoint>,
    handler: Option<Arc<dyn MessageHandler>>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl IpcServer {
    /// Create a new IPC server.
    pub fn new(pipe_name: String) -> Self {
        Self {
            pipe_name,
            endpoint: Arc::new(IpcEndpoint::new()),
            handler: None,
            shutdown_tx: None,
        }
    }

    /// Set the message handler.
    pub fn set_handler(&mut self, handler: Arc<dyn MessageHandler>) {
        self.handler = Some(handler.clone());
        self.endpoint.set_handler(handler);
    }

    /// Get the endpoint for sending messages.
    pub fn endpoint(&self) -> Arc<IpcEndpoint> {
        self.endpoint.clone()
    }

    /// Start the server.
    pub async fn start(&mut self) -> CoreResult<()> {
        info!("Starting IPC server on {}", self.pipe_name);

        let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);

        let pipe_name = self.pipe_name.clone();
        let endpoint = self.endpoint.clone();
        let handler = self.handler.clone();

        tokio::spawn(async move {
            let server = NamedPipeServer::new(pipe_name);

            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        info!("IPC server shutdown requested");
                        break;
                    }
                    result = server.accept() => {
                        match result {
                            Ok(connection) => {
                                info!("Client connected");
                                let endpoint = endpoint.clone();
                                let handler = handler.clone();
                                tokio::spawn(async move {
                                    handle_connection(connection, endpoint, handler).await;
                                });
                            }
                            Err(e) => {
                                error!("Failed to accept connection: {}", e);
                                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
                            }
                        }
                    }
                }
            }
        });

        Ok(())
    }

    /// Stop the server.
    pub async fn stop(&mut self) -> CoreResult<()> {
        info!("Stopping IPC server");
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        self.endpoint.set_state(ConnectionState::Disconnected).await;
        Ok(())
    }

    /// Broadcast a message to all connected clients.
    pub async fn broadcast(&self, message: IpcMessage) -> CoreResult<()> {
        self.endpoint.send(message).await
    }
}

/// Handle a single client connection.
async fn handle_connection(
    connection: crate::transport::NamedPipeConnection,
    endpoint: Arc<IpcEndpoint>,
    handler: Option<Arc<dyn MessageHandler>>,
) {
    let (mut reader, mut writer) = connection.split();
    endpoint.set_state(ConnectionState::Connected).await;

    loop {
        tokio::select! {
            result = reader.next() => {
                match result {
                    Ok(Some(message)) => {
                        debug!("Received message: {:?}", message);

                        // Handle message if handler is available
                        if let Some(ref handler) = handler {
                            match handler.handle_message(message).await {
                                Ok(Some(response)) => {
                                    if let Err(e) = write_message(&mut writer, &response).await {
                                        warn!("Failed to send response: {}", e);
                                        break;
                                    }
                                }
                                Ok(None) => {} // No response needed
                                Err(e) => {
                                    warn!("Handler error: {}", e);
                                    // Send error response
                                    let error_msg = IpcMessage::Error {
                                        subsystem: "handler".to_string(),
                                        error: e.to_string(),
                                    };
                                    if let Err(e) = write_message(&mut writer, &error_msg).await {
                                        warn!("Failed to send error response: {}", e);
                                        break;
                                    }
                                }
                            }
                        }

                        // Also forward to endpoint channel for other listeners
                        if let Err(e) = endpoint.send(message).await {
                            warn!("Failed to forward message: {}", e);
                        }
                    }
                    Ok(None) => {
                        debug!("Client disconnected (EOF)");
                        break;
                    }
                    Err(e) => {
                        warn!("Read error: {}", e);
                        break;
                    }
                }
            }
            // Check if endpoint wants to send messages
            // (In a real implementation, we'd have a separate channel for outbound messages)
        }
    }

    endpoint.set_state(ConnectionState::Disconnected).await;
    info!("Client disconnected");
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaming_performance_core::types::IpcMessage;

    #[tokio::test]
    async fn test_server_creation() {
        let server = IpcServer::new(r"\\.\pipe\TestPipe".to_string());
        assert_eq!(server.endpoint().state().await, ConnectionState::Disconnected);
    }
}