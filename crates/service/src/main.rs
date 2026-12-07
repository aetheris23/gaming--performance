//! Gaming Performance Windows Service - Main Entry Point.
//!
//! This binary runs as a Windows Service in Session 0 and manages
//! the overall lifecycle of the Gaming Performance system.

use std::process;

use gaming_performance_service::{run_windows_service, ServiceManager};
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

    info!("Gaming Performance Service starting...");

    // Check command line arguments
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 {
        match args[1].as_str() {
            "install" => {
                if let Err(e) = install_service() {
                    error!("Failed to install service: {}", e);
                    process::exit(1);
                }
                info!("Service installed successfully");
                return;
            }
            "uninstall" => {
                if let Err(e) = uninstall_service() {
                    error!("Failed to uninstall service: {}", e);
                    process::exit(1);
                }
                info!("Service uninstalled successfully");
                return;
            }
            "start" => {
                if let Err(e) = start_service() {
                    error!("Failed to start service: {}", e);
                    process::exit(1);
                }
                info!("Service started successfully");
                return;
            }
            "stop" => {
                if let Err(e) = stop_service() {
                    error!("Failed to stop service: {}", e);
                    process::exit(1);
                }
                info!("Service stopped successfully");
                return;
            }
            "status" => {
                if let Err(e) = show_status() {
                    error!("Failed to get status: {}", e);
                    process::exit(1);
                }
                return;
            }
            _ => {}
        }
    }

    // Run as Windows Service
    if let Err(e) = run_windows_service() {
        error!("Service failed: {}", e);
        process::exit(1);
    }
}

fn install_service() -> CoreResult<()> {
    let exe_path = std::env::current_exe()?;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.install()
}

fn uninstall_service() -> CoreResult<()> {
    let exe_path = std::env::current_exe()?;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.uninstall()
}

fn start_service() -> CoreResult<()> {
    let exe_path = std::env::current_exe()?;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.start()
}

fn stop_service() -> CoreResult<()> {
    let exe_path = std::env::current_exe()?;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.stop()
}

fn show_status() -> CoreResult<()> {
    let exe_path = std::env::current_exe()?;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    let status = manager.get_status()?;
    println!("Service Status:");
    println!("  Installed: {}", status.installed);
    println!("  Running: {}", status.running);
    println!("  State: {}", status.state);
    if let Some(pid) = status.process_id {
        println!("  PID: {}", pid);
    }
    Ok(())
}