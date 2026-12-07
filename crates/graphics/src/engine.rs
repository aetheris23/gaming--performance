//! Graphics engine main entry point.

use super::{GraphicsEngine, GraphicsPipeline, GraphicsDevice, QualityRecommendation, QualityLevel};
use gaming_performance_core::{CoreError, CoreResult, types::{GraphicsConfig, GameInfo, PerformanceMetrics}};
use gaming_performance_hardware_detection::HardwareDetector;

// Re-export main types
pub use super::{GraphicsEngine, GraphicsPipeline, GraphicsDevice, QualityRecommendation, QualityLevel};