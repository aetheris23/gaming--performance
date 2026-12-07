//! Gaming Performance Installer - Main Entry Point.
//!
//! This binary installs the Gaming Performance system including
//! the Windows Service and user-session agent startup.

use std::path::PathBuf;
use std::process;

use gaming_performance_core::CoreResult;
use gaming_performance_logging::{init_logging, LoggingConfig};
use gaming_performance_config::load_config;
use tracing::{error, info, warn};

fn main() {
    // Initialize logging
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

    info!("Gaming Performance Installer starting...");

    // Check command line arguments
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 {
        print_help();
        process::exit(1);
    }

    let command = &args[1];

    let result = match command.as_str() {
        "install" => install(),
        "uninstall" => uninstall(),
        "upgrade" => upgrade(),
        "status" => show_status(),
        _ => {
            eprintln!("Unknown command: {}", command);
            print_help();
            Err(gaming_performance_core::CoreError::internal("Unknown command"))
        }
    };

    if let Err(e) = result {
        error!("Operation failed: {}", e);
        process::exit(1);
    }
}

fn install() -> CoreResult<()> {
    info!("Installing Gaming Performance...");

    // Get installation directory
    let install_dir = get_install_dir()?;
    info!("Installation directory: {}", install_dir.display());

    // Create installation directory
    std::fs::create_dir_all(&install_dir)?;

    // Copy binaries (in real installer, these would be embedded or extracted)
    copy_binaries(&install_dir)?;

    // Install Windows Service
    install_service(&install_dir)?;

    // Configure user-session agent startup
    configure_agent_startup(&install_dir)?;

    // Create default configuration
    create_default_config(&install_dir)?;

    // Start service
    start_service()?;

    info!("Installation completed successfully!");
    println!("Gaming Performance has been installed successfully.");
    println!("The service is now running and the agent will start on next login.");
    println!();
    println!("Installation directory: {}", install_dir.display());

    Ok(())
}

fn uninstall() -> CoreResult<()> {
    info!("Uninstalling Gaming Performance...");

    let install_dir = get_install_dir()?;

    // Stop and uninstall service
    stop_service()?;
    uninstall_service()?;

    // Remove agent startup
    remove_agent_startup()?;

    // Remove installation directory (optional - could keep config)
    if std::fs::exists(&install_dir)? {
        warn!("Removing installation directory: {}", install_dir.display());
        std::fs::remove_dir_all(&install_dir)?;
    }

    info!("Uninstallation completed successfully!");
    println!("Gaming Performance has been uninstalled successfully.");

    Ok(())
}

fn upgrade() -> CoreResult<()> {
    info!("Upgrading Gaming Performance...");

    let install_dir = get_install_dir()?;

    // Stop service
    stop_service()?;

    // Backup config
    backup_config(&install_dir)?;

    // Copy new binaries
    copy_binaries(&install_dir)?;

    // Restore config
    restore_config(&install_dir)?;

    // Start service
    start_service()?;

    info!("Upgrade completed successfully!");
    println!("Gaming Performance has been upgraded successfully.");

    Ok(())
}

fn show_status() -> CoreResult<()> {
    let install_dir = get_install_dir()?;
    let exe_path = install_dir.join("gaming-performance-service.exe");

    if !exe_path.exists() {
        println!("Gaming Performance is not installed.");
        return Ok(());
    }

    // Check service status
    use gaming_performance_service::ServiceManager;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );

    let status = manager.get_status()?;
    println!("Gaming Performance Status:");
    println!("  Installed: {}", status.installed);
    println!("  Running: {}", status.running);
    println!("  State: {}", status.state);
    if let Some(pid) = status.process_id {
        println!("  Service PID: {}", pid);
    }

    // Check agent
    let agent_path = install_dir.join("gaming-performance-agent.exe");
    println!("  Agent exists: {}", agent_path.exists());

    Ok(())
}

fn get_install_dir() -> CoreResult<PathBuf> {
    // Default to Program Files
    let program_files = std::env::var("PROGRAMFILES")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(r"C:\Program Files"));

    Ok(program_files.join("GamingPerformance"))
}

fn copy_binaries(install_dir: &PathBuf) -> CoreResult<()> {
    // In a real installer, these would be embedded resources or extracted from archive
    // For now, we assume they're in the same directory as the installer
    let current_exe = std::env::current_exe()?;
    let installer_dir = current_exe.parent().unwrap();

    let binaries = [
        "gaming-performance-service.exe",
        "gaming-performance-agent.exe",
    ];

    for binary in binaries {
        let src = installer_dir.join(binary);
        let dst = install_dir.join(binary);

        if src.exists() {
            std::fs::copy(&src, &dst)?;
            info!("Copied {} to {}", src.display(), dst.display());
        } else {
            warn!("Binary not found: {}", src.display());
        }
    }

    Ok(())
}

fn install_service(install_dir: &PathBuf) -> CoreResult<()> {
    let exe_path = install_dir.join("gaming-performance-service.exe");
    use gaming_performance_service::ServiceManager;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.install()
}

fn uninstall_service() -> CoreResult<()> {
    let install_dir = get_install_dir()?;
    let exe_path = install_dir.join("gaming-performance-service.exe");
    use gaming_performance_service::ServiceManager;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.uninstall()
}

fn start_service() -> CoreResult<()> {
    let install_dir = get_install_dir()?;
    let exe_path = install_dir.join("gaming-performance-service.exe");
    use gaming_performance_service::ServiceManager;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.start()
}

fn stop_service() -> CoreResult<()> {
    let install_dir = get_install_dir()?;
    let exe_path = install_dir.join("gaming-performance-service.exe");
    use gaming_performance_service::ServiceManager;
    let manager = ServiceManager::new(
        "GamingPerformanceService".to_string(),
        "Gaming Performance Service".to_string(),
        "Background gaming optimization service".to_string(),
        exe_path,
    );
    manager.stop()
}

fn configure_agent_startup(install_dir: &PathBuf) -> CoreResult<()> {
    // Add agent to user startup (Run key in registry)
    use windows::Win32::System::Registry::{
        RegCreateKeyExW, RegSetValueExW, HKEY_CURRENT_USER, KEY_WRITE, REG_SZ,
    };
    use windows::Win32::Foundation::HKEY;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    let agent_path = install_dir.join("gaming-performance-agent.exe");
    let path_wide: Vec<u16> = OsStr::new(&agent_path.to_string_lossy())
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let mut key: HKEY = HKEY::default();
        let subkey = OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Run")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();

        let result = RegCreateKeyExW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey.as_ptr()),
            0,
            None,
            0,
            KEY_WRITE,
            None,
            &mut key,
            None,
        );

        result.map_err(|e| gaming_performance_core::CoreError::internal(format!("RegCreateKeyExW failed: {e}")))?;

        let value_name = OsStr::new("GamingPerformanceAgent")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();

        let result = RegSetValueExW(
            key,
            windows::core::PCWSTR(value_name.as_ptr()),
            0,
            REG_SZ,
            Some(path_wide.as_ptr() as *const u8),
            (path_wide.len() * 2) as u32,
        );

        let _ = windows::Win32::System::Registry::RegCloseKey(key);

        result.map_err(|e| gaming_performance_core::CoreError::internal(format!("RegSetValueExW failed: {e}")))?;
    }

    info!("Agent startup configured");
    Ok(())
}

fn remove_agent_startup() -> CoreResult<()> {
    use windows::Win32::System::Registry::{
        RegDeleteKeyValueW, HKEY_CURRENT_USER, KEY_WRITE,
    };
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    unsafe {
        let subkey = OsStr::new(r"Software\Microsoft\Windows\CurrentVersion\Run")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();

        let value_name = OsStr::new("GamingPerformanceAgent")
            .encode_wide()
            .chain(Some(0))
            .collect::<Vec<u16>>();

        let _ = RegDeleteKeyValueW(
            HKEY_CURRENT_USER,
            windows::core::PCWSTR(subkey.as_ptr()),
            windows::core::PCWSTR(value_name.as_ptr()),
        );
    }

    info!("Agent startup removed");
    Ok(())
}

fn create_default_config(install_dir: &PathBuf) -> CoreResult<()> {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("GamingPerformance");

    std::fs::create_dir_all(&config_dir)?;

    let config_path = config_dir.join("config.toml");

    if !config_path.exists() {
        let default_config = include_str!("../../crates/config/default_config.toml");
        std::fs::write(&config_path, default_config)?;
        info!("Created default config at: {}", config_path.display());
    }

    Ok(())
}

fn backup_config(install_dir: &PathBuf) -> CoreResult<()> {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("GamingPerformance");

    let config_path = config_dir.join("config.toml");
    let backup_path = config_dir.join("config.toml.backup");

    if config_path.exists() {
        std::fs::copy(&config_path, &backup_path)?;
        info!("Backed up config to: {}", backup_path.display());
    }

    Ok(())
}

fn restore_config(install_dir: &PathBuf) -> CoreResult<()> {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("GamingPerformance");

    let config_path = config_dir.join("config.toml");
    let backup_path = config_dir.join("config.toml.backup");

    if backup_path.exists() {
        std::fs::copy(&backup_path, &config_path)?;
        info!("Restored config from: {}", backup_path.display());
    }

    Ok(())
}

fn print_help() {
    println!("Gaming Performance Installer");
    println!();
    println!("Usage: gaming-performance-installer <COMMAND>");
    println!();
    println!("Commands:");
    println!("  install    Install Gaming Performance");
    println!("  uninstall  Uninstall Gaming Performance");
    println!("  upgrade    Upgrade Gaming Performance");
    println!("  status     Show installation status");
    println!();
    println!("This installer sets up the Windows Service and configures");
    println!("the user-session agent to start automatically on login.");
}