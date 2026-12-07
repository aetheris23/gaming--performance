//! Service manager for installation and control.

use std::path::PathBuf;
use tracing::{error, info};

use gaming_performance_core::{CoreError, CoreResult};

/// Service manager for handling installation, uninstallation, and control.
pub struct ServiceManager {
    service_name: String,
    display_name: String,
    description: String,
    executable_path: PathBuf,
}

impl ServiceManager {
    /// Create a new service manager.
    pub fn new(
        service_name: String,
        display_name: String,
        description: String,
        executable_path: PathBuf,
    ) -> Self {
        Self {
            service_name,
            display_name,
            description,
            executable_path,
        }
    }

    /// Install the service.
    pub fn install(&self) -> CoreResult<()> {
        info!("Installing service: {}", self.service_name);

        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::{ServiceInfo, ServiceStartType, ServiceErrorControl, ServiceAccess, ServiceType};

            let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT | ServiceManagerAccess::CREATE_SERVICE)
                .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

            let service_info = ServiceInfo {
                name: std::ffi::OsString::from(&self.service_name),
                display_name: std::ffi::OsString::from(&self.display_name),
                service_type: ServiceType::OWN_PROCESS,
                start_type: ServiceStartType::AutoStart,
                error_control: ServiceErrorControl::Normal,
                executable_path: self.executable_path.clone(),
                launch_arguments: vec![],
                dependencies: vec![],
                account_name: None,
                account_password: None,
            };

            manager.create_service(&service_info, ServiceAccess::CHANGE_CONFIG | ServiceAccess::START)
                .map_err(|e| CoreError::internal(format!("Failed to create service: {e}")))?;

            // Set description
            use windows::Win32::System::Services::ChangeServiceConfig2W;
            use windows::Win32::System::Services::SERVICE_CONFIG_DESCRIPTION;
            use windows::Win32::Foundation::CloseServiceHandle;
            use windows::Win32::System::Services::{OpenServiceW, OpenSCManagerW, SC_MANAGER_CONNECT, SERVICE_CHANGE_CONFIG};
            use std::ffi::OsStr;
            use std::os::windows::ffi::OsStrExt;

            unsafe {
                let scm = OpenSCManagerW(None, None, SC_MANAGER_CONNECT)?;
                let name_wide: Vec<u16> = OsStr::new(&self.service_name).encode_wide().chain(Some(0)).collect();
                let service = OpenServiceW(scm, name_wide.as_ptr(), SERVICE_CHANGE_CONFIG)?;

                let desc_wide: Vec<u16> = OsStr::new(&self.description).encode_wide().chain(Some(0)).collect();
                let mut desc = SERVICE_CONFIG_DESCRIPTION {
                    lpDescription: desc_wide.as_ptr() as *mut u16,
                };

                ChangeServiceConfig2W(service, SERVICE_CONFIG_DESCRIPTION, &mut desc as *mut _ as _)?;
                let _ = CloseServiceHandle(service);
                let _ = CloseServiceHandle(scm);
            }
        }

        info!("Service installed successfully");
        Ok(())
    }

    /// Uninstall the service.
    pub fn uninstall(&self) -> CoreResult<()> {
        info!("Uninstalling service: {}", self.service_name);

        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::ServiceAccess;

            let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
                .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

            let service = manager.open_service(&self.service_name, ServiceAccess::DELETE | ServiceAccess::STOP)
                .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

            service.delete()
                .map_err(|e| CoreError::internal(format!("Failed to delete service: {e}")))?;
        }

        info!("Service uninstalled successfully");
        Ok(())
    }

    /// Start the service.
    pub fn start(&self) -> CoreResult<()> {
        info!("Starting service: {}", self.service_name);

        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::ServiceAccess;

            let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
                .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

            let service = manager.open_service(&self.service_name, ServiceAccess::START)
                .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

            service.start(&[] as &[&std::ffi::OsString])
                .map_err(|e| CoreError::internal(format!("Failed to start service: {e}")))?;
        }

        info!("Service started successfully");
        Ok(())
    }

    /// Stop the service.
    pub fn stop(&self) -> CoreResult<()> {
        info!("Stopping service: {}", self.service_name);

        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::{ServiceAccess, ServiceControl};

            let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
                .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

            let service = manager.open_service(&self.service_name, ServiceAccess::STOP | ServiceAccess::QUERY_STATUS)
                .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

            service.stop()
                .map_err(|e| CoreError::internal(format!("Failed to stop service: {e}")))?;
        }

        info!("Service stopped successfully");
        Ok(())
    }

    /// Check if service is installed.
    pub fn is_installed(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::ServiceAccess;

            if let Ok(manager) = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT) {
                if let Ok(service) = manager.open_service(&self.service_name, ServiceAccess::QUERY_STATUS) {
                    return true;
                }
            }
        }
        false
    }

    /// Check if service is running.
    pub fn is_running(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::{ServiceAccess, ServiceState, ServiceStatus};

            if let Ok(manager) = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT) {
                if let Ok(service) = manager.open_service(&self.service_name, ServiceAccess::QUERY_STATUS) {
                    if let Ok(status) = service.query_status() {
                        return status.current_state == ServiceState::Running;
                    }
                }
            }
        }
        false
    }

    /// Get service status.
    pub fn get_status(&self) -> CoreResult<ServiceStatusInfo> {
        #[cfg(target_os = "windows")]
        {
            use windows_service::service_manager::{ServiceManager, ServiceManagerAccess};
            use windows_service::service::{ServiceAccess, ServiceState, ServiceStatus};

            let manager = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)
                .map_err(|e| CoreError::internal(format!("Failed to open service manager: {e}")))?;

            let service = manager.open_service(&self.service_name, ServiceAccess::QUERY_STATUS)
                .map_err(|e| CoreError::internal(format!("Failed to open service: {e}")))?;

            let status = service.query_status()
                .map_err(|e| CoreError::internal(format!("Failed to query status: {e}")))?;

            Ok(ServiceStatusInfo {
                installed: true,
                running: status.current_state == ServiceState::Running,
                state: format!("{:?}", status.current_state),
                process_id: status.process_id,
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            Ok(ServiceStatusInfo {
                installed: false,
                running: false,
                state: "N/A".to_string(),
                process_id: None,
            })
        }
    }
}

/// Service status information.
#[derive(Debug, Clone)]
pub struct ServiceStatusInfo {
    pub installed: bool,
    pub running: bool,
    pub state: String,
    pub process_id: Option<u32>,
}