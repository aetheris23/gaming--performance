# Gaming Performance

![Version](https://img.shields.io/badge/version-1.1.0-blue)
![Platform](https://img.shields.io/badge/platform-Windows%2010%2F11-lightgrey)
![PowerShell](https://img.shields.io/badge/PowerShell-5.1%2B-blue)
![License](https://img.shields.io/badge/license-MIT-green)

> **Install Once. Run Silently. Optimize Automatically. Play Normally.**

A lightweight, automatic Windows gaming optimizer built entirely with PowerShell. Runs silently in the background, detects running games, and applies safe system optimizations without requiring any manual configuration.

## Features

### Core Capabilities
- **Automatic Game Detection** - Detects games from Steam, Epic Games, Riot, Battle.net, Origin, Uplay, GOG, Xbox, and all major emulators (PCSX2, RPCS3, Dolphin, PPSSPP, RetroArch, LDPlayer, BlueStacks, etc.)
- **Universal Pre-Game Optimization** - Applies 8 system-level optimizations automatically when any game launcher or game process is detected (before the game starts)
- **Zero-Interference Gaming Mode** - During gameplay, optimizer becomes completely dormant to maintain anti-cheat compatibility
- **System Monitoring** - Real-time CPU, RAM, and GPU monitoring (where supported) in Idle Mode
- **Adaptive Resource Management** - Adjusts behavior based on system load
- **Background Operation** - Runs automatically at Windows startup via Task Scheduler
- **Logging & Recovery** - Comprehensive logging with automatic error recovery

### Pre-Game Optimizations (Applied Before Game Launch)
When any game launcher (Steam, Epic, Riot Client, LDPlayer, etc.) or game process is detected, the optimizer automatically applies:
1. **Standby Memory Cleanup** - Frees cached RAM for integrated GPU (Intel HD/UHD) via `EmptyWorkingSet` API
2. **High Performance Power Plan** - Switches to Ultimate/High Performance power plan (prevents CPU downclocking)
3. **Windows Game Mode** - Enables system-level game prioritization
4. **Disable Xbox Game Bar** - Removes overlay resource overhead
5. **Disable Game DVR** - Stops background recording (saves VRAM/RAM)
6. **Reduce Background Apps** - Lowers priority of safe processes (Discord, Chrome, Spotify, etc.)
7. **Foreground Priority Boost** - Sets `Win32PrioritySeparation=26` for immediate foreground focus
8. **GPU Scheduling (HwSchMode)** - Enables hardware-accelerated GPU scheduling (reduces latency)

All optimizations are **reverted automatically** when the game closes.

### Design Principles
- **No GUI** - Completely headless, runs silently
- **No Manual Config** - Works out of the box
- **Safety First** - Never terminates critical Windows processes
- **Lightweight** - Targets <1% CPU and <80MB RAM in idle mode
- **Pure PowerShell** - No external dependencies, no compiled code
- **Anti-Cheat Compatible** — Zero system queries during gaming (Vanguard, EAC, BattlEye safe)

## Anti-Cheat Compatibility

Gaming Performance is designed to work **alongside** kernel-level anti-cheat systems:

| Anti-Cheat | Game Examples | Compatibility |
|------------|---------------|---------------|
| **Vanguard** | Valorant, League of Legends | ✅ Zero WMI/counter queries during gaming |
| **Easy Anti-Cheat** | Apex Legends, Fortnite, Elden Ring | ✅ No process enumeration during gaming |
| **BattlEye** | PUBG, Rainbow Six Siege, Destiny 2 | ✅ No performance counter access |
| **Ricochet** | Call of Duty: Warzone | ✅ No system metric collection |
| **PunkBuster** | Battlefield series | ✅ No suspicious API calls |

**How it works:** During Gaming Mode, the app performs **exactly one operation** every loop iteration: `Get-Process -Id $gamePID` — a lightweight, targeted check that returns immediately. No WMI (`Get-CimInstance`), no performance counters (`Get-Counter`), no full process enumeration (`Get-Process` without arguments), no GC, no string allocations.

All pre-game optimizations run **before the game process exists**, making them completely invisible to anti-cheat systems.

If you experience issues with a specific anti-cheat, please report it with the game name and error code.

## Supported Games & Platforms

The optimizer automatically detects and optimizes for:

| Category | Examples |
|----------|----------|
| **PC Launchers** | Steam, Epic Games, Riot Client, Battle.net, Origin, Uplay, GOG Galaxy, Xbox App |
| **Popular Games** | Valorant, CS2, Apex Legends, Fortnite, League of Legends, Dota 2, etc. |
| **PS2/Console Emulators** | PCSX2, RPCS3 (PS3), Dolphin (Wii/GC), PPSSPP (PSP), RetroArch, Citra (3DS), Ryujinx/Yuzu (Switch) |
| **Android Emulators** | LDPlayer, BlueStacks, Nox, MuMu, Genymotion, MEmu |
| **Virtualization** | VirtualBox, VMware, QEMU |

## Requirements

- Windows 10 / Windows 11 (64-bit)
- PowerShell 5.1 or PowerShell 7.x
- Administrator rights for installation

## Installation

### Option 1: ZIP Package (Recommended)
1. Download the latest `GamingPerformance-1.1.0-windows-x64.zip` from [Releases](https://github.com/aetheris23/gaming--performance/releases)
2. Extract the ZIP to a folder (e.g., `C:\GamingPerformance`)
3. Run as Administrator:
   ```powershell
   PowerShell -ExecutionPolicy Bypass -File ".\scripts\install.ps1"
   ```

### Option 2: EXE Installer (Windows only)
The EXE installer (`GamingPerformance-1.1.0-windows-x64-setup.exe`) is **not** provided in Releases because it requires Windows to build (Inno Setup is Windows-only).

To create the EXE installer yourself:
1. Clone this repository on a Windows machine
2. Install [Inno Setup 7](https://jrsoftware.org/isdl.php)
3. Run the build script:
   ```powershell
   .\scripts\build.ps1
   ```
4. Find the installer at `dist\GamingPerformance-1.1.0-windows-x64-setup.exe`

## Usage

After installation, Gaming Performance runs automatically:

1. **Windows Starts** → Application launches silently
2. **Game Launcher Detected** (Steam, Epic, LDPlayer, etc.) → Pre-game optimizations applied
3. **Game Launches** → Gaming Mode activates (zero interference)
4. **Game Closed** → Post-game cleanup restores settings, returns to Idle Mode

### Manual Commands
```powershell
# Run manually (for testing)
GamingPerformance.ps1 run

# Check status
GamingPerformance.ps1 status

# Uninstall
GamingPerformance.ps1 uninstall
```

## How It Works

### Game Detection
Monitors Windows processes and identifies games by:
- Known process names (50+ launchers, games, emulators)
- Memory usage thresholds
- Window title analysis
- Visible window detection

### Pre-Game Optimization Phase
When a game launcher or game process is detected:
1. Triggered **once** per session (not on every check)
2. Applies all 8 system-level optimizations
3. Stores original settings for restoration
4. Completes before game executable starts

### Gaming Mode — Zero Interference
When a game is running:
- **Zero system queries** — No WMI, no performance counters, no process enumeration
- **Zero active operations** — No memory cleanup, no GC, no adaptive management
- **Single lightweight check** — Only verifies the game process PID is still alive
- **No monitoring** — CPU/RAM/GPU metrics collection fully suspended
- **Never** changes process priorities, CPU affinity, or terminates processes

### Post-Game Cleanup
When game closes:
- Restores original power plan
- Restores Game Mode, Game Bar, DVR, GPU scheduling states
- Returns to Idle Mode

### Idle Mode
When no games are running:
- Minimal monitoring (30-120 second intervals)
- Safe memory cleanup (own process only, every 5 minutes)
- Health checks and recovery (every 60 seconds)

## Configuration

Default configuration is in `config/default.json`. User overrides are stored in `%APPDATA%\GamingPerformance\config.json`.

### Key Settings (v1.1.0 defaults)
```json
{
  "gameDetection": {
    "checkIntervalSeconds": 30,
    "idleCheckIntervalSeconds": 30,
    "knownGameProcesses": ["steam.exe", "epicgameslauncher.exe", "riotclientservices.exe", "valorant.exe", "pcsx2.exe", "ldplayer.exe", "bluestacks.exe", "..."],
    "preGameOptimization": {
      "enabled": true,
      "triggerOnGameLauncher": true,
      "triggerOnGameProcess": true,
      "aggressiveMemoryCleanup": true,
      "enableGameMode": true,
      "setHighPerformancePowerPlan": true,
      "disableGameBar": true,
      "disableDVR": true,
      "cleanStandbyMemory": true
    }
  },
  "optimization": {
    "preGameOptimization": {
      "enabled": true,
      "cleanupStandbyMemory": true,
      "setHighPerformancePowerPlan": true,
      "enableWindowsGameMode": true,
      "disableGameBar": true,
      "disableDVR": true,
      "reduceBackgroundApps": true,
      "prioritizeForegroundApps": true,
      "applyGpuScheduling": true
    }
  }
}
```

## Building from Source

```powershell
# Run build script (requires Inno Setup for EXE installer)
.\scripts\build.ps1
```

Outputs to `dist/`:
- `GamingPerformance-1.1.0-windows-x64.zip`
- `GamingPerformance-1.1.0-windows-x64-setup.exe` (if Inno Setup installed)

## Project Structure

```
gaming-performance/
├── GamingPerformance.ps1      # Main entry point
├── README.md
├── LICENSE
├── AGENTS.md
├── PRD.md
├── SKILLS.md
├── config/
│   └── default.json           # Default configuration (v1.1.0)
├── installer/
│   └── setup.iss              # Inno Setup script (v1.1.0)
├── scripts/
│   ├── install.ps1            # Installation script
│   ├── uninstall.ps1          # Uninstallation script
│   └── build.ps1              # Build script
└── src/
    ├── Core/
    │   └── Core.psm1          # Core engine + pre-game callback
    ├── Config/
    │   └── Config.psm1        # Configuration management
    ├── GameDetection/
    │   └── GameDetection.psm1 # Universal game/launcher detection
    ├── Logging/
    │   └── Logger.psm1        # Logging system
    ├── Monitoring/
    │   └── SystemMonitor.psm1 # System metrics (passive in gaming)
    └── Optimization/
        └── Optimizer.psm1     # 8 pre-game optimizations + post-game restore
```

## Safety & Security

Gaming Performance **never**:
- Injects DLLs or modifies game memory
- Terminates critical Windows processes
- Changes process priorities or CPU affinity of game processes
- Modifies registry aggressively (only documented Windows settings)
- Downloads additional executables
- Requires kernel drivers
- Bypasses anti-cheat systems

All optimizations use standard Windows APIs and registry keys documented by Microsoft.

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

The uninstaller:
- Stops the running optimizer
- Removes the startup task
- Deletes installation files
- Optionally removes configuration and logs (`%APPDATA%\GamingPerformance`)

## Contributing

1. Fork the repository
2. Create a feature branch
3. Follow the existing code style
4. Submit a pull request

## License

MIT License - see [LICENSE](LICENSE) for details.

## Disclaimer

This software is provided "as is" without warranty. While designed to be safe, use at your own risk. The authors are not responsible for any system instability or data loss.

---

**Core Principle:** Install Once. Run Silently. Optimize Automatically. Play Normally.