# Gaming Performance

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey)
![PowerShell](https://img.shields.io/badge/PowerShell-5.1%2B-blue)
![License](https://img.shields.io/badge/license-MIT-green)

> **Install Once. Run Silently. Optimize Automatically. Play Normally.**

A lightweight, automatic Windows gaming optimizer built entirely with PowerShell. Runs silently in the background, detects running games, and applies safe system optimizations without requiring any manual configuration.

## Features

### Core Capabilities
- **Automatic Game Detection** - Detects games from Steam, Epic Games, Riot, Microsoft Store, emulators, and more
- **System Monitoring** - Real-time CPU, RAM, and GPU monitoring (where supported)
- **Safe Optimization** - Reduces background activity without terminating critical processes
- **Adaptive Resource Management** - Adjusts behavior based on system load
- **Background Operation** - Runs automatically at Windows startup via Task Scheduler
- **Logging & Recovery** - Comprehensive logging with automatic error recovery

### Design Principles
- **No GUI** - Completely headless, runs silently
- **No Manual Config** - Works out of the box
- **Safety First** - Never terminates critical Windows processes
- **Lightweight** - Targets <1% CPU and <80MB RAM in idle mode
- **Pure PowerShell** - No external dependencies, no compiled code

## Requirements

- Windows 10 / Windows 11 (64-bit)
- PowerShell 5.1 or PowerShell 7.x
- Administrator rights for installation

## Installation

### Option 1: ZIP Package (Recommended)
1. Download the latest `GamingPerformance-{version}-windows-x64.zip` from [Releases](https://github.com/gaming-performance/gaming-performance/releases)
2. Extract the ZIP to a folder (e.g., `C:\GamingPerformance`)
3. Run as Administrator:
   ```powershell
   PowerShell -ExecutionPolicy Bypass -File ".\scripts\install.ps1"
   ```

### Option 2: EXE Installer (Windows only)
The EXE installer (`GamingPerformance-Setup.exe`) is **not** provided in Releases because it requires Windows to build (Inno Setup is Windows-only).

To create the EXE installer yourself:
1. Clone this repository on a Windows machine
2. Install [Inno Setup 7](https://jrsoftware.org/isdl.php)
3. Run the build script:
   ```powershell
   .\scripts\build.ps1
   ```
4. Find the installer at `dist\GamingPerformance-{version}-windows-x64-setup.exe`

## Usage

After installation, Gaming Performance runs automatically:

1. **Windows Starts** → Application launches silently
2. **Game Detected** → Gaming Mode activates
3. **Optimizations Applied** → Background activity reduced
4. **Game Closed** → Returns to Idle Mode

### Manual Commands
```powershell
# Run manually (for testing)
GamingPerformance.ps1 run

# Run self-tests
GamingPerformance.ps1 test

# Check status
GamingPerformance.ps1 status

# Uninstall
GamingPerformance.ps1 uninstall
```

## How It Works

### Game Detection
Monitors Windows processes and identifies games by:
- Known process names (Steam, Epic, Riot, etc.)
- Memory usage thresholds
- Window title analysis
- Visible window detection

### Gaming Mode — Passive Monitoring Only
When a game is detected, the optimizer enters **Gaming Mode** and becomes completely passive:

- **No active optimizations** — No memory cleanup, no process management, no notifications suppression
- **Reduced monitoring frequency** — CPU: 10s, RAM: 30s, GPU: disabled (configurable)
- **No adaptive management** — No CPU/RAM/GPU threshold reactions during gaming
- **No health checks** — No garbage collection or recovery operations
- **Never** changes process priorities, CPU affinity, or terminates processes

**Why passive?** Even "safe" operations like `GC.Collect()` can cause:
- Frame drops/stutters (GC pauses)
- Audio crackling or low volume (audio buffer interference)
- Network jitter/packet loss (momentary CPU contention)
- Input lag

The optimizer's only job during gaming is to **watch** — not to **act**.

### Idle Mode
When no games are running:
- Minimal monitoring (30-120 second intervals)
- Safe memory cleanup (own process only, every 5 minutes)
- No gaming optimizations
- Health checks and recovery (every 60 seconds)

### Idle Mode
When no games are running:
- Minimal monitoring (30-120 second intervals)
- No gaming optimizations
- Automatic resource cleanup

## Configuration

Default configuration is in `config/default.json`. User overrides are stored in `%APPDATA%\GamingPerformance\config.json`.

Key settings (current defaults):
```json
{
  "gameDetection": {
    "checkIntervalSeconds": 30,
    "idleCheckIntervalSeconds": 30,
    "knownGameProcesses": ["steam.exe", "epicgameslauncher.exe", ...]
  },
  "monitoring": {
    "cpuCheckIntervalSeconds": 10,
    "ramCheckIntervalSeconds": 30,
    "gpuCheckIntervalSeconds": 60,
    "enableGpuMonitoring": false
  },
  "optimization": {
    "gamingMode": {
      "suppressNotifications": false
    }
  }
}
```

**Note:** All optimization functions are no-ops during Gaming Mode. Configuration options for gaming optimizations are kept for future use but currently have no effect.

## Building from Source

```powershell
# Run build script (requires Inno Setup for EXE installer)
.\scripts\build.ps1
```

Outputs to `dist/`:
- `GamingPerformance-{version}-windows-x64.zip`
- `GamingPerformance-{version}-windows-x64-setup.exe` (if Inno Setup installed)

## Testing

```powershell
# Run all tests
GamingPerformance.ps1 test

# Run with Pester directly
Invoke-Pester .\tests\ -Verbose
```

## Project Structure

```
gaming-performance/
├── GamingPerformance.ps1      # Main entry point
├── README.md
├── LICENSE
├── config/
│   └── default.json           # Default configuration
├── src/
│   ├── Core/
│   │   └── Core.psm1          # Core engine
│   ├── Config/
│   │   └── Config.psm1        # Configuration management
│   ├── GameDetection/
│   │   └── GameDetection.psm1 # Game detection logic
│   ├── Logging/
│   │   └── Logger.psm1        # Logging system
│   ├── Monitoring/
│   │   └── SystemMonitor.psm1 # System metrics
│   └── Optimization/
│       └── Optimizer.psm1     # Safe optimizations
├── installer/
│   └── setup.iss              # Inno Setup script
├── scripts/
│   ├── install.ps1            # Installation script
│   ├── uninstall.ps1          # Uninstallation script
│   └── build.ps1              # Build script
└── tests/
    ├── Core.Tests.ps1
    ├── GameDetection.Tests.ps1
    ├── Monitoring.Tests.ps1
    └── Optimization.Tests.ps1
```

## Safety & Security

Gaming Performance **never**:
- Injects DLLs or modifies game memory
- Terminates critical Windows processes
- Changes process priorities or CPU affinity
- Modifies registry aggressively
- Downloads additional executables
- Requires kernel drivers
- Bypasses anti-cheat systems

## Performance Targets (Idle Mode)

| Metric | Target |
|--------|--------|
| CPU Usage | ≤1% average |
| RAM Usage | ≤80 MB |
| GPU Usage | Near 0% |
| Background Activity | Minimal |

Measured on: Intel Core i3-7020U, Intel HD Graphics 620, 16GB RAM, Windows 10/11 64-bit

## Uninstallation

Run as Administrator:
```powershell
GamingPerformance.ps1 uninstall
```

Or use Windows "Add or Remove Programs".

## Contributing

1. Fork the repository
2. Create a feature branch
3. Follow the existing code style
4. Add tests for new functionality
5. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) for details.

## Disclaimer

This software is provided "as is" without warranty. While designed to be safe, use at your own risk. The authors are not responsible for any system instability or data loss.

---

**Core Principle:** Install Once. Run Silently. Optimize Automatically. Play Normally.