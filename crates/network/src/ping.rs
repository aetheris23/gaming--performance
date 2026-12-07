//! Ping monitoring.

use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tracing::{debug, info, warn};

use gaming_performance_core::{CoreError, CoreResult};
use ping::Pinger;

/// Ping monitor for measuring latency to endpoints.
pub struct PingMonitor {
    interval_ms: u64,
    endpoints: Arc<RwLock<Vec<String>>>,
    pinger: Pinger,
    running: bool,
    results: Arc<RwLock<Vec<PingResult>>>,
}

/// Ping result for a single endpoint.
#[derive(Debug, Clone)]
pub struct PingResult {
    pub endpoint: String,
    pub latency_ms: f64,
    pub timestamp_ns: u64,
    pub success: bool,
}

impl PingMonitor {
    /// Create a new ping monitor.
    pub async fn new(interval_ms: u64) -> CoreResult<Self> {
        info!("Creating ping monitor with interval: {} ms", interval_ms);
        Ok(Self {
            interval_ms,
            endpoints: Arc::new(RwLock::new(Vec::new())),
            pinger: Pinger::new().map_err(|e| CoreError::network_error(format!("Failed to create pinger: {e}")))?,
            running: false,
            results: Arc::new(RwLock::new(Vec::new())),
        })
    }

    /// Initialize the monitor.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing ping monitor");
        Ok(())
    }

    /// Add endpoints to monitor.
    pub async fn add_endpoints(&mut self, endpoints: Vec<String>) -> CoreResult<()> {
        let mut eps = self.endpoints.write().await;
        eps.extend(endpoints);
        info!("Added {} endpoints to ping monitor", eps.len());
        Ok(())
    }

    /// Start monitoring.
    pub async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting ping monitor");
        self.running = true;

        let interval = Duration::from_millis(self.interval_ms);
        let endpoints = self.endpoints.clone();
        let pinger = self.pinger.clone();
        let results = self.results.clone();
        let running = Arc::new(tokio::sync::watch::channel(true).0);

        tokio::spawn(async move {
            let mut interval_timer = tokio::time::interval(interval);
            let mut running_rx = running.clone();

            while *running_rx.borrow() {
                interval_timer.tick().await;

                let endpoints = endpoints.read().await.clone();
                for endpoint in endpoints {
                    let start = Instant::now();
                    match pinger.ping(&endpoint, Some(Duration::from_secs(2))) {
                        Ok(duration) => {
                            let result = PingResult {
                                endpoint: endpoint.clone(),
                                latency_ms: duration.as_secs_f64() * 1000.0,
                                timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
                                success: true,
                            };
                            results.write().await.push(result);
                        }
                        Err(_) => {
                            let result = PingResult {
                                endpoint: endpoint.clone(),
                                latency_ms: 0.0,
                                timestamp_ns: gaming_performance_core::utils::timestamp_nanos(),
                                success: false,
                            };
                            results.write().await.push(result);
                        }
                    }
                }

                // Keep only recent results
                let mut res = results.write().await;
                if res.len() > 1000 {
                    res.drain(0..res.len() - 1000);
                }
            }
        });

        Ok(())
    }

    /// Stop monitoring.
    pub async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping ping monitor");
        self.running = false;
        Ok(())
    }

    /// Shutdown.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down ping monitor");
        self.stop().await
    }

    /// Get average latency for an endpoint.
    pub async fn get_average_latency(&self, endpoint: &str) -> Option<f64> {
        let results = self.results.read().await;
        let endpoint_results: Vec<f64> = results.iter()
            .filter(|r| r.endpoint == endpoint && r.success)
            .map(|r| r.latency_ms)
            .collect();

        if endpoint_results.is_empty() {
            None
        } else {
            Some(endpoint_results.iter().sum::<f64>() / endpoint_results.len() as f64)
        }
    }

    /// Get packet loss percentage for an endpoint.
    pub async fn get_packet_loss(&self, endpoint: &str) -> Option<f64> {
        let results = self.results.read().await;
        let endpoint_results: Vec<&PingResult> = results.iter()
            .filter(|r| r.endpoint == endpoint)
            .collect();

        if endpoint_results.is_empty() {
            None
        } else {
            let failed = endpoint_results.iter().filter(|r| !r.success).count();
            Some((failed as f64 / endpoint_results.len() as f64) * 100.0)
        }
    }
}