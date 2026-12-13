# Gaming Performance - Audit Report & Fix Plan

## Executive Summary

The current implementation has several critical issues causing the reported problems:
- **Lag/stuttering**: Aggressive memory cleanup (`EmptyWorkingSet` on ALL processes), full process enumeration every 30s, forced GC collections
- **Packet loss/network issues**: No network optimizations whatsoever
- **FPS drops on skill effects**: GC pauses during intense moments, monitoring overhead
- **Map rendering issues**: Memory pressure from standby cleanup, no GPU priority
- **FPS drops to 0 in 1v1**: Heavy operations during gaming mode transitions
- **High resource usage**: WMI/CIM queries, performance counters, process enumeration

---

## Critical Issues Found

### 1. GameDetection.psm1 - Heavy Process Enumeration (Lines 132-178)
**Problem**: `Get-Process` without arguments enumerates ALL processes every check interval (30s default). Creates hashtable for each process with WorkingSet64, CPU time, etc.

**Impact**: CPU spikes, memory allocations, GC pressure every 30s even in idle mode.

**Fix**: 
- Cache process list, only refresh on demand
- Use `Get-Process -Name` for known processes only
- Reduce check interval in idle mode (60-120s)
- Use lightweight PID-only checks during gaming

### 2. Optimizer.psm1 - Aggressive Standby Memory Cleanup (Lines 299-361)
**Problem**: `Invoke-StandbyMemoryCleanup` calls `EmptyWorkingSet` on EVERY process with >50MB working set (excluding critical list). This runs on every pre-game optimization trigger.

**Impact**: Causes massive stutters, audio glitches, input lag, network jitter. `EmptyWorkingSet` forces pages to disk - extremely disruptive.

**Fix**: 
- Remove entirely or make optional with warning
- Only trim OWN process working set (safe)
- Use `SetProcessWorkingSetSizeEx` with `WORKING_SET_OPERATION_TRIM` for current process only

### 3. Optimizer.psm1 - Process Priority Changes (Lines 591-622)
**Problem**: `Invoke-ReduceBackgroundApps` sets priority to `BelowNormal` for "safe" processes (Discord, Chrome, Spotify, etc.)

**Impact**: Can cause audio crackling (Discord), browser lag, input delays. Priority changes are visible to anti-cheat.

**Fix**: 
- Remove priority changes entirely
- Use Windows built-in "Game Mode" which handles this at scheduler level
- Focus on foreground boost via `Win32PrioritySeparation` only

### 4. SystemMonitor.psm1 - Expensive WMI/CIM Queries (Lines 190-295)
**Problem**: Uses `Get-CimInstance Win32_Processor`, `Win32_OperatingSystem`, `Win32_VideoController` and performance counters.

**Impact**: WMI queries are slow (100-500ms each), allocate memory, trigger GC.

**Fix**: 
- Use `Get-Counter` for CPU (lighter)
- Use `Get-Process` for own process memory only
- Disable GPU monitoring by default (already false in config)
- Cache results longer

### 5. Core.psm1 - Health Check GC (Lines 237-268)
**Problem**: `Invoke-HealthCheck` forces `[System.GC]::Collect()` when memory > 200MB.

**Impact**: GC.Collect() causes 10-50ms pauses - catastrophic for gaming.

**Fix**: 
- Remove forced GC entirely
- Let .NET GC handle it naturally
- Only log warning if memory grows unbounded

### 6. Missing Network Optimizations
**Problem**: No TCP/IP optimizations, no QoS, no Nagle's algorithm control, no buffer tuning.

**Impact**: Packet loss, high latency, jitter - exactly what user reports.

**Fix**: Add network optimization module with:
- Disable Nagle's algorithm (`TcpNoDelay`)
- Increase TCP buffer sizes
- Set QoS/DSCP for game traffic
- Optimize network adapter settings (interrupt moderation, RSS, etc.)

### 7. Missing CPU Affinity / Core Isolation
**Problem**: No CPU affinity management for game process.

**Impact**: Game threads bounce between E-cores and P-cores (hybrid CPUs), causing stutters.

**Fix**: 
- Detect hybrid topology (Intel 12th+ gen)
- Pin game to P-cores only
- Reserve 1-2 cores for system

### 8. Missing Timer Resolution Optimization
**Problem**: Default Windows timer resolution is 15.6ms.

**Impact**: Poor frame pacing, input latency.

**Fix**: Use `NtSetTimerResolution` or `timeBeginPeriod(1)` for 1ms resolution during gaming.

### 9. Incomplete Power Plan Configuration
**Problem**: Only switches to High Performance plan, doesn't configure:
- Processor performance core parking
- Min/max processor state
- PCIe ASPM
- USB selective suspend

**Fix**: Configure power plan settings via `powercfg /setacvalueindex`

### 10. GPU Priority Not Configured
**Problem**: No GPU scheduling priority for game process.

**Impact**: GPU contention with desktop composition (DWM), browser, etc.

**Fix**: Use `SetProcessDefaultCpuPriority` equivalent for GPU (Windows 10 2004+ GPU scheduling priority)

---

## Implementation Priority

### Phase 1: Critical Fixes (Immediate - fixes lag/stutter)
1. Remove `Invoke-StandbyMemoryCleanup` aggressive process trimming
2. Remove process priority changes in `Invoke-ReduceBackgroundApps`
3. Remove forced `GC.Collect()` calls
4. Lighten `GameDetection` - use targeted process checks
5. Lighten `SystemMonitor` - reduce WMI, increase intervals

### Phase 2: Performance Optimizations (Fixes FPS drops)
6. Add CPU affinity management for game process
7. Add timer resolution optimization (1ms)
8. Configure power plan processor settings
9. Add GPU priority for game process

### Phase 3: Network Fixes (Fixes packet loss)
10. Create NetworkOptimization module
11. TCP/IP stack tuning
12. Network adapter optimization
13. QoS/DSCP marking for game traffic

### Phase 4: Polish & Safety
14. Add configuration toggles for ALL optimizations
15. Better logging for debugging
16. Per-game profiles
17. Benchmark/validation mode

---

## File Changes Required

### Modified Files:
1. `src/GameDetection/GameDetection.psm1` - Lightweight detection
2. `src/Optimization/Optimizer.psm1` - Remove harmful ops, add affinity/timer/power
3. `src/Monitoring/SystemMonitor.psm1` - Reduce overhead
4. `src/Core/Core.psm1` - Remove GC, adjust intervals
5. `config/default.json` - New settings for new features

### New Files:
6. `src/Network/NetworkOptimizer.psm1` - Network optimizations
7. `src/Core/ProcessManager.psm1` - CPU affinity, timer resolution, GPU priority

### New Tests:
8. `tests/Performance.Tests.ps1` - Benchmark harness

---

## Configuration Additions (default.json)

```json
{
  "optimization": {
    "cpuManagement": {
      "enabled": true,
      "setProcessAffinity": true,
      "preferPerformanceCores": true,
      "reserveCoresForSystem": 1
    },
    "timerResolution": {
      "enabled": true,
      "targetResolutionMs": 1
    },
    "powerManagement": {
      "disableCoreParking": true,
      "minProcessorState": 100,
      "maxProcessorState": 100,
      "disablePcieAspm": true,
      "disableUsbSelectiveSuspend": true
    },
    "gpuPriority": {
      "enabled": true,
      "setHighPriority": true
    },
    "networkOptimization": {
      "enabled": true,
      "disableNagleAlgorithm": true,
      "increaseTcpBuffers": true,
      "optimizeNetworkAdapter": true,
      "setDscpForGaming": true
    }
  }
}
```

---

## Risk Assessment

| Change | Risk Level | Mitigation |
|--------|------------|------------|
| Remove standby cleanup | LOW | Only removes harmful code |
| Remove priority changes | LOW | Windows Game Mode handles it |
| Remove forced GC | LOW | .NET GC is self-tuning |
| Lighten game detection | LOW | Targeted checks are more reliable |
| CPU affinity | MEDIUM | Only on hybrid CPUs, fallback safe |
| Timer resolution | LOW | Standard gaming practice |
| Network optimization | MEDIUM | Registry-only, reversible |
| GPU priority | LOW | Windows API, safe |

---

## Verification Plan

1. Run self-test: `GamingPerformance.ps1 test -Verbose`
2. Measure idle CPU/RAM: Target <1% CPU, <80MB RAM
3. Measure gaming mode overhead: Target <0.1% CPU
4. Test with actual games (Valorant, CS2, etc.)
5. Verify anti-cheat compatibility (Vanguard, EAC, BattlEye)
6. Network latency/packet loss tests
7. Frame time consistency tests (1% lows, 0.1% lows)