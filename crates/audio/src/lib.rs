//! Audio enhancement engine.

mod engine;
mod voice_clarity;
mod footstep_enhancement;
mod noise_reduction;

pub use engine::AudioEngine;
pub use voice_clarity::VoiceClarityProcessor;
pub use footstep_enhancement::FootstepEnhancer;
pub use noise_reduction::NoiseReducer;

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn};

use gaming_performance_core::{CoreError, CoreResult, types::{AudioConfig, GameInfo, PerformanceMetrics}};
use gaming_performance_hardware_detection::HardwareDetector;

/// Audio engine for game audio enhancement.
pub struct AudioEngine {
    config: AudioConfig,
    hardware_detector: Arc<HardwareDetector>,
    voice_processor: Option<VoiceClarityProcessor>,
    footstep_enhancer: Option<FootstepEnhancer>,
    noise_reducer: Option<NoiseReducer>,
    audio_stream: Option<AudioStream>,
    metrics: Arc<RwLock<PerformanceMetrics>>,
    running: bool,
    active_game: Option<GameInfo>,
}

impl AudioEngine {
    /// Create a new audio engine.
    pub async fn new(config: &AudioConfig) -> CoreResult<Self> {
        info!("Creating audio engine");

        let mut voice_processor = None;
        let mut footstep_enhancer = None;
        let mut noise_reducer = None;

        if config.voice_clarity.enabled {
            if let Ok(vp) = VoiceClarityProcessor::new(&config.voice_clarity).await {
                voice_processor = Some(vp);
            }
        }

        if config.footstep_enhancement.enabled {
            if let Ok(fe) = FootstepEnhancer::new(&config.footstep_enhancement).await {
                footstep_enhancer = Some(fe);
            }
        }

        if config.noise_reduction.enabled {
            if let Ok(nr) = NoiseReducer::new(&config.noise_reduction).await {
                noise_reducer = Some(nr);
            }
        }

        Ok(Self {
            config: config.clone(),
            hardware_detector: Arc::new(HardwareDetector::new()),
            voice_processor,
            footstep_enhancer,
            noise_reducer,
            audio_stream: None,
            metrics: Arc::new(RwLock::new(PerformanceMetrics::default())),
            running: false,
            active_game: None,
        })
    }

    /// Initialize the audio engine.
    pub async fn initialize(&mut self) -> CoreResult<()> {
        info!("Initializing audio engine");

        // Initialize processors
        if let Some(vp) = &mut self.voice_processor {
            vp.initialize().await?;
        }

        if let Some(fe) = &mut self.footstep_enhancer {
            fe.initialize().await?;
        }

        if let Some(nr) = &mut self.noise_reducer {
            nr.initialize().await?;
        }

        // Initialize audio stream
        self.audio_stream = Some(AudioStream::new(&self.config).await?);

        info!("Audio engine initialized");
        Ok(())
    }

    /// Start processing audio for a game.
    pub async fn start_processing(&mut self, game_info: &GameInfo) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        info!("Starting audio processing for: {}", game_info.process_name);

        self.active_game = Some(game_info.clone());

        if let Some(stream) = &mut self.audio_stream {
            stream.start().await?;
        }

        self.running = true;
        Ok(())
    }

    /// Stop audio processing.
    pub async fn stop_processing(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        info!("Stopping audio processing");

        if let Some(stream) = &mut self.audio_stream {
            stream.stop().await?;
        }

        self.active_game = None;
        self.running = false;
        Ok(())
    }

    /// Shutdown the audio engine.
    pub async fn shutdown(&mut self) -> CoreResult<()> {
        info!("Shutting down audio engine");
        self.stop_processing().await?;

        if let Some(vp) = &mut self.voice_processor {
            vp.shutdown().await?;
        }
        if let Some(fe) = &mut self.footstep_enhancer {
            fe.shutdown().await?;
        }
        if let Some(nr) = &mut self.noise_reducer {
            nr.shutdown().await?;
        }

        self.audio_stream = None;
        Ok(())
    }

    /// Get current metrics.
    pub async fn get_metrics(&self) -> PerformanceMetrics {
        self.metrics.read().await.clone()
    }

    /// Apply quality settings.
    pub async fn apply_quality_settings(&mut self, recommendation: crate::QualityRecommendation) -> CoreResult<()> {
        // Adjust processing intensity based on recommendation
        if let Some(vp) = &mut self.voice_processor {
            vp.set_intensity(recommendation.sharpening_intensity).await?;
        }
        if let Some(fe) = &mut self.footstep_enhancer {
            fe.set_intensity(recommendation.sharpening_intensity).await?;
        }
        if let Some(nr) = &mut self.noise_reducer {
            nr.set_intensity(recommendation.sharpening_intensity).await?;
        }
        Ok(())
    }

    /// Check if running.
    pub fn is_running(&self) -> bool {
        self.running
    }
}

/// Audio stream for capturing and playback.
struct AudioStream {
    config: AudioConfig,
    input_device: Option<cpal::Device>,
    output_device: Option<cpal::Device>,
    input_stream: Option<cpal::Stream>,
    output_stream: Option<cpal::Stream>,
    running: bool,
}

impl AudioStream {
    async fn new(config: &AudioConfig) -> CoreResult<Self> {
        let host = cpal::default_host();

        let input_device = host.default_input_device();
        let output_device = host.default_output_device();

        Ok(Self {
            config: config.clone(),
            input_device,
            output_device,
            input_stream: None,
            output_stream: None,
            running: false,
        })
    }

    async fn start(&mut self) -> CoreResult<()> {
        if self.running {
            return Ok(());
        }

        // In a real implementation:
        // 1. Create input stream for capturing game audio
        // 2. Create output stream for processed audio
        // 3. Set up processing callback

        self.running = true;
        Ok(())
    }

    async fn stop(&mut self) -> CoreResult<()> {
        if !self.running {
            return Ok(());
        }

        self.input_stream = None;
        self.output_stream = None;
        self.running = false;
        Ok(())
    }
}

/// Quality recommendation (re-export from graphics).
#[derive(Debug, Clone)]
pub struct QualityRecommendation {
    pub upscaling_quality: crate::QualityLevel,
    pub sharpening_intensity: f32,
    pub frame_generation_enabled: bool,
    pub target_fps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QualityLevel {
    UltraQuality,
    Quality,
    Balanced,
    Performance,
    UltraPerformance,
}