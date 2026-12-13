# Optimizer.psm1 - System Optimization Module
# Performs safe system optimizations for gaming

<#
.SYNOPSIS
    System optimization module for Gaming Performance.

.DESCRIPTION
    Applies safe optimizations when games are running, including
    background process management, memory cleanup, and adaptive
    resource management based on system conditions.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:configModule = $null
$script:loggerModule = $null
$script:monitoringModule = $null
$script:inGamingMode = $false
$script:currentGameProcess = $null
$script:notificationsSuppressed = $false
$script:safeProcessList = @()
$script:criticalProcessList = @()
$script:adaptiveCpuThreshold = 85
$script:adaptiveRamThreshold = 90
$script:adaptiveGpuThreshold = 95
$script:reduceActivityOnHighCpu = $true
$script:cleanupOnHighRam = $true
$script:pauseOnHighGpu = $true
$script:lastCleanupTime = $null
$script:lastAdaptiveCheck = $null
$script:preGameOptimizationDone = $false
$script:originalPowerPlan = $null
$script:gameModeWasEnabled = $false
$script:gameBarWasEnabled = $false
$script:dvrWasEnabled = $false
$script:gpuSchedulingWasEnabled = $false
$script:initialized = $false

Export-ModuleMember -Function @(
    'Initialize-Optimizer',
    'Invoke-IdleCleanup',
    'Invoke-GamingOptimization',
    'Invoke-AdaptiveManagement',
    'Invoke-PreGameOptimization',
    'Invoke-PostGameCleanup',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Cleanup-Optimizer'
)

function Initialize-Optimizer {
<#
.SYNOPSIS
    Initializes the optimizer module.
#>
    if ($script:initialized) {
        return
    }

    try {
        $configPath = Join-Path $PSScriptRoot '..\Config\Config.psm1'
        $script:configModule = Import-Module -Name $configPath -PassThru -Force -ErrorAction Stop

        $loggerPath = Join-Path $PSScriptRoot '..\Logging\Logger.psm1'
        Import-Module -Name $loggerPath -Force -ErrorAction Stop

        $monitoringPath = Join-Path $PSScriptRoot '..\Monitoring\SystemMonitor.psm1'
        $script:monitoringModule = Import-Module -Name $monitoringPath -PassThru -Force -ErrorAction Stop

        # Load configuration
        $gamingMode = $script:configModule | Get-Config 'optimization.gamingMode'
        $idleMode = $script:configModule | Get-Config 'optimization.idleMode'
        $adaptive = $script:configModule | Get-Config 'optimization.adaptiveManagement'
        $preGame = $script:configModule | Get-Config 'gameDetection.preGameOptimization'
        $powerMgmt = $script:configModule | Get-Config 'optimization.powerManagement'
        $windowsFeatures = $script:configModule | Get-Config 'optimization.windowsFeatures'
        $script:safeProcessList = $script:configModule | Get-Config 'optimization.safeProcessList'
        $script:criticalProcessList = $script:configModule | Get-Config 'optimization.criticalProcessList'

        # Pre-game config (single source: gameDetection.preGameOptimization)
        $script:preGameConfig = @{
            enabled = $preGame.enabled
            cleanupStandbyMemory = $preGame.cleanupStandbyMemory
            setHighPerformancePowerPlan = $preGame.setHighPerformancePowerPlan
            enableWindowsGameMode = $preGame.enableWindowsGameMode
            disableGameBar = $preGame.disableGameBar
            disableDVR = $preGame.disableDVR
            reduceBackgroundApps = $preGame.reduceBackgroundApps
            prioritizeForegroundApps = $preGame.prioritizeForegroundApps
            applyGpuScheduling = $preGame.applyGpuScheduling
            aggressiveMemoryCleanup = $preGame.aggressiveMemoryCleanup
        }

        $script:reduceActivityOnHighCpu = $adaptive.reduceActivityOnHighCpu
        $script:cleanupOnHighRam = $adaptive.cleanupOnHighRam
        $script:pauseOnHighGpu = $adaptive.pauseOnHighGpu
        $script:adaptiveCpuThreshold = $adaptive.cpuThresholdPercent
        $script:adaptiveRamThreshold = $adaptive.ramThresholdPercent
        $script:adaptiveGpuThreshold = $adaptive.gpuThresholdPercent

        # Normalize to lowercase
        $script:safeProcessList = $script:safeProcessList | ForEach-Object { $_.ToLower() }
        $script:criticalProcessList = $script:criticalProcessList | ForEach-Object { $_.ToLower() }

        Write-Info "Optimizer initialized" -Module 'Optimizer'
        Write-Debug "Safe processes: $($script:safeProcessList.Count)" -Module 'Optimizer'
        Write-Debug "Critical processes: $($script:criticalProcessList.Count)" -Module 'Optimizer'
        if ($preGame.enabled) {
            Write-Info "Pre-game optimization enabled" -Module 'Optimizer'
        }

        $script:initialized = $true
    }
    catch {
        Write-ErrorLog "Optimizer initialization failed: $($_.Exception.Message)" -Module 'Optimizer' -Exception $_
        throw
    }
}

function On-GamingModeStarted {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess
    )

<#
.SYNOPSIS
    Called when Gaming Mode starts.

.PARAMETER GameProcess
    The detected game process info.
#>
    $script:inGamingMode = $true
    $script:currentGameProcess = $GameProcess
    Write-Info "Optimizer: Gaming Mode started for $($GameProcess.ProcessName)" -Module 'Optimizer'

    # NOTE: CPU affinity, timer resolution, GPU priority, advanced power settings,
    # and network optimizations are now handled by ProcessManager and NetworkOptimizer modules.
    # This module focuses on pre-game optimizations only.

    # DO NOT suppress notifications - Focus Assist can interfere with game audio
    # and cause unexpected behavior in some games (e.g., Valorant)
    # Suppress-Notifications
}

function On-GamingModeEnded {
<#
.SYNOPSIS
    Called when Gaming Mode ends.
#>
    $script:inGamingMode = $false
    $script:currentGameProcess = $null
    Write-Info "Optimizer: Gaming Mode ended" -Module 'Optimizer'

    # Restore notifications
    if ($script:notificationsSuppressed) {
        Restore-Notifications
    }

    # Run post-game cleanup (restore power plan, etc.)
    Invoke-PostGameCleanup

    # Idle mode cleanup
    if (($script:configModule | Get-Config 'optimization.idleMode.releaseResources') -eq $true) {
        Invoke-IdleCleanup
    }
}

function Invoke-PreGameOptimization {
<#
.SYNOPSIS
    Performs pre-game optimizations before a game starts.
    Safe for anti-cheat (runs before game process exists).
#>
    if ($script:preGameOptimizationDone) {
        Write-Debug "Pre-game optimization already done, skipping" -Module 'Optimizer'
        return
    }

    $preGameConfig = $script:preGameConfig
    if (-not $preGameConfig.enabled) {
        Write-Debug "Pre-game optimization disabled in config" -Module 'Optimizer'
        return
    }

    Write-Info "Starting pre-game optimization..." -Module 'Optimizer'

    try {
        # 1. Clean standby memory (reduces RAM pressure for integrated GPU)
        if ($preGameConfig.cleanupStandbyMemory) {
            Invoke-StandbyMemoryCleanup
        }

        # 2. Set High Performance power plan
        if ($preGameConfig.setHighPerformancePowerPlan) {
            Invoke-SetHighPerformancePowerPlan
        }

        # 3. Enable Windows Game Mode
        if ($preGameConfig.enableWindowsGameMode) {
            Invoke-EnableWindowsGameMode
        }

        # 4. Disable Game Bar
        if ($preGameConfig.disableGameBar) {
            Invoke-DisableGameBar
        }

        # 5. Disable DVR (Game DVR)
        if ($preGameConfig.disableDVR) {
            Invoke-DisableDVR
        }

        # 6. Reduce background apps
        if ($preGameConfig.reduceBackgroundApps) {
            Invoke-ReduceBackgroundApps
        }

        # 7. Prioritize foreground apps
        if ($preGameConfig.prioritizeForegroundApps) {
            Invoke-PrioritizeForegroundApps
        }

        # 8. Apply GPU scheduling (Hardware-accelerated GPU scheduling)
        if ($preGameConfig.applyGpuScheduling) {
            Invoke-EnableGpuScheduling
        }

        $script:preGameOptimizationDone = $true
        Write-Info "Pre-game optimization completed" -Module 'Optimizer'
    }
    catch {
        Write-ErrorLog "Pre-game optimization failed: $($_.Exception.Message)" -Module 'Optimizer' -Exception $_
    }
}

function Invoke-PostGameCleanup {
<#
.SYNOPSIS
    Restores system settings after game closes.
#>
    if (-not $script:preGameOptimizationDone) {
        return
    }

    Write-Info "Running post-game cleanup..." -Module 'Optimizer'

    try {
        $powerMgmt = $script:configModule | Get-Config 'optimization.powerManagement'

        # Restore original power plan
        if ($powerMgmt.restoreOnExit -and $script:originalPowerPlan) {
            Invoke-RestorePowerPlan -OriginalPlanGuid $script:originalPowerPlan
        }

        # Restore Game Mode state
        $windowsFeatures = $script:configModule | Get-Config 'optimization.windowsFeatures'
        if ($windowsFeatures.gameModeEnabled -and -not $script:gameModeWasEnabled) {
            Invoke-DisableWindowsGameMode
        }

        # Restore Game Bar state
        if (-not $windowsFeatures.gameBarEnabled -and $script:gameBarWasEnabled) {
            Invoke-EnableGameBar
        }

        # Restore DVR state
        if (-not $windowsFeatures.dvrEnabled -and $script:dvrWasEnabled) {
            Invoke-EnableDVR
        }

        # Restore GPU scheduling state
        if ($windowsFeatures.gpuSchedulingEnabled -and -not $script:gpuSchedulingWasEnabled) {
            Invoke-DisableGpuScheduling
        }

        $script:preGameOptimizationDone = $false
        $script:originalPowerPlan = $null
        $script:gameModeWasEnabled = $false
        $script:gameBarWasEnabled = $false
        $script:dvrWasEnabled = $false
        $script:gpuSchedulingWasEnabled = $false

        Write-Info "Post-game cleanup completed" -Module 'Optimizer'
    }
    catch {
        Write-ErrorLog "Post-game cleanup failed: $($_.Exception.Message)" -Module 'Optimizer' -Exception $_
    }
}

function Invoke-StandbyMemoryCleanup {
<#
.SYNOPSIS
    Performs safe, lightweight memory cleanup for the optimizer process only.
    Does NOT trim other processes' working sets (causes stutters, audio glitches, network jitter).
#>
    Write-Debug "Performing safe memory cleanup (own process only)..." -Module 'Optimizer'

    try {
        # Only clean up our own process memory - safe, no side effects
        $process = Get-Process -Id $PID -ErrorAction SilentlyContinue
        if ($process) {
            $beforeMB = [math]::Round($process.WorkingSet64 / 1MB, 1)
            [System.GC]::Collect()
            [System.GC]::WaitForPendingFinalizers()
            [System.GC]::Collect()
            $afterMB = [math]::Round($process.WorkingSet64 / 1MB, 1)
            $freed = [math]::Round($beforeMB - $afterMB, 1)

            if ($freed -gt 0) {
                Write-Debug "Memory cleanup: freed $freed MB (was $beforeMB MB, now $afterMB MB)" -Module 'Optimizer'
            }
        }

        Write-Info "Safe memory cleanup completed (own process only)" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Memory cleanup failed: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-SetHighPerformancePowerPlan {
<#
.SYNOPSIS
    Sets power plan to High Performance or Ultimate Performance.
    Stores original plan for restoration.
#>
    Write-Debug "Setting High Performance power plan..." -Module 'Optimizer'

    try {
        # Get current active power plan
        $currentPlan = powercfg /getactivescheme
        if ($currentPlan -match '([a-f0-9-]{36})') {
            $script:originalPowerPlan = $matches[1]
            Write-Debug "Original power plan: $($script:originalPowerPlan)" -Module 'Optimizer'
        }

        # Try Ultimate Performance first (Windows 10 1809+), fallback to High Performance
        $ultimateGuid = 'e9a42b02-d5df-448d-aa00-03f14749eb61'
        $highPerfGuid = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'

        $planExists = $false
        $targetGuid = $null

        # Check if Ultimate Performance exists
        $schemes = powercfg /list
        if ($schemes -match $ultimateGuid) {
            $targetGuid = $ultimateGuid
            $planExists = $true
        }
        elseif ($schemes -match $highPerfGuid) {
            $targetGuid = $highPerfGuid
            $planExists = $true
        }

        if ($planExists -and $targetGuid) {
            powercfg /setactive $targetGuid | Out-Null
            Write-Info "Power plan set to High Performance/Ultimate Performance" -Module 'Optimizer'
        }
        else {
            Write-Warning "High Performance power plan not found" -Module 'Optimizer'
        }
    }
    catch {
        Write-Warning "Failed to set power plan: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-RestorePowerPlan {
    param (
        [Parameter(Mandatory=$true)]
        [string]$OriginalPlanGuid
    )

<#
.SYNOPSIS
    Restores the original power plan.
#>
    Write-Debug "Restoring original power plan..." -Module 'Optimizer'

    try {
        powercfg /setactive $OriginalPlanGuid | Out-Null
        Write-Info "Original power plan restored" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to restore power plan: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-EnableWindowsGameMode {
<#
.SYNOPSIS
    Enables Windows Game Mode via registry.
#>
    Write-Debug "Enabling Windows Game Mode..." -Module 'Optimizer'

    try {
        # Check current state
        $regPath = 'HKCU:\Software\Microsoft\GameBar'
        if (Test-Path $regPath) {
            $current = Get-ItemProperty -Path $regPath -Name 'AllowAutoGameMode' -ErrorAction SilentlyContinue
            if ($current -and $current.AllowAutoGameMode -eq 1) {
                $script:gameModeWasEnabled = $true
            }
        }

        # Enable Game Mode
        if (-not (Test-Path $regPath)) {
            New-Item -Path $regPath -Force | Out-Null
        }
        Set-ItemProperty -Path $regPath -Name 'AllowAutoGameMode' -Value 1 -Type DWord -Force
        Set-ItemProperty -Path $regPath -Name 'AutoGameModeEnabled' -Value 1 -Type DWord -Force

        # Also set system-wide Game Mode
        $sysRegPath = 'HKLM:\SOFTWARE\Microsoft\GameBar'
        if (Test-Path $sysRegPath) {
            $sysCurrent = Get-ItemProperty -Path $sysRegPath -Name 'AllowAutoGameMode' -ErrorAction SilentlyContinue
            if ($sysCurrent -and $sysCurrent.AllowAutoGameMode -eq 1) {
                $script:gameModeWasEnabled = $true
            }
        }
        if (-not (Test-Path $sysRegPath)) {
            New-Item -Path $sysRegPath -Force | Out-Null
        }
        Set-ItemProperty -Path $sysRegPath -Name 'AllowAutoGameMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path $sysRegPath -Name 'AutoGameModeEnabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

        Write-Info "Windows Game Mode enabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to enable Game Mode: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-DisableWindowsGameMode {
<#
.SYNOPSIS
    Disables Windows Game Mode.
#>
    try {
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\GameBar' -Name 'AllowAutoGameMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKLM:\SOFTWARE\Microsoft\GameBar' -Name 'AutoGameModeEnabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Write-Info "Windows Game Mode disabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to disable Game Mode: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-DisableGameBar {
<#
.SYNOPSIS
    Disables Xbox Game Bar (saves resources, prevents overlay interference).
#>
    Write-Debug "Disabling Xbox Game Bar..." -Module 'Optimizer'

    try {
        # Check current state
        $regPath = 'HKCU:\Software\Microsoft\GameBar'
        if (Test-Path $regPath) {
            $current = Get-ItemProperty -Path $regPath -Name 'AllowGameDVR' -ErrorAction SilentlyContinue
            if ($current -and $current.AllowGameDVR -eq 1) {
                $script:gameBarWasEnabled = $true
            }
        }

        # Disable Game Bar
        if (-not (Test-Path $regPath)) {
            New-Item -Path $regPath -Force | Out-Null
        }
        Set-ItemProperty -Path $regPath -Name 'AllowGameDVR' -Value 0 -Type DWord -Force
        Set-ItemProperty -Path $regPath -Name 'ShowStartupPanel' -Value 0 -Type DWord -Force

        # Disable via Gaming registry
        $gamingPath = 'HKCU:\System\GameConfigStore'
        if (-not (Test-Path $gamingPath)) {
            New-Item -Path $gamingPath -Force | Out-Null
        }
        Set-ItemProperty -Path $gamingPath -Name 'GameDVR_Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        Write-Info "Xbox Game Bar disabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to disable Game Bar: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-EnableGameBar {
<#
.SYNOPSIS
    Re-enables Xbox Game Bar.
#>
    try {
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowGameDVR' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'ShowStartupPanel' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Write-Info "Xbox Game Bar re-enabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to enable Game Bar: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-DisableDVR {
<#
.SYNOPSIS
    Disables Game DVR (background recording) to save resources.
#>
    Write-Debug "Disabling Game DVR..." -Module 'Optimizer'

    try {
        # Check current state
        $regPath = 'HKCU:\Software\Microsoft\GameBar'
        if (Test-Path $regPath) {
            $current = Get-ItemProperty -Path $regPath -Name 'AllowGameDVR' -ErrorAction SilentlyContinue
            if ($current -and $current.AllowGameDVR -eq 1) {
                $script:dvrWasEnabled = $true
            }
        }

        # Disable DVR
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowGameDVR' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\GameDVR' -Name 'AllowGameDVR' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        Write-Info "Game DVR disabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to disable DVR: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-EnableDVR {
<#
.SYNOPSIS
    Re-enables Game DVR.
#>
    try {
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\GameBar' -Name 'AllowGameDVR' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Set-ItemProperty -Path 'HKCU:\System\GameConfigStore' -Name 'GameDVR_Enabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
        Write-Info "Game DVR re-enabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to enable DVR: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-ReduceBackgroundApps {
<#
.SYNOPSIS
    Reduces background app activity via Windows privacy settings only.
    Does NOT change process priorities (causes audio glitches, input lag, anti-cheat issues).
#>
    Write-Debug "Reducing background apps (privacy settings only)..." -Module 'Optimizer'

    try {
        # Disable background apps globally via registry (safe, no process manipulation)
        Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications' -Name 'GlobalUserDisabled' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

        # NOTE: We do NOT change process priorities here because:
        # - Causes audio crackling in Discord/voice apps
        # - Causes input lag in browsers
        # - Visible to anti-cheat systems (Vanguard, EAC, BattlEye)
        # - Windows Game Mode handles scheduling at kernel level

        Write-Info "Background apps reduced (privacy settings only)" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to reduce background apps: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-PrioritizeForegroundApps {
<#
.SYNOPSIS
    Sets Windows to prioritize foreground applications.
#>
    Write-Debug "Prioritizing foreground apps..." -Module 'Optimizer'

    try {
        # Set foreground lock timeout to 0 (allow immediate foreground focus)
        Set-ItemProperty -Path 'HKCU:\Control Panel\Desktop' -Name 'ForegroundLockTimeout' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue

        # Enable foreground priority boost
        Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\PriorityControl' -Name 'Win32PrioritySeparation' -Value 26 -Type DWord -Force -ErrorAction SilentlyContinue

        Write-Info "Foreground app prioritization enabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to prioritize foreground apps: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-EnableGpuScheduling {
<#
.SYNOPSIS
    Enables Hardware-accelerated GPU scheduling (Windows 10 2004+).
    Helps with integrated GPU latency.
#>
    Write-Debug "Enabling Hardware-accelerated GPU scheduling..." -Module 'Optimizer'

    try {
        # Check current state
        $regPath = 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers'
        if (Test-Path $regPath) {
            $current = Get-ItemProperty -Path $regPath -Name 'HwSchMode' -ErrorAction SilentlyContinue
            if ($current -and $current.HwSchMode -eq 1) {
                $script:gpuSchedulingWasEnabled = $true
            }
        }

        # Enable HwSchMode (requires admin, may need reboot)
        if (-not (Test-Path $regPath)) {
            New-Item -Path $regPath -Force | Out-Null
        }
        Set-ItemProperty -Path $regPath -Name 'HwSchMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue

        Write-Info "Hardware-accelerated GPU scheduling enabled (may require reboot)" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to enable GPU scheduling: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-DisableGpuScheduling {
<#
.SYNOPSIS
    Disables Hardware-accelerated GPU scheduling.
#>
    try {
        Set-ItemProperty -Path 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name 'HwSchMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
        Write-Info "Hardware-accelerated GPU scheduling disabled" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Failed to disable GPU scheduling: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-IdleCleanup {
<#
.SYNOPSIS
    Performs cleanup tasks in Idle Mode.
#>
    $now = Get-Date

    # Throttle cleanup frequency
    if ($script:lastCleanupTime -and ($now - $script:lastCleanupTime).TotalMinutes -lt 5) {
        return
    }

    Write-Debug "Performing idle cleanup" -Module 'Optimizer'

    try {
        # Force garbage collection for our own process
        [System.GC]::Collect()
        [System.GC]::WaitForPendingFinalizers()
        [System.GC]::Collect()

        # Clear PowerShell module cache if needed
        # (This is handled automatically by PowerShell)

        $script:lastCleanupTime = $now
        Write-Debug "Idle cleanup completed" -Module 'Optimizer'
    }
    catch {
        Write-Warning "Idle cleanup failed: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Invoke-GamingOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess,

        [Parameter(Mandatory=$true)]
        [hashtable]$Metrics
    )

<#
.SYNOPSIS
    Performs gaming-specific optimizations.

.PARAMETER GameProcess
    The game process info.

.PARAMETER Metrics
    Current system metrics.
#>
    # COMPLETELY DISABLED during gaming to prevent ANY interference
    # This function is intentionally a no-op during gaming mode.
    #
    # Why: Even "safe" operations like memory cleanup (GC.Collect) can cause:
    # - Stutters/frame drops due to GC pauses
    # - Audio glitches (crackling, low volume) if audio buffers are affected
    # - Network jitter if network operations are momentarily blocked
    # - Input lag from CPU contention
    #
    # The optimizer does NOTHING during gaming - it's purely passive.
    # All monitoring runs at reduced frequency (see Core.psm1 checkInterval)
}

function Invoke-AdaptiveManagement {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$Metrics
    )

<#
.SYNOPSIS
    Adapts optimizer behavior based on system conditions.

.PARAMETER Metrics
    Current system metrics.
#>
    # COMPLETELY DISABLED during gaming to prevent ANY interference
    # This function is intentionally a no-op during gaming mode.
    #
    # Why: Adaptive management decisions (even logging them) can cause:
    # - CPU spikes from evaluation logic
    # - Memory allocations from string operations
    # - Potential GC triggers
    #
    # The optimizer does NOTHING during gaming - it's purely passive.
}

function Invoke-SafeMemoryCleanup {
<#
.SYNOPSIS
    Performs safe memory cleanup for the optimizer process.
#>
    try {
        # Only clean up our own process memory
        $process = Get-Process -Id $PID -ErrorAction SilentlyContinue
        if ($process) {
            $beforeMB = [math]::Round($process.WorkingSet64 / 1MB, 1)
            [System.GC]::Collect()
            [System.GC]::WaitForPendingFinalizers()
            [System.GC]::Collect()
            $afterMB = [math]::Round($process.WorkingSet64 / 1MB, 1)
            $freed = [math]::Round($beforeMB - $afterMB, 1)

            if ($freed -gt 0) {
                Write-Debug "Memory cleanup: freed $freed MB (was $beforeMB MB, now $afterMB MB)" -Module 'Optimizer'
            }
        }
    }
    catch {
        Write-Debug "Memory cleanup failed: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Suppress-Notifications {
<#
.SYNOPSIS
    Suppresses Windows notifications (Focus Assist / Game Mode).
#>
    try {
        # Enable Focus Assist (Do Not Disturb) for gaming
        # This uses the Windows 10/11 Focus Assist feature
        $regPath = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\FocusAssist'
        if (Test-Path $regPath) {
            Set-ItemProperty -Path $regPath -Name 'ManualMode' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
            $script:notificationsSuppressed = $true
            Write-Debug "Notifications suppressed (Focus Assist enabled)" -Module 'Optimizer'
        }
    }
    catch {
        Write-Debug "Failed to suppress notifications: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Restore-Notifications {
<#
.SYNOPSIS
    Restores Windows notifications.
#>
    try {
        $regPath = 'HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\FocusAssist'
        if (Test-Path $regPath) {
            Set-ItemProperty -Path $regPath -Name 'ManualMode' -Value 0 -Type DWord -Force -ErrorAction SilentlyContinue
            $script:notificationsSuppressed = $false
            Write-Debug "Notifications restored" -Module 'Optimizer'
        }
    }
    catch {
        Write-Debug "Failed to restore notifications: $($_.Exception.Message)" -Module 'Optimizer'
    }
}

function Cleanup-Optimizer {
<#
.SYNOPSIS
    Cleans up optimizer resources.
#>
    if ($script:notificationsSuppressed) {
        Restore-Notifications
    }

    $script:initialized = $false

    Write-Info "Optimizer cleaned up" -Module 'Optimizer'
}

Export-ModuleMember -Function @(
    'Initialize-Optimizer',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-PreGameOptimization',
    'Invoke-PostGameCleanup',
    'Invoke-IdleCleanup',
    'Cleanup-Optimizer'
)