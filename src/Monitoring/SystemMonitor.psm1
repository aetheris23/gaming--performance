# SystemMonitor.psm1 - System Monitoring Module
# Monitors CPU, RAM, GPU, and background processes

<#
.SYNOPSIS
    System monitoring module for Gaming Performance.

.DESCRIPTION
    Provides real-time monitoring of system resources including
    CPU usage, memory usage, GPU usage (where supported), and
    background process activity.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:configModule = $null
$script:loggerModule = $null
$script:cpuCheckInterval = 2
$script:ramCheckInterval = 5
$script:gpuCheckInterval = 10
$script:idleCpuCheckInterval = 30
$script:idleRamCheckInterval = 60
$script:idleGpuCheckInterval = 120
$script:enableGpuMonitoring = $true
$script:gpuMonitoringMethod = 'wmi'
$script:highCpuThreshold = 80
$script:highRamThreshold = 85
$script:highGpuThreshold = 90
$script:inGamingMode = $false
$script:currentGameProcess = $null
$script:lastCpuCheck = $null
$script:lastRamCheck = $null
$script:lastGpuCheck = $null
$script:cachedMetrics = @{
    CpuUsage = 0
    RamUsage = 0
    RamTotalGB = 0
    RamAvailableGB = 0
    GpuUsage = 0
    GpuMemoryUsage = 0
    GpuMemoryTotal = 0
    BackgroundProcessCount = 0
    Timestamp = Get-Date
}
$script:cpuCounter = $null
$script:initialized = $false

Export-ModuleMember -Function @(
    'Initialize-Monitoring',
    'Invoke-IdleMonitoring',
    'Invoke-GamingMonitoring',
    'Get-CurrentMetrics',
    'Get-CpuUsage',
    'Get-RamUsage',
    'Get-GpuUsage',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Cleanup-Monitoring'
)

function Initialize-Monitoring {
<#
.SYNOPSIS
    Initializes the system monitoring module.
#>
    if ($script:initialized) {
        return
    }

    try {
        $configPath = Join-Path $PSScriptRoot '..\Config\Config.psm1'
        $script:configModule = Import-Module -Name $configPath -PassThru -Force -ErrorAction Stop

        $loggerPath = Join-Path $PSScriptRoot '..\Logging\Logger.psm1'
        Import-Module -Name $loggerPath -Force -ErrorAction Stop

        # Load configuration
        $script:cpuCheckInterval = $script:configModule | Get-Config 'monitoring.cpuCheckIntervalSeconds'
        $script:ramCheckInterval = $script:configModule | Get-Config 'monitoring.ramCheckIntervalSeconds'
        $script:gpuCheckInterval = $script:configModule | Get-Config 'monitoring.gpuCheckIntervalSeconds'
        $script:idleCpuCheckInterval = $script:configModule | Get-Config 'monitoring.idleCpuCheckIntervalSeconds'
        $script:idleRamCheckInterval = $script:configModule | Get-Config 'monitoring.idleRamCheckIntervalSeconds'
        $script:idleGpuCheckInterval = $script:configModule | Get-Config 'monitoring.idleGpuCheckIntervalSeconds'
        $script:highCpuThreshold = $script:configModule | Get-Config 'monitoring.highCpuThresholdPercent'
        $script:highRamThreshold = $script:configModule | Get-Config 'monitoring.highRamThresholdPercent'
        $script:highGpuThreshold = $script:configModule | Get-Config 'monitoring.highGpuThresholdPercent'
        $script:enableGpuMonitoring = $script:configModule | Get-Config 'monitoring.enableGpuMonitoring'
        $script:gpuMonitoringMethod = $script:configModule | Get-Config 'monitoring.gpuMonitoringMethod'

        # Initialize CPU counter for more accurate readings (lighter than WMI)
        try {
            $script:cpuCounter = Get-Counter '\Processor(_Total)\% Processor Time' -ErrorAction SilentlyContinue
        }
        catch {
            Write-Warning "Performance counters not available" -Module 'Monitoring'
        }

        # Get total RAM once at startup (single WMI call)
        try {
            $cs = Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue
            if ($cs) {
                $script:cachedMetrics.RamTotalGB = [math]::Round($cs.TotalPhysicalMemory / 1GB, 1)
            }
        }
        catch {
            $script:cachedMetrics.RamTotalGB = 0
        }

        Write-Info "System monitoring initialized" -Module 'Monitoring'
        Write-Debug "Total RAM: $($script:cachedMetrics.RamTotalGB) GB" -Module 'Monitoring'
        Write-Debug "GPU monitoring: $($script:enableGpuMonitoring) (method: $script:gpuMonitoringMethod)" -Module 'Monitoring'

        $script:initialized = $true
    }
    catch {
        Write-ErrorLog "Monitoring initialization failed: $($_.Exception.Message)" -Module 'Monitoring' -Exception $_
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
    Write-Info "Monitoring: Gaming Mode started for $($GameProcess.ProcessName) - PASSIVE MODE" -Module 'Monitoring'

    # DO NOTHING - No WMI queries, no counters, no process enumeration
    # This prevents anti-cheat interference (Vanguard VAN-81, etc.)
    # All monitoring is suspended during gaming
}

function On-GamingModeEnded {
<#
.SYNOPSIS
    Called when Gaming Mode ends.
#>
    $script:inGamingMode = $false
    $script:currentGameProcess = $null
    Write-Info "Monitoring: Gaming Mode ended" -Module 'Monitoring'
}

function Invoke-IdleMonitoring {
<#
.SYNOPSIS
    Performs low-frequency monitoring in Idle Mode.
#>
    $now = Get-Date

    # CPU check
    if ($null -eq $script:lastCpuCheck -or ($now - $script:lastCpuCheck).TotalSeconds -ge $script:idleCpuCheckInterval) {
        Update-CpuMetric
        $script:lastCpuCheck = $now
    }

    # RAM check
    if ($null -eq $script:lastRamCheck -or ($now - $script:lastRamCheck).TotalSeconds -ge $script:idleRamCheckInterval) {
        Update-RamMetric
        $script:lastRamCheck = $now
    }

    # GPU check (only if enabled)
    if ($script:enableGpuMonitoring -and ($null -eq $script:lastGpuCheck -or ($now - $script:lastGpuCheck).TotalSeconds -ge $script:idleGpuCheckInterval)) {
        Update-GpuMetric
        $script:lastGpuCheck = $now
    }

    # Background process count REMOVED - enumerates all processes, causes overhead
    # Update-BackgroundProcessCount

    $script:cachedMetrics.Timestamp = $now
}

function Invoke-GamingMonitoring {
<#
.SYNOPSIS
    Performs higher-frequency monitoring in Gaming Mode.
#>
    # DISABLED - No monitoring during gaming to prevent anti-cheat interference
    # This function is intentionally a no-op during gaming mode.
    # All WMI queries, performance counters, and process enumeration are suspended.
}

function Update-CpuMetric {
    try {
        if ($script:cpuCounter) {
            $counter = Get-Counter '\Processor(_Total)\% Processor Time' -ErrorAction SilentlyContinue
            if ($counter -and $counter.CounterSamples.Count -gt 0) {
                $script:cachedMetrics.CpuUsage = [math]::Round($counter.CounterSamples[0].CookedValue, 1)
            }
        }
        # No WMI fallback - if perf counter fails, keep last value
    }
    catch {
        Write-Debug "CPU metric update failed: $($_.Exception.Message)" -Module 'Monitoring'
    }
}

function Update-RamMetric {
    try {
        $os = Get-CimInstance Win32_OperatingSystem -ErrorAction SilentlyContinue
        if ($os) {
            $totalMB = [math]::Round($os.TotalVisibleMemorySize / 1024, 1)
            $freeMB = [math]::Round($os.FreePhysicalMemory / 1024, 1)
            $usedMB = $totalMB - $freeMB
            $script:cachedMetrics.RamUsage = [math]::Round(($usedMB / $totalMB) * 100, 1)
            $script:cachedMetrics.RamAvailableGB = [math]::Round($freeMB / 1024, 2)
        }
    }
    catch {
        Write-Debug "RAM metric update failed: $($_.Exception.Message)" -Module 'Monitoring'
    }
}

function Update-GpuMetric {
    # GPU monitoring is disabled by default and optional
    # Only run if explicitly enabled in config
    if (-not $script:enableGpuMonitoring) {
        return
    }

    try {
        switch ($script:gpuMonitoringMethod) {
            'wmi' {
                Update-GpuMetricWmi
            }
            'cim' {
                Update-GpuMetricCim
            }
            default {
                Update-GpuMetricWmi
            }
        }
    }
    catch {
        Write-Debug "GPU metric update failed: $($_.Exception.Message)" -Module 'Monitoring'
        $script:cachedMetrics.GpuUsage = 0
        $script:cachedMetrics.GpuMemoryUsage = 0
        $script:cachedMetrics.GpuMemoryTotal = 0
    }
}

function Update-GpuMetricWmi {
    # Try Win32_VideoController for basic GPU info (single query, cached)
    if ($script:cachedMetrics.GpuMemoryTotal -eq 0) {
        $gpus = Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue
        if ($gpus) {
            foreach ($gpu in $gpus) {
                if ($gpu.AdapterRAM) {
                    $script:cachedMetrics.GpuMemoryTotal = [math]::Round($gpu.AdapterRAM / 1GB, 2)
                    break
                }
            }
        }
    }

    # Try to get GPU usage from performance counters (lightweight)
    try {
        $gpuCounter = Get-Counter '\GPU Engine(*)\Utilization Percentage' -ErrorAction SilentlyContinue
        if ($gpuCounter -and $gpuCounter.CounterSamples.Count -gt 0) {
            $maxUsage = ($gpuCounter.CounterSamples | Measure-Object -Property CookedValue -Maximum).Maximum
            $script:cachedMetrics.GpuUsage = [math]::Round($maxUsage, 1)
        }
    }
    catch {
        # GPU performance counters not available on all systems
    }
}

function Update-GpuMetricCim {
    # Only query GPU memory total once
    if ($script:cachedMetrics.GpuMemoryTotal -eq 0) {
        try {
            $adapters = Get-CimInstance -Namespace 'root\cimv2' -ClassName 'Win32_VideoController' -ErrorAction SilentlyContinue
            if ($adapters) {
                foreach ($adapter in $adapters) {
                    if ($adapter.AdapterRAM) {
                        $script:cachedMetrics.GpuMemoryTotal = [math]::Round($adapter.AdapterRAM / 1GB, 2)
                        break
                    }
                }
            }
        }
        catch {
            # Silently fail - GPU monitoring is optional
        }
    }
}



function Get-CurrentMetrics {
<#
.SYNOPSIS
    Gets the current system metrics.

.OUTPUTS
    System.Collections.Hashtable
#>
    return $script:cachedMetrics.Clone()
}

function Get-CpuUsage {
<#
.SYNOPSIS
    Gets current CPU usage percentage.

.OUTPUTS
    System.Double
#>
    if (-not $script:initialized) {
        Initialize-Monitoring
    }
    Update-CpuMetric
    return $script:cachedMetrics.CpuUsage
}

function Get-RamUsage {
<#
.SYNOPSIS
    Gets current RAM usage percentage.

.OUTPUTS
    System.Double
#>
    if (-not $script:initialized) {
        Initialize-Monitoring
    }
    Update-RamMetric
    return $script:cachedMetrics.RamUsage
}

function Get-GpuUsage {
<#
.SYNOPSIS
    Gets current GPU usage percentage (if available).

.OUTPUTS
    System.Double
#>
    if (-not $script:initialized) {
        Initialize-Monitoring
    }
    if ($script:enableGpuMonitoring) {
        Update-GpuMetric
    }
    return $script:cachedMetrics.GpuUsage
}

function Cleanup-Monitoring {
<#
.SYNOPSIS
    Cleans up monitoring resources.
#>
    $script:cpuCounter = $null
    $script:initialized = $false

    Write-Info "Monitoring cleaned up" -Module 'Monitoring'
}

Export-ModuleMember -Function @(
    'Initialize-Monitoring',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-IdleMonitoring',
    'Invoke-GamingMonitoring',
    'Get-CurrentMetrics',
    'Get-CpuUsage',
    'Get-RamUsage',
    'Get-GpuUsage',
    'Get-BackgroundProcessCount',
    'Cleanup-Monitoring'
)