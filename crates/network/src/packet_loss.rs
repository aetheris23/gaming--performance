//! Packet loss monitoring.

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult};

/// Packet loss monitor.
pub struct PacketLossMonitor {
    running: bool,
    samples: Arc<RwLock<Vec<PacketSample>>>,
}

/// Packet sample for loss calculation.
#[derive(Debug, Clone)]
pub struct PacketSample {
    pub endpoint: String,
    pub sent: u64,
    pub received: u64,
    pub timestamp_ns: u64,
}

impl PacketLossMonitor {
    /// Create a new packet loss monitor.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating packet loss monitor");
        Ok(Self {
            running: false,
            samples: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Initialize the monitor.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing packet loss monitor");
        Ok(())
    }

    /// Start monitoring.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting packet loss monitor");
        self.running = true;

        // In a real implementation, this would:
        // 1. Monitor network interfaces for packet drops
        // 2. Use ETW or Windows Performance Counters
        // 3. Track per-process packet loss if possible

        Ok(())
    }

    /// Stop monitoring.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping packet loss monitor");
        self.running = false;
        Ok(())
    }

    /// Shutdown.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down packet loss monitor");
        self.stop().await
    }

    /// Record a packet sample.
    pub async fn record_sample(&self, endpoint: String, sent: u64, received: u64) {
        let sample = PacketSample {
            endpoint,
            sent,
            received,
            timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
        };
        self.samples.write().await.push(sample);

        // Keep only recent samples
        let mut samples = self.samples.write().await;
        if samples.len() > 1000 {
            samples.drain(0..samples.len() - 1000);
        }
    }

    /// Get packet loss percentage for an endpoint.
    pub async fn get_packet_loss(&self, endpoint: &str) -> Option<f64> {
        let samples = self.samples.read().await;
        let endpoint_samples: Vec<&PacketSample> = samples.iter()
            .filter(|s| s.endpoint == endpoint)
            .collect();

        if endpoint_samples.is_empty() {
            return None;
        }

        let total_sent: u64 = endpoint_samples.iter().map(|s| s.sent).sum();
        let total_received: u64 = endpoint_samples.iter().map(|s| s.received).sum();

        if total_sent == 0 {
            None
        } else {
            Some(((total_sent - total_received) as f64 / total_sent as f64) * 100.0)
        }
    }
}