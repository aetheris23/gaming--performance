//! Windows Service implementation using windows-service crate.

use std::ffi::OsString;
use std::sync::Arc;
use tokio::sync::RwLock;
use windows_service::service::{
    ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus, ServiceType,
};
use windows_service::service_control_handler::{self, ServiceControlHandlerResult};
use windows_service::service_dispatcher;
use tracing::{error, info, warn};

use gaming_performance_core::{CoreError, CoreResult};
use crate::ServiceState;

/// Service name.
const SERVICE_NAME: &str = "GamingPerformanceService";

/// Run the Windows Service.
pub fn run_windows_service() -> CoreResult<()> {
    service_dispatcher::start(SERVICE_NAME, service_main)
        .map_err(|e| CoreError::internal(format!("Service dispatcher failed: {e}")))?;
    Ok(())
}

/// Service main function.
fn service_main(arguments: Vec<OsString>) {
    if let Err(e) = run_service_inner(arguments) {
        error!("Service failed: {}", e);
    }
}

/// Inner service logic.
fn run_service_inner(_arguments: Vec<OsString>) -> CoreResult<()> {
    // Create a runtime for async operations
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| CoreError::internal(format!("Failed to create runtime: {e}")))?;

    // Shared service state
    let state = Arc::new(RwLock::new(None::<ServiceState>));
    let state_clone = state.clone();

    // Define service control handler
    let control_handler = move |control_event| -> ServiceControlHandlerResult {
        let state = state_clone.clone();
        match control_event {
            ServiceControl::Stop => {
                info!("Service stop requested");
                runtime.block_on(async {
                    if let Some(mut s) = state.write().await.take() {
                        s.request_shutdown();
                    }
                });
                ServiceControlHandlerResult::NoError
            }
            ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
            ServiceControl::Shutdown => {
                info!("System shutdown requested");
                runtime.block_on(async {
                    if let Some(mut s) = state.write().await.take() {
                        s.request_shutdown();
                    }
                });
                ServiceControlHandlerResult::NoError
            }
            _ => ServiceControlHandlerResult::NotImplemented,
        }
    };

    // Register control handler
    let status_handle = service_control_handler::register(SERVICE_NAME, control_handler)
        .map_err(|e| CoreError::internal(format!("Failed to register control handler: {e}")))?;

    // Update status to running
    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: std::time::Duration::from_secs(0),
        process_id: None,
    }).map_err(|e| CoreError::internal(format!("Failed to set service status: {e}")))?;

    info!("Service running");

    // Run the async service
    runtime.block_on(async {
        // Initialize service state
        let mut service_state = ServiceState::new().await?;
        *state.write().await = Some(service_state);

        // Run the main service loop
        crate::run_service().await
    })?;

    // Update status to stopped
    status_handle.set_service_status(ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: std::time::Duration::from_secs(0),
        process_id: None,
    }).map_err(|e| CoreError::internal(format!("Failed to set final service status: {e}")))?;

    info!("Service stopped");
    Ok(())
}

/// Install the service.
pub fn install_service() -> CoreResult<()> {
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
    use windows_service::service::{ServiceInfo, ServiceStartType, ServiceErrorControl, ServiceAccess};

    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)
        .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

    let exe_path = std::env::current_exe()
        .map_err(|e| CoreError::internal(format!("Failed to get executable path: {e}")))?;

    let service_info = ServiceInfo {
        name: OsString::from(SERVICE_NAME),
        display_name: OsString::from("Gaming Performance Service"),
        service_type: ServiceType::OWN_PROCESS,
        start_type: ServiceStartType::AutoStart,
        error_control: ServiceErrorControl::Normal,
        executable_path: exe_path,
        launch_arguments: vec![],
        dependencies: vec![],
        account_name: None, // LocalSystem
        account_password: None,
    };

    manager.create_service(&service_info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START)
        .map_err(|e| CoreError::internal(format!("Failed to create service: {e}")))?;

    info!("Service installed successfully");
    Ok(())
}

/// Uninstall the service.
pub fn uninstall_service() -> CoreResult<()> {
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
    use windows_service::service::ServiceAccess;

    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

    let service = manager.open_service(SERVICE_NAME, ServiceAccess::DELETE | ServiceAccess::STOP)
        .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

    service.delete()
        .map_err(|e| CoreError::internal(format!("Failed to delete service: {e}")))?;

    info!("Service uninstalled successfully");
    Ok(())
}

/// Start the service.
pub fn start_service() -> CoreResult<()> {
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
    use windows_service::service::ServiceAccess;

    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

    let service = manager.open_service(SERVICE_NAME, ServiceAccess::START)
        .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

    service.start(&[] as &[&OsString])
        .map_err(|e| CoreError::internal(format!("Failed to start service: {e}")))?;

    info!("Service started successfully");
    Ok(())
}

/// Stop the service.
pub fn stop_service() -> CoreResult<()> {
    use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
    use windows_service::service::{ServiceAccess, ServiceControl};

    let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
        .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

    let service = manager.open_service(SERVICE_NAME, ServiceAccess::STOP | ServiceAccess::QUERY_STATUS)
        .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

    service.stop()
        .map_err(|e| CoreError::internal(format!("Failed to stop service: {e}")))?;

    info!("Service stopped successfully");
    Ok(())
}