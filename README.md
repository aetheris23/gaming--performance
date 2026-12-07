# Gaming Performance

**Universal Automatic Gaming Optimization System for Windows**

A headless, zero-configuration gaming optimization system that automatically detects games and applies performance optimizations without any user intervention.

## Features

- **Zero Configuration**: Install and forget - no GUI, no settings to tweak
- **Automatic Game Detection**: Detects games from Steam, Epic, Riot, Microsoft Store, emulators, and more
- **Graphics Optimization**:
  - Universal game capture (Windows Graphics Capture, DXGI)
  - Image upscaling (FSR 1.0, Integer Scaling, Bilinear, Lanczos)
  - Image sharpening (CAS, FSR RCAS, Adaptive)
  - Frame generation with optical flow
  - Frame pacing and stutter reduction
- **System Optimization**:
  - CPU monitoring and optimization
  - Memory management
  - GPU utilization monitoring
  - Thermal awareness and adaptive quality
- **Audio Enhancement**:
  - Voice clarity improvement
  - Footstep frequency enhancement
  - Noise reduction
- **Network Monitoring**:
  - Ping, packet loss, and jitter measurement
  - Windows QoS integration (optional)

## Architecture

```
Windows OS
    │
    ▼
GamingPerformanceService (Windows Service, Session 0)
    │
    ▼
GamingPerformanceAgent (User Session)
    │
    ├── Game Detection Engine
    ├── Graphics Engine
    │   ├── Capture (WGC/DXGI)
    │   ├── Upscaling (FSR 1.0/Integer/Bilinear/Lanczos)
    │   ├── Sharpening (CAS/RCAS/Adaptive)
    │   ├── Frame Generation (Optical Flow)
    │   └── Frame Pacing
    ├── Audio Engine
    │   ├── Voice Clarity
    │   ├── Footstep Enhancement
    │   └── Noise Reduction
    ├── Network Engine
    │   ├── Ping Monitoring
    │   ├── Packet Loss Detection
    │   └── Jitter Analysis
    └── System Optimizer
        ├── CPU Optimization
        ├── Memory Management
        ├── GPU Monitoring
        └── Thermal Awareness
```

## Requirements

- Windows 10 (1903+) or Windows 11 (64-bit)
- DirectX 11 compatible GPU
- 4 GB RAM minimum (8 GB recommended)
- Administrator privileges for installation

## Installation

### From Release

1. Download the latest `GamingPerformance-<version>-Setup.exe` from [Releases](https://github.com/gaming-performance/gaming-performance/releases)
2. Run the installer as Administrator
3. The service will start automatically
4. The agent will start on next user login

### From Source

```bash
# Clone the repository
git clone https://github.com/gaming-performance/gaming-performance.git
cd gaming-performance

# Build (requires Rust 1.75+)
.\scripts\build.ps1 -Configuration Release

# Create installer
.\scripts\package.ps1 -Version "1.0.0"

# Install
.\dist\GamingPerformance-1.0.0-Setup.exe
```

## Usage

After installation, Gaming Performance runs completely automatically:

1. **Windows starts** → Service starts in background
2. **User logs in** → Agent starts in user session
3. **User launches game** → Game detected automatically
4. **Optimizations applied** → Capture, upscaling, sharpening, etc. activated
5. **User closes game** → Optimizations stopped, resources released
6. **User logs out** → Agent stops, service continues

No manual configuration required. No GUI to open. No profiles to select.

## Anti-Cheat Compatibility

Gaming Performance follows strict anti-cheat compatibility guidelines:

- ❌ No game memory reading/writing
- ❌ No code injection
- ❌ No game execution modification
- ❌ No anti-cheat manipulation
- ✅ Uses only external, approved APIs (Windows Graphics Capture, DXGI)
- ✅ Gracefully disables features when conflicts detected
- ✅ Never claims guaranteed compatibility

See [SKILLS.md](SKILLS.md) for detailed anti-cheat compatibility policy.

## Hardware Support

| GPU Vendor | Capture | Upscaling | Sharpening | Frame Gen | Audio | Network |
|------------|---------|-----------|------------|-----------|-------|---------|
| Intel (Integrated) | ✅ | ✅ | ✅ | ⚠️ Limited | ✅ | ✅ |
| Intel (Arc) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| NVIDIA | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| AMD | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |

⚠️ Frame generation on integrated graphics may be limited by GPU compute capacity.

## Development

### Prerequisites

- Rust 1.75+ (stable)
- Windows 10/11 SDK
- Visual Studio 2022 with C++ workload (for windows-rs)
- Inno Setup 6 (for installer)

### Building

```bash
# Debug build
.\scripts\build.ps1 -Configuration Debug

# Release build with tests
.\scripts\build.ps1 -Configuration Release

# Run tests only
.\scripts\test.ps1 -TestType all

# Create distribution package
.\scripts\package.ps1 -Version "1.0.0"
```

### Project Structure

```
gaming-performance/
├── Cargo.toml                 # Workspace root
├── AGENTS.md                  # Agent instructions
├── SKILLS.md                  # Anti-cheat policy
├── PRD.md                     # Product requirements
├── README.md                  # This file
├── LICENSE                    # MIT License
├── CHANGELOG.md               # Version history
├── crates/
│   ├── core/                  # Shared types, errors, utils
│   ├── logging/               # Tracing-based logging
│   ├── config/                # TOML configuration
│   ├── ipc/                   # Named pipe communication
│   ├── hardware_detection/    # CPU/GPU/Memory detection
│   ├── resource_manager/      # Adaptive resource allocation
│   ├── game_detection/        # Process/window monitoring
│   ├── capture/               # WGC/DXGI capture backends
│   ├── graphics/              # Graphics pipeline coordination
│   ├── upscaling/             # FSR 1.0, Integer, Bilinear, Lanczos
│   ├── sharpening/            # CAS, RCAS, Adaptive
│   ├── frame_generation/      # Optical flow, interpolation, pacing
│   ├── audio/                 # Voice, footsteps, noise reduction
│   ├── network/               # Ping, packet loss, jitter, QoS
│   ├── system_optimizer/      # CPU, memory, GPU, thermal
│   ├── service/               # Windows Service
│   └── agent/                 # User-session agent
├── installer/                 # Inno Setup installer
├── scripts/                   # Build/package/test scripts
├── shaders/                   # HLSL shaders
└── tests/                     # Integration/compatibility tests
```

## Configuration

Configuration is stored in `%LOCALAPPDATA%\GamingPerformance\config.toml` and supports:

- Service/agent behavior
- Capture backend selection
- Upscaling algorithm and quality
- Sharpening intensity
- Frame generation parameters
- Audio processing settings
- Network monitoring intervals
- System optimizer thresholds
- Logging level and output

## Logging

Logs are written to `%LOCALAPPDATA%\GamingPerformance\logs\` in JSON format with daily rotation.

## Uninstallation

Run the uninstaller from:
- Start Menu → Gaming Performance → Uninstall
- Windows Settings → Apps → Gaming Performance → Uninstall
- Re-run the installer and select "Uninstall"

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `.\scripts\test.ps1`
5. Submit a pull request

## Security

For security issues, please email security@gaming-performance.example.com instead of opening a public issue.

## Disclaimer

Gaming Performance is not affiliated with any game publisher, anti-cheat vendor, or hardware manufacturer. Use at your own risk. The authors are not responsible for any bans, hardware damage, or data loss resulting from use of this software.