//! Transport layer for IPC communication.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};
use tokio::net::windows::named_pipe::{ClientOptions, ServerOptions};
use bytes::{Buf, BytesMut};
use tracing::{debug, trace};

use gaming_performance_core::{CoreError, CoreResult, types::IpcMessage};

/// Maximum frame size (1 MB).
const MAX_FRAME_SIZE: usize = 1024 * 1024;

/// Message header size (4 bytes for length).
const HEADER_SIZE: usize = 4;

/// Read a message from the stream.
pub async fn read_message<R>(reader: &mut R) -> CoreResult<Option<IpcMessage>>
where
    R: AsyncRead + Unpin,
{
    // Read header (4 bytes for length)
    let mut header = [0u8; HEADER_SIZE];
    match reader.read_exact(&mut header).await {
        Ok(0) => return Ok(None), // EOF
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(CoreError::ipc_error(format!("Failed to read header: {e}"))),
    }

    let length = u32::from_le_bytes(header) as usize;

    if length > MAX_FRAME_SIZE {
        return Err(CoreError::ipc_error(format!("Message too large: {length} bytes")));
    }

    // Read message body
    let mut buffer = vec![0u8; length];
    reader.read_exact(&mut buffer).await
        .map_err(|e| CoreError::ipc_error(format!("Failed to read message body: {e}")))?;

    // Deserialize
    let message = serde_json::from_slice(&buffer)
        .map_err(|e| CoreError::ipc_error(format!("Failed to deserialize message: {e}")))?;

    trace!("Received message: {:?}", message);
    Ok(Some(message))
}

/// Write a message to the stream.
pub async fn write_message<W>(writer: &mut W, message: &IpcMessage) -> CoreResult<()>
where
    W: AsyncWrite + Unpin,
{
    let data = serde_json::to_vec(message)
        .map_err(|e| CoreError::ipc_error(format!("Failed to serialize message: {e}")))?;

    if data.len() > MAX_FRAME_SIZE {
        return Err(CoreError::ipc_error(format!("Message too large: {} bytes", data.len())));
    }

    // Write header (length)
    let header = (data.len() as u32).to_le_bytes();
    writer.write_all(&header).await
        .map_err(|e| CoreError::ipc_error(format!("Failed to write header: {e}")))?;

    // Write body
    writer.write_all(&data).await
        .map_err(|e| CoreError::ipc_error(format!("Failed to write message body: {e}")))?;

    writer.flush().await
        .map_err(|e| CoreError::ipc_error(format!("Failed to flush: {e}")))?;

    trace!("Sent message: {:?}", message);
    Ok(())
}

/// Message reader for framed protocol.
pub struct MessageReader<R> {
    reader: R,
    buffer: BytesMut,
    state: ReadState,
}

enum ReadState {
    ReadingHeader,
    ReadingBody { expected_len: usize },
}

impl<R> MessageReader<R>
where
    R: AsyncRead + Unpin,
{
    /// Create a new message reader.
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buffer: BytesMut::with_capacity(HEADER_SIZE),
            state: ReadState::ReadingHeader,
        }
    }

    /// Read the next message.
    pub async fn next(&mut self) -> CoreResult<Option<IpcMessage>> {
        loop {
            match self.state {
                ReadState::ReadingHeader => {
                    // Ensure we have enough for header
                    if self.buffer.len() < HEADER_SIZE {
                        self.buffer.resize(HEADER_SIZE, 0);
                        let n = self.reader.read(&mut self.buffer[self.buffer.len() - HEADER_SIZE..]).await
                            .map_err(|e| CoreError::ipc_error(format!("Failed to read: {e}")))?;
                        if n == 0 {
                            return Ok(None); // EOF
                        }
                    }

                    // Parse length
                    let length = u32::from_le_bytes([
                        self.buffer[0], self.buffer[1], self.buffer[2], self.buffer[3],
                    ]) as usize;

                    if length > MAX_FRAME_SIZE {
                        return Err(CoreError::ipc_error(format!("Message too large: {length} bytes")));
                    }

                    self.buffer.clear();
                    self.buffer.resize(length, 0);
                    self.state = ReadState::ReadingBody { expected_len: length };
                }
                ReadState::ReadingBody { expected_len } => {
                    let n = self.reader.read(&mut self.buffer).await
                        .map_err(|e| CoreError::ipc_error(format!("Failed to read body: {e}")))?;
                    if n == 0 {
                        return Err(CoreError::ipc_error("Unexpected EOF reading body"));
                    }
                    if n < expected_len {
                        // Need to read more
                        self.buffer.advance(n);
                        continue;
                    }

                    // Deserialize
                    let message = serde_json::from_slice(&self.buffer[..expected_len])
                        .map_err(|e| CoreError::ipc_error(format!("Failed to deserialize: {e}")))?;

                    self.buffer.clear();
                    self.state = ReadState::ReadingHeader;

                    return Ok(Some(message));
                }
            }
        }
    }
}

/// Message writer for framed protocol.
pub struct MessageWriter<W> {
    writer: W,
    buffer: BytesMut,
}

impl<W> MessageWriter<W>
where
    W: AsyncWrite + Unpin,
{
    /// Create a new message writer.
    pub fn new(writer: W) -> Self {
        Self {
            writer,
            buffer: BytesMut::new(),
        }
    }

    /// Write a message.
    pub async fn write(&mut self, message: &IpcMessage) -> CoreResult<()> {
        let data = serde_json::to_vec(message)
            .map_err(|e| CoreError::ipc_error(format!("Failed to serialize: {e}")))?;

        if data.len() > MAX_FRAME_SIZE {
            return Err(CoreError::ipc_error(format!("Message too large: {} bytes", data.len())));
        }

        // Reserve space for header + data
        self.buffer.clear();
        self.buffer.reserve(HEADER_SIZE + data.len());

        // Write header
        self.buffer.extend_from_slice(&(data.len() as u32).to_le_bytes());
        // Write body
        self.buffer.extend_from_slice(&data);

        // Write all
        self.writer.write_all(&self.buffer).await
            .map_err(|e| CoreError::ipc_error(format!("Failed to write: {e}")))?;

        self.writer.flush().await
            .map_err(|e| CoreError::ipc_error(format!("Failed to flush: {e}")))?;

        Ok(())
    }

    /// Get a reference to the inner writer.
    pub fn get_mut(&mut self) -> &mut W {
        &mut self.writer
    }

    /// Consume and return the inner writer.
    pub fn into_inner(self) -> W {
        self.writer
    }
}

/// Named pipe server transport.
pub struct NamedPipeServer {
    pipe_name: String,
}

impl NamedPipeServer {
    /// Create a new named pipe server.
    pub fn new(pipe_name: String) -> Self {
        Self { pipe_name }
    }

    /// Accept a new connection.
    pub async fn accept(&self) -> CoreResult<NamedPipeConnection> {
        let server = ServerOptions::new()
            .first_pipe_instance(false)
            .create(&self.pipe_name)
            .map_err(|e| CoreError::ipc_error(format!("Failed to create pipe server: {e}")))?;

        server.connect().await
            .map_err(|e| CoreError::ipc_error(format!("Failed to accept connection: {e}")))?;

        Ok(NamedPipeConnection { pipe: server })
    }
}

/// Named pipe client transport.
pub struct NamedPipeClient {
    pipe_name: String,
}

impl NamedPipeClient {
    /// Create a new named pipe client.
    pub fn new(pipe_name: String) -> Self {
        Self { pipe_name }
    }

    /// Connect to the server.
    pub async fn connect(&self) -> CoreResult<NamedPipeConnection> {
        let client = ClientOptions::new()
            .open(&self.pipe_name)
            .map_err(|e| CoreError::ipc_error(format!("Failed to open pipe: {e}")))?;

        Ok(NamedPipeConnection { pipe: client })
    }
}

/// Named pipe connection (works for both client and server).
pub struct NamedPipeConnection {
    pipe: tokio::net::windows::named_pipe::NamedPipeClient,
}

impl NamedPipeConnection {
    /// Split into reader and writer.
    pub fn split(self) -> (MessageReader<tokio::net::windows::named_pipe::NamedPipeClient>, MessageWriter<tokio::net::windows::named_pipe::NamedPipeClient>) {
        let (reader, writer) = tokio::io::split(self.pipe);
        (MessageReader::new(reader), MessageWriter::new(writer))
    }
}

impl AsyncRead for NamedPipeConnection {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.pipe).poll_read(cx, buf)
    }
}

impl AsyncWrite for NamedPipeConnection {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.pipe).poll_write(cx, buf)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.pipe).poll_flush(cx)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Pin::new(&mut self.pipe).poll_shutdown(cx)
    }
}