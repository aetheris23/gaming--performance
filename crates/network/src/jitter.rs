//! Jitter monitoring.

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult};

/// Jitter monitor.
pub struct JitterMonitor {
    running: bool,
    samples: Arc<RwLock<Vec<JitterSample>>>,
}

/// Jitter sample.
#[derive(Debug, Clone)]
pub struct JitterSample {
    pub endpoint: String,
    pub latency_ms: f64,
    pub timestamp_ns: u64,
}

impl JitterMonitor {
    /// Create a new jitter monitor.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating jitter monitor");
        Ok(Self {
            running: false,
            samples: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Initialize the monitor.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing jitter monitor");
        Ok(())
    }

    /// Start monitoring.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting jitter monitor");
        self.running = true;
        Ok(())
    }

    /// Stop monitoring.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping jitter monitor");
        self.running = false;
        Ok(())
    }

    /// Shutdown.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down jitter monitor");
        self.stop().await
    }

    /// Record a latency sample.
    pub async fn record_sample(&self, endpoint: String, latency_ms: f64) {
        let sample = JitterSample {
            endpoint,
            latency_ms,
            timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
        };
        self.samples.write().await.push(sample);

        // Keep only recent samples
        let mut samples = self.samples.write().await;
        if samples.len() > 1000 {
            samples.drain(0..samples.len() - 1000);
        }
    }

    /// Get jitter (standard deviation of latency) for an endpoint.
    pub async fn get_jitter(&self, endpoint: &str) -> Option<f64> {
        let samples = self.samples.read().await;
        let endpoint_samples: Vec<f64> = samples.iter()
            .filter(|s| s.endpoint == endpoint)
            .map(|s| s.latency_ms)
            .collect();

        if endpoint_samples.len() < 2 {
            return None;
        }

        let mean = endpoint_samples.iter().sum::<f64>() / endpoint_samples.len() as f64;
        let variance = endpoint_samples.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / endpoint_samples.len() as f64;

        Some(variance.sqrt())
    }
}