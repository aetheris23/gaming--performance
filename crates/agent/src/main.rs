//! Gaming Performance User-Session Agent - Main Entry Point.
//!
//! This binary runs in the user session and handles game detection,
//! graphics capture, and optimization coordination.

use std::process;

use gaming_performance_agent::run_agent;
use gaming_performance_core::CoreResult;
use gaming_performance_logging::{init_logging, LoggingConfig};
use gaming_performance_config::load_config;
use tracing::{error, info};

fn main() {
    // Initialize logging first
    let config = match load_config() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to load config: {}", e);
            process::exit(1);
        }
    };

    let _guard = match init_logging(&config.logging) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("Failed to initialize logging: {}", e);
            process::exit(1);
        }
    };

    info!("Gaming Performance Agent starting...");

    // Check command line arguments
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "--help" | "-h" => {
                print_help();
                return;
            }
            "--version" | "-v" => {
                println!("Gaming Performance Agent v{}", env!("CARGO_PKG_VERSION"));
                return;
            }
            _ => {}
        }
    }

    // Run the agent
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Failed to create Tokio runtime");

    if let Err(e) = runtime.block_on(run_agent()) {
        error!("Agent failed: {}", e);
        process::exit(1);
    }
}

fn print_help() {
    println!("Gaming Performance Agent - Universal Gaming Optimization System");
    println!();
    println!("Usage: gaming-performance-agent [OPTIONS]");
    println!();
    println!("Options:");
    println!("  -h, --help       Print this help message");
    println!("  -v, --version    Print version information");
    println!();
    println!("This agent runs in the user session and automatically detects games,");
    println!("applies optimizations, and communicates with the system service.");
    println!();
    println!("The agent is automatically started when the user logs in.");
    println!("No manual configuration is required.");
}