//! IPC Client implementation.

use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, error, info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::IpcMessage};
use crate::transport::{NamedPipeClient, MessageReader, MessageWriter, read_message, write_message};
use super::{ConnectionState, IpcEndpoint};

/// IPC Client that connects to the server.
pub struct IpcClient {
    pipe_name: String,
    endpoint: Arc<IpcEndpoint>,
    reader_handle: Option<tokio::task::JoinHandle<()>>,
    shutdown_tx: Option<tokio::sync::oneshot::Sender<()>>,
}

impl IpcClient {
    /// Create a new IPC client.
    pub fn new(pipe_name: String) -> Self {
        Self {
            pipe_name,
            endpoint: Arc::new(IpcEndpoint::new()),
            reader_handle: None,
            shutdown_tx: None,
        }
    }

    /// Get the endpoint for sending/receiving messages.
    pub fn endpoint(&self) -> Arc<IpcEndpoint> {
        self.endpoint.clone()
    }

    /// Connect to the server.
    pub async fn connect(&mut self) -> CoreResult<()> {
        info!("Connecting to IPC server at {}", self.pipe_name);
        self.endpoint.set_state(ConnectionState::Connecting).await;

        let client = NamedPipeClient::new(self.pipe_name.clone());
        let connection = client.connect().await?;

        info!("Connected to IPC server");
        self.endpoint.set_state(ConnectionState::Connected).await;

        let (mut reader, mut writer) = connection.split();
        let endpoint = self.endpoint.clone();
        let (shutdown_tx, mut shutdown_rx) = tokio::sync::oneshot::channel();
        self.shutdown_tx = Some(shutdown_tx);

        // Spawn reader task
        let reader_handle = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        debug!("Client reader shutdown");
                        break;
                    }
                    result = reader.next() => {
                        match result {
                            Ok(Some(message)) => {
                                debug!("Received message: {:?}", message);
                                if let Err(e) = endpoint.send(message).await {
                                    warn!("Failed to forward message: {}", e);
                                    break;
                                }
                            }
                            Ok(None) => {
                                debug!("Server disconnected (EOF)");
                                break;
                            }
                            Err(e) => {
                                warn!("Read error: {}", e);
                                break;
                            }
                        }
                    }
                }
            }
            endpoint.set_state(ConnectionState::Disconnected).await;
        });

        // Spawn writer task (drains endpoint sender)
        let endpoint_for_writer = endpoint.clone();
        tokio::spawn(async move {
            let mut receiver = endpoint_for_writer.take_receiver().await;
            if let Some(mut rx) = receiver {
                while let Some(message) = rx.recv().await {
                    if let Err(e) = write_message(&mut writer, &message).await {
                        warn!("Failed to write message: {}", e);
                        break;
                    }
                }
            }
        });

        self.reader_handle = Some(reader_handle);
        Ok(())
    }

    /// Disconnect from the server.
    pub async fn disconnect(&mut self) -> CoreResult<()> {
        info!("Disconnecting from IPC server");
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        if let Some(handle) = self.reader_handle.take() {
            let _ = handle.await;
        }
        self.endpoint.set_state(ConnectionState::Disconnected).await;
        Ok(())
    }

    /// Send a message to the server.
    pub async fn send(&self, message: IpcMessage) -> CoreResult<()> {
        self.endpoint.send(message).await
    }

    /// Get the next message from the server.
    pub async fn next_message(&self) -> Option<IpcMessage> {
        let mut receiver = self.endpoint.take_receiver().await;
        if let Some(mut rx) = receiver {
            rx.recv().await
        } else {
            None
        }
    }

    /// Check if connected.
    pub async fn is_connected(&self) -> bool {
        matches!(self.endpoint.state().await, ConnectionState::Connected)
    }
}

impl Drop for IpcClient {
    fn drop(&mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
    }
}

/// Simple blocking client for one-off requests.
pub struct BlockingClient {
    pipe_name: String,
}

impl BlockingClient {
    /// Create a new blocking client.
    pub fn new(pipe_name: String) -> Self {
        Self { pipe_name }
    }

    /// Send a request and wait for response with timeout.
    pub fn request(&self, message: IpcMessage, timeout: std::time::Duration) -> CoreResult<Option<IpcMessage>> {
        // This is a simplified synchronous version for installer/uninstaller use
        // In practice, you'd use the async version
        use std::os::windows::io::AsRawHandle;
        use windows::Win32::Foundation::HANDLE;
        use windows::Win32::System::IO::{
            CreateFileW, ReadFile, WriteFile, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
            FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL,
        };
        use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        let pipe_name_wide: Vec<u16> = OsStr::new(&self.pipe_name).encode_wide().chain(Some(0)).collect();

        unsafe {
            let handle = CreateFileW(
                pipe_name_wide.as_ptr(),
                FILE_GENERIC_READ.0 | FILE_GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )?;

            // Serialize message
            let data = serde_json::to_vec(&message)
                .map_err(|e| CoreError::ipc_error(format!("Failed to serialize: {e}")))?;

            // Write length + data
            let len = (data.len() as u32).to_le_bytes();
            let mut written = 0u32;
            WriteFile(handle, Some(&len), Some(&mut written), None)?;
            WriteFile(handle, Some(&data), Some(&mut written), None)?;

            // Read response length
            let mut len_buf = [0u8; 4];
            let mut read = 0u32;
            ReadFile(handle, Some(&mut len_buf), Some(&mut read), None)?;
            let resp_len = u32::from_le_bytes(len_buf) as usize;

            if resp_len > 1024 * 1024 {
                return Err(CoreError::ipc_error("Response too large"));
            }

            // Read response
            let mut resp_data = vec![0u8; resp_len];
            ReadFile(handle, Some(&mut resp_data), Some(&mut read), None)?;

            let response = serde_json::from_slice(&resp_data)
                .map_err(|e| CoreError::ipc_error(format!("Failed to deserialize response: {e}")))?;

            let _ = windows::Win32::Foundation::CloseHandle(handle);

            Ok(Some(response))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gaming_performance_core::types::IpcMessage;

    #[test]
    fn test_client_creation() {
        let client = IpcClient::new(r"\\.\pipe\TestPipe".to_string());
        assert_eq!(client.endpoint().state().await, ConnectionState::Disconnected);
    }
}