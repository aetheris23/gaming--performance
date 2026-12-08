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
$script:initialized = $false

Export-ModuleMember -Function @(
    'Initialize-Optimizer',
    'Invoke-IdleCleanup',
    'Invoke-GamingOptimization',
    'Invoke-AdaptiveManagement',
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
        $script:loggerModule = Import-Module -Name $loggerPath -PassThru -Force -ErrorAction Stop

        $monitoringPath = Join-Path $PSScriptRoot '..\Monitoring\SystemMonitor.psm1'
        $script:monitoringModule = Import-Module -Name $monitoringPath -PassThru -Force -ErrorAction Stop

        # Load configuration
        $gamingMode = $script:configModule | Get-Config 'optimization.gamingMode'
        $idleMode = $script:configModule | Get-Config 'optimization.idleMode'
        $adaptive = $script:configModule | Get-Config 'optimization.adaptiveManagement'
        $script:safeProcessList = $script:configModule | Get-Config 'optimization.safeProcessList'
        $script:criticalProcessList = $script:configModule | Get-Config 'optimization.criticalProcessList'

        $script:reduceActivityOnHighCpu = $adaptive.reduceActivityOnHighCpu
        $script:cleanupOnHighRam = $adaptive.cleanupOnHighRam
        $script:pauseOnHighGpu = $adaptive.pauseOnHighGpu
        $script:adaptiveCpuThreshold = $adaptive.cpuThresholdPercent
        $script:adaptiveRamThreshold = $adaptive.ramThresholdPercent
        $script:adaptiveGpuThreshold = $adaptive.gpuThresholdPercent

        # Normalize to lowercase
        $script:safeProcessList = $script:safeProcessList | ForEach-Object { $_.ToLower() }
        $script:criticalProcessList = $script:criticalProcessList | ForEach-Object { $_.ToLower() }

        $script:loggerModule | Write-Info "Optimizer initialized" -Module 'Optimizer'
        $script:loggerModule | Write-Debug "Safe processes: $($script:safeProcessList.Count)" -Module 'Optimizer'
        $script:loggerModule | Write-Debug "Critical processes: $($script:criticalProcessList.Count)" -Module 'Optimizer'

        $script:initialized = $true
    }
    catch {
        if ($script:loggerModule) {
            $script:loggerModule | Write-ErrorLog "Optimizer initialization failed: $($_.Exception.Message)" -Module 'Optimizer' -Exception $_
        }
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
    $script:loggerModule | Write-Info "Optimizer: Gaming Mode started for $($GameProcess.ProcessName)" -Module 'Optimizer'

    # Suppress notifications if configured
    if (($script:configModule | Get-Config 'optimization.gamingMode.suppressNotifications') -eq $true) {
        Suppress-Notifications
    }

    # Initial optimization
    Invoke-GamingOptimization -GameProcess $GameProcess -Metrics ($script:monitoringModule | Get-CurrentMetrics)
}

function On-GamingModeEnded {
<#
.SYNOPSIS
    Called when Gaming Mode ends.
#>
    $script:inGamingMode = $false
    $script:currentGameProcess = $null
    $script:loggerModule | Write-Info "Optimizer: Gaming Mode ended" -Module 'Optimizer'

    # Restore notifications
    if ($script:notificationsSuppressed) {
        Restore-Notifications
    }

    # Idle mode cleanup
    if (($script:configModule | Get-Config 'optimization.idleMode.releaseResources') -eq $true) {
        Invoke-IdleCleanup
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

    $script:loggerModule | Write-Debug "Performing idle cleanup" -Module 'Optimizer'

    try {
        # Force garbage collection for our own process
        [System.GC]::Collect()
        [System.GC]::WaitForPendingFinalizers()
        [System.GC]::Collect()

        # Clear PowerShell module cache if needed
        # (This is handled automatically by PowerShell)

        $script:lastCleanupTime = $now
        $script:loggerModule | Write-Debug "Idle cleanup completed" -Module 'Optimizer'
    }
    catch {
        $script:loggerModule | Write-Warning "Idle cleanup failed: $($_.Exception.Message)" -Module 'Optimizer'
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
    $script:loggerModule | Write-Debug "Running gaming optimization for $($GameProcess.ProcessName)" -Module 'Optimizer'

    # Reduce background monitoring if configured
    if (($script:configModule | Get-Config 'optimization.gamingMode.reduceBackgroundMonitoring') -eq $true) {
        # This is handled by the core adjusting check intervals
    }

    # Safe memory cleanup if configured
    if (($script:configModule | Get-Config 'optimization.gamingMode.cleanupMemory') -eq $true) {
        Invoke-SafeMemoryCleanup
    }

    # Note: We do NOT change process priorities, CPU affinity, or terminate processes
    # as per the safety restrictions in the PRD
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
    $now = Get-Date

    # Throttle adaptive checks
    if ($script:lastAdaptiveCheck -and ($now - $script:lastAdaptiveCheck).TotalSeconds -lt 10) {
        return
    }

    $cpuUsage = $Metrics.CpuUsage
    $ramUsage = $Metrics.RamUsage
    $gpuUsage = $Metrics.GpuUsage

    $actions = @()

    # High CPU - reduce optimizer activity
    if ($script:reduceActivityOnHighCpu -and $cpuUsage -ge $script:adaptiveCpuThreshold) {
        $actions += "High CPU ($cpuUsage%) - reducing optimizer activity"
        # Core will automatically use idle check intervals
    }

    # High RAM - cleanup internal resources
    if ($script:cleanupOnHighRam -and $ramUsage -ge $script:adaptiveRamThreshold) {
        $actions += "High RAM ($ramUsage%) - cleaning up internal resources"
        Invoke-SafeMemoryCleanup
    }

    # High GPU - pause non-essential activities
    if ($script:pauseOnHighGpu -and $gpuUsage -ge $script:adaptiveGpuThreshold) {
        $actions += "High GPU ($gpuUsage%) - pausing non-essential activities"
        # Core will reduce monitoring frequency
    }

    if ($actions.Count -gt 0) {
        $script:loggerModule | Write-Info "Adaptive management: $($actions -join '; ')" -Module 'Optimizer'
    }

    $script:lastAdaptiveCheck = $now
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
                $script:loggerModule | Write-Debug "Memory cleanup: freed $freed MB (was $beforeMB MB, now $afterMB MB)" -Module 'Optimizer'
            }
        }
    }
    catch {
        $script:loggerModule | Write-Debug "Memory cleanup failed: $($_.Exception.Message)" -Module 'Optimizer'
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
            $script:loggerModule | Write-Debug "Notifications suppressed (Focus Assist enabled)" -Module 'Optimizer'
        }
    }
    catch {
        $script:loggerModule | Write-Debug "Failed to suppress notifications: $($_.Exception.Message)" -Module 'Optimizer'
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
            $script:loggerModule | Write-Debug "Notifications restored" -Module 'Optimizer'
        }
    }
    catch {
        $script:loggerModule | Write-Debug "Failed to restore notifications: $($_.Exception.Message)" -Module 'Optimizer'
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

    if ($script:loggerModule) {
        $script:loggerModule | Write-Info "Optimizer cleaned up" -Module 'Optimizer'
    }
}