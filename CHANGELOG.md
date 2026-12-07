# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure with modular crate architecture
- Core types, error handling, and utilities
- Configuration system with TOML support
- Logging system with tracing (JSON, file rotation)
- IPC communication via named pipes
- Hardware detection (CPU, GPU, memory)
- Resource manager with adaptive allocation
- Game detection (process monitoring, window enumeration)
- Capture backends (Windows Graphics Capture, DXGI Desktop Duplication)
- Graphics pipeline coordination
- Upscaling algorithms (FSR 1.0, Integer Scaling, Bilinear, Lanczos)
- Sharpening algorithms (CAS, FSR RCAS, Adaptive)
- Frame generation (optical flow, interpolation, frame pacing)
- Audio engine (voice clarity, footstep enhancement, noise reduction)
- Network engine (ping, packet loss, jitter, QoS)
- System optimizer (CPU, memory, GPU, thermal)
- Windows Service implementation
- User-session Agent implementation
- Inno Setup installer
- Build, package, and test scripts

### Changed
- N/A

### Deprecated
- N/A

### Removed
- N/A

### Fixed
- N/A

### Security
- Anti-cheat compatibility policy implemented
- No game memory access
- No code injection
- External capture APIs only

## [0.1.0] - 2024-XX-XX

### Added
- Initial release
- Basic project structure
- Core infrastructure

---

## Release Types

- **Major** - Breaking changes, major architecture changes
- **Minor** - New features, backwards compatible
- **Patch** - Bug fixes, small improvements

## Versioning

This project uses [Semantic Versioning](https://semver.org/).

Version format: `MAJOR.MINOR.PATCH`

- MAJOR: Incompatible API changes
- MINOR: Backwards-compatible functionality
- PATCH: Backwards-compatible bug fixes

## Support Policy

| Version | Status | Supported Until |
|---------|--------|-----------------|
| 0.x.x   | Alpha  | N/A             |
| 1.x.x   | Stable | 12 months       |