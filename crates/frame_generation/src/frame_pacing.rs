//! Frame pacing for smooth frame delivery.

use std::time::{Duration, Instant};
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::FramePacingConfig};
use super::FramePacer;

/// Frame pacer for consistent frame timing.
pub struct FramePacer {
    config: FramePacingConfig,
    frame_queue: Vec<PacedFrame>,
    last_present_time: Instant,
    target_frame_duration: Duration,
    initialized: bool,
}

/// A frame in the pacing queue.
#[derive(Debug, Clone)]
pub struct PacedFrame {
    pub frame: crate::CapturedFrame,
    pub target_present_time: Instant,
    pub frame_number: u64,
}

impl FramePacer {
    /// Create a new frame pacer.
    pub async fn new() -> CoreResult<Self> {
        info!("Creating frame pacer");
        Ok(Self {
            config: FramePacingConfig::default(),
            frame_queue: Vec::new(),
            last_present_time: Instant::now(),
            target_frame_duration: Duration::from_millis(16), // ~60 FPS default
            initialized: false,
        })
    }

    /// Initialize the pacer.
    pub async fn initialize(&mut self, config: &FramePacingConfig) -> CoreResult<()> {
        info!("Initializing frame pacer with target: {:.2} ms", config.target_frame_time_ms);

        self.config = config.clone();
        self.target_frame_duration = Duration::from_secs_f64(config.target_frame_time_ms / 1000.0);
        self.frame_queue.clear();
        self.initialized = true;

        info!("Frame pacer initialized");
        Ok(())
    }

    /// Add a frame to the pacing queue.
    pub fn queue_frame(&mut self, frame: crate::CapturedFrame, frame_number: u64) {
        if !self.initialized {
            return;
        }

        let target_time = self.last_present_time + self.target_frame_duration;
        self.frame_queue.push(PacedFrame {
            frame,
            target_present_time: target_time,
            frame_number,
        });

        // Limit queue size
        if self.frame_queue.len() > self.config.max_frame_queue_size as usize {
            self.frame_queue.remove(0);
        }
    }

    /// Get the next frame to present (if it's time).
    pub fn get_next_frame(&mut self) -> Option<crate::CapturedFrame> {
        if !self.initialized || self.frame_queue.is_empty() {
            return None;
        }

        let now = Instant::now();
        let next_frame = &self.frame_queue[0];

        if now >= next_frame.target_present_time {
            let frame = self.frame_queue.remove(0);
            self.last_present_time = now;
            Some(frame.frame)
        } else {
            None
        }
    }

    /// Get time until next frame should be presented.
    pub fn time_until_next_frame(&self) -> Option<Duration> {
        if !self.initialized || self.frame_queue.is_empty() {
            return None;
        }

        let now = Instant::now();
        let next_time = self.frame_queue[0].target_present_time;

        if next_time > now {
            Some(next_time - now)
        } else {
            Some(Duration::from_nanos(0))
        }
    }

    /// Clear the frame queue.
    pub fn clear(&mut self) {
        self.frame_queue.clear();
    }

    /// Shutdown.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down frame pacer");
        self.frame_queue.clear();
        self.initialized = false;
        Ok(())
    }
}