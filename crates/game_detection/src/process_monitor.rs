//! Process monitoring for game detection.

use std::collections::HashMap;
use sysinfo::{System, SystemExt, ProcessExt, PidExt, ProcessRefreshKind, ProcessesToUpdate};
use tokio::sync::RwLock;
use tracing::{debug, warn};

use gaming_performance_core::{CoreError, CoreResult, types::GameProcessId};
use super::ProcessCandidate;

/// Process monitor for detecting game processes.
pub struct ProcessMonitor {
    system: RwLock<System>,
    known_processes: RwLock<HashMap<u32, ProcessCandidate>>,
}

impl ProcessMonitor {
    /// Create a new process monitor.
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_processes(ProcessesToUpdate::All, true);
        Self {
            system: RwLock::new(system),
            known_processes: RwLock::new(HashMap::new()),
        }
    }

    /// Refresh process list.
    pub async fn refresh(&self) -> CoreResult<()> {
        let mut system = self.system.write().await;
        system.refresh_processes(ProcessesToUpdate::All, true);
        Ok(())
    }

    /// Get candidate processes that might be games.
    pub async fn get_game_candidates(&self) -> CoreResult<Vec<ProcessCandidate>> {
        let system = self.system.read().await;
        let mut candidates = Vec::new();

        for (pid, process) in system.processes() {
            let name = process.name().to_string();
            let exe_path = process.exe().map(|p| p.to_path_buf());

            // Filter: skip system processes
            if self.is_system_process(&name) {
                continue;
            }

            // Filter: skip processes without windows (will be checked later)
            // But include high CPU processes
            let cpu_usage = process.cpu_usage();
            let memory_mb = process.memory() / 1024 / 1024;

            if cpu_usage < 0.1 && memory_mb < 50 {
                continue;
            }

            candidates.push(ProcessCandidate {
                process_id: GameProcessId(pid.as_u32()),
                process_name: name,
                executable_path: exe_path,
                cpu_usage,
                memory_mb,
            });
        }

        // Sort by CPU usage descending
        candidates.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));

        debug!("Found {} game candidates", candidates.len());
        Ok(candidates)
    }

    /// Get a specific process by PID.
    pub async fn get_process(&self, pid: GameProcessId) -> CoreResult<Option<ProcessCandidate>> {
        let system = self.system.read().await;
        if let Some(process) = system.process(sysinfo::Pid::from_u32(pid.0)) {
            Ok(Some(ProcessCandidate {
                process_id: pid,
                process_name: process.name().to_string(),
                executable_path: process.exe().map(|p| p.to_path_buf()),
                cpu_usage: process.cpu_usage(),
                memory_mb: process.memory() / 1024 / 1024,
            }))
        } else {
            Ok(None)
        }
    }

    /// Check if a process is still running.
    pub async fn is_process_running(&self, pid: GameProcessId) -> bool {
        let system = self.system.read().await;
        system.process(sysinfo::Pid::from_u32(pid.0)).is_some()
    }

    /// Check if a process name is a system process.
    fn is_system_process(&self, name: &str) -> bool {
        let system_processes = [
            "System", "Registry", "smss.exe", "csrss.exe", "wininit.exe",
            "services.exe", "lsass.exe", "svchost.exe", "fontdrvhost.exe",
            "dwm.exe", "explorer.exe", "taskhostw.exe", "startmenuexperiencehost.exe",
            "searchapp.exe", "shellhost.exe", "runtimebroker.exe", "settingssynchost.exe",
            "conhost.exe", "audiodg.exe", "wmiprvse.exe", "dllhost.exe",
            "spoolsv.exe", "armsvc.exe", "nvcontainer.exe", "nvdisplay.container.exe",
            "rtk_aud_u64.exe", "hkcmd.exe", "igfxcuiservice.exe", "igfxem.exe",
            "igfxhk.exe", "igfxtray.exe", "intelgfxems.exe", "intel_gfx_update.exe",
        ];

        let name_lower = name.to_lowercase();
        system_processes.iter().any(|s| name_lower == s.to_lowercase())
    }
}

impl Default for ProcessMonitor {
    fn default() -> Self {
        Self::new()
    }
}