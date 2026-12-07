//! Core types and utilities for Gaming Performance.
//!
//! This crate provides shared types, error definitions, and common utilities
//! used across all subsystems of the Gaming Performance application.

pub mod error;
pub mod types;
pub mod utils;

pub use error::{CoreError, CoreResult};
pub use types::*;
pub use utils::*;