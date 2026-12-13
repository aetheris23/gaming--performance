# Core.psm1 - Core Engine Module
# Main application coordinator managing state, modes, and module lifecycle

<#
.SYNOPSIS
    Core engine module for Gaming Performance.

.DESCRIPTION
    Central coordinator that manages application state (Idle/Gaming mode),
    initializes and coordinates all modules, handles the main loop,
    and manages graceful shutdown.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private state variables
$script:appState = 'Startup'  # Startup, Idle, Gaming, ShuttingDown
$script:detectedGame = $null
$script:mainLoopTimer = $null
$script:healthCheckTimer = $null
$script:startupTime = Get-Date
$script:modulesLoaded = $false
$script:shutdownRequested = $false
$script:restartCount = 0
$script:maxRestarts = 3

# Module references
$script:configModule = $null
$script:loggerModule = $null
$script:gameDetectionModule = $null
$script:monitoringModule = $null
$script:optimizationModule = $null
$script:processManagerModule = $null
$script:networkOptimizerModule = $null

Export-ModuleMember -Function @(
    'Initialize-Core',
    'Start-Core',
    'Stop-Core',
    'Get-AppState',
    'Get-DetectedGame',
    'Request-Shutdown',
    'Get-Uptime',
    'Register-GameDetected',
    'Register-GameClosed',
    'Register-PreGameOptimization'
)

function Initialize-Core {
<#
.SYNOPSIS
    Initializes the core engine and all modules.

.DESCRIPTION
    Loads all modules, initializes configuration and logging,
    sets up event handlers, and prepares the application for running.
#>
    if ($script:modulesLoaded) {
        return $true
    }

    try {
        # Load configuration first
        $configPath = Join-Path $PSScriptRoot '..\Config\Config.psm1'
        $script:configModule = Import-Module -Name $configPath -PassThru -Force -ErrorAction Stop

        # Initialize logging
        $loggerPath = Join-Path $PSScriptRoot '..\Logging\Logger.psm1'
        Import-Module -Name $loggerPath -Force -ErrorAction Stop
        Initialize-Logger

        # Log startup
        Write-Info "Starting Gaming Performance v$($script:configModule | Get-Config 'application.version')" -Module 'Core'
        Write-Info "PowerShell Version: $($PSVersionTable.PSVersion)" -Module 'Core'
        Write-Info "OS: $([System.Environment]::OSVersion.Version)" -Module 'Core'

        # Load other modules
        $gameDetectionPath = Join-Path $PSScriptRoot '..\GameDetection\GameDetection.psm1'
        $script:gameDetectionModule = Import-Module -Name $gameDetectionPath -PassThru -Force -ErrorAction Stop

        $monitoringPath = Join-Path $PSScriptRoot '..\Monitoring\SystemMonitor.psm1'
        $script:monitoringModule = Import-Module -Name $monitoringPath -PassThru -Force -ErrorAction Stop

        $optimizationPath = Join-Path $PSScriptRoot '..\Optimization\Optimizer.psm1'
        $script:optimizationModule = Import-Module -Name $optimizationPath -PassThru -Force -ErrorAction Stop

        $processManagerPath = Join-Path $PSScriptRoot '..\Core\ProcessManager.psm1'
        $script:processManagerModule = Import-Module -Name $processManagerPath -PassThru -Force -ErrorAction Stop

        $networkOptimizerPath = Join-Path $PSScriptRoot '..\Network\NetworkOptimizer.psm1'
        $script:networkOptimizerModule = Import-Module -Name $networkOptimizerPath -PassThru -Force -ErrorAction Stop

        # Initialize modules
        $script:gameDetectionModule | Initialize-GameDetection
        $script:monitoringModule | Initialize-Monitoring
        $script:optimizationModule | Initialize-Optimizer
        $script:processManagerModule | Initialize-ProcessManager
        $script:networkOptimizerModule | Initialize-NetworkOptimizer

        # Register event callbacks
        $script:gameDetectionModule | Register-GameDetectionCallbacks `
            -OnGameDetected { Register-GameDetected $args[0] } `
            -OnGameClosed { Register-GameClosed } `
            -OnPreGameOptimization { Register-PreGameOptimization $args[0] }

        $script:modulesLoaded = $true
        $script:appState = 'Idle'

        Write-Info "Core initialized successfully" -Module 'Core'
        return $true
    }
    catch {
        $errorMsg = "Core initialization failed: $($_.Exception.Message)"
        if ($script:loggerModule) {
            Write-ErrorLog $errorMsg -Module 'Core' -Exception $_
        }
        else {
            Write-Error $errorMsg
        }
        return $false
    }
}

function Start-Core {
<#
.SYNOPSIS
    Starts the main application loop.

.DESCRIPTION
    Begins the monitoring loop that checks for games and manages
    system state transitions. Runs until shutdown is requested.
#>
    if (-not $script:modulesLoaded) {
        if (-not (Initialize-Core)) {
            throw "Failed to initialize core"
        }
    }

    Write-Info "Starting main loop" -Module 'Core'

    $checkInterval = $script:configModule | Get-Config 'gameDetection.checkIntervalSeconds'
    $idleCheckInterval = $script:configModule | Get-Config 'gameDetection.idleCheckIntervalSeconds'
    $healthCheckInterval = $script:configModule | Get-Config 'recovery.healthCheckIntervalSeconds'

    # Main loop using a timer-based approach for efficiency
    try {
        while (-not $script:shutdownRequested) {
            $loopStart = Get-Date

            # Determine current check interval based on state
            $currentInterval = if ($script:appState -eq 'Gaming') { $checkInterval } else { $idleCheckInterval }

            # Perform state-specific work
            switch ($script:appState) {
                'Idle' {
                    Invoke-IdleModeWork
                }
                'Gaming' {
                    Invoke-GamingModeWork
                }
                'ShuttingDown' {
                    break
                }
            }

            # Health check
            Invoke-HealthCheck

            # Calculate sleep time to maintain interval
            $elapsed = (Get-Date) - $loopStart
            $sleepMs = ($currentInterval * 1000) - $elapsed.TotalMilliseconds

            if ($sleepMs -gt 0) {
                $sleepMsInt = [math]::Max(100, [int]$sleepMs)
                Start-Sleep -Milliseconds $sleepMsInt
            }
            else {
                # Yield briefly if we're behind
                Start-Sleep -Milliseconds 100
            }
        }
    }
    catch {
        Write-ErrorLog "Main loop error: $($_.Exception.Message)" -Module 'Core' -Exception $_
        Handle-CriticalError $_
    }
    finally {
        Stop-Core
    }
}

function Invoke-IdleModeWork {
    # Low-frequency monitoring in idle mode
    $script:monitoringModule | Invoke-IdleMonitoring

    # Check for game detection
    $game = $script:gameDetectionModule | Invoke-GameDetection
    if ($game) {
        Register-GameDetected $game
    }

    # Periodic cleanup
    $script:optimizationModule | Invoke-IdleCleanup
}

function Invoke-GamingModeWork {
    # TRULY PASSIVE: Only check if game process is still alive
    # NO WMI queries, NO performance counters, NO process enumeration
    # This prevents Vanguard/anti-cheat interference (VAN-81, etc.)

    # Verify game still running - lightweight PID check only
    if (-not (Test-GameProcessAlive -PID $script:detectedGame.Id -ProcessName $script:detectedGame.ProcessName)) {
        Register-GameClosed
        return
    }

    # That's it. No monitoring, no metrics, no optimization.
    # The optimizer is completely dormant during gaming.
}

function Test-GameProcessAlive {
    param (
        [Parameter(Mandatory=$true)]
        [int]$PID,

        [Parameter(Mandatory=$true)]
        [string]$ProcessName
    )

    # Lightweight check - only query the specific PID
    # No full process enumeration, no WMI, no counters
    try {
        $proc = Get-Process -Id $PID -ErrorAction SilentlyContinue
        if ($null -eq $proc) { return $false }
        if ($proc.ProcessName -ne $ProcessName) { return $false }
        if ($proc.HasExited) { return $false }
        return $true
    }
    catch {
        return $false
    }
}

function Invoke-HealthCheck {
    # SKIP health check entirely during gaming to prevent any GC/interference
    if ($script:appState -eq 'Gaming') {
        return
    }

    $healthCheckInterval = $script:configModule | Get-Config 'recovery.healthCheckIntervalSeconds'
    $lastHealthCheck = if ($script:lastHealthCheck) { $script:lastHealthCheck } else { $script:startupTime }

    if (((Get-Date) - $lastHealthCheck).TotalSeconds -ge $healthCheckInterval) {
        $script:lastHealthCheck = Get-Date

        # Check memory usage (log only, NO forced GC - let .NET GC handle it naturally)
        $process = Get-Process -Id $PID -ErrorAction SilentlyContinue
        if ($process) {
            $memMB = $process.WorkingSet64 / 1MB
            $maxMem = 300 # MB - safety threshold (increased from 200)
            if ($memMB -gt $maxMem) {
                Write-Warning "High memory usage detected: $([math]::Round($memMB, 1)) MB (threshold: $maxMem MB)" -Module 'Core'
                # Do NOT force GC - causes stutters. .NET GC is self-tuning.
                # Only log for diagnostics.
            }
        }

        # Check module health
        if (-not $script:modulesLoaded) {
            Write-ErrorLog "Modules appear unloaded, attempting recovery" -Module 'Core'
            Initialize-Core
        }
    }
}

function Register-GameDetected {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameInfo
    )

<#
.SYNOPSIS
    Handles game detection event - transitions to Gaming Mode.

.PARAMETER GameInfo
    Hashtable containing game process information.
#>
    if ($script:appState -eq 'Gaming') {
        # Already in gaming mode, update game info
        $script:detectedGame = $GameInfo
        return
    }

    Write-Info "Game detected: $($GameInfo.ProcessName) (PID: $($GameInfo.Id))" -Module 'Core'
    Write-Info "Transitioning to Gaming Mode" -Module 'Core'

    $script:appState = 'Gaming'
    $script:detectedGame = $GameInfo

    # Notify modules
    $script:monitoringModule | On-GamingModeStarted -GameProcess $GameInfo
    $script:optimizationModule | On-GamingModeStarted -GameProcess $GameInfo
    $script:processManagerModule | On-GamingModeStarted -GameProcess $GameInfo
    $script:networkOptimizerModule | On-GamingModeStarted -GameProcess $GameInfo

    Write-Info "Gaming Mode activated" -Module 'Core'
}

function Register-GameClosed {
<#
.SYNOPSIS
    Handles game closure event - transitions to Idle Mode.
#>
    if ($script:appState -ne 'Gaming') {
        return
    }

    $gameName = if ($script:detectedGame) { $script:detectedGame.ProcessName } else { 'Unknown' }
    Write-Info "Game closed: $gameName" -Module 'Core'
    Write-Info "Transitioning to Idle Mode" -Module 'Core'

    # Notify modules
    $script:monitoringModule | On-GamingModeEnded
    $script:optimizationModule | On-GamingModeEnded
    $script:processManagerModule | On-GamingModeEnded
    $script:networkOptimizerModule | On-GamingModeEnded

    $script:appState = 'Idle'
    $script:detectedGame = $null

    Write-Info "Idle Mode activated" -Module 'Core'
}

function Register-PreGameOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$OptimizationInfo
    )

<#
.SYNOPSIS
    Handles pre-game optimization trigger (e.g., Riot Client detected).

.PARAMETER OptimizationInfo
    Hashtable containing optimization trigger reason.
#>
    $reason = $OptimizationInfo.Reason
    Write-Info "Pre-game optimization triggered: $reason" -Module 'Core'

    # Run pre-game optimization
    $script:optimizationModule | Invoke-PreGameOptimization
}

function Handle-CriticalError {
    param (
        [Parameter(Mandatory=$true)]
        [System.Exception]$Exception
    )

    $script:restartCount++
    $maxRestarts = $script:configModule | Get-Config 'recovery.maxRestartAttempts'
    $restartDelay = $script:configModule | Get-Config 'recovery.restartDelaySeconds'

    Write-ErrorLog "Critical error (attempt $($script:restartCount)/$maxRestarts): $($Exception.Message)" -Module 'Core' -Exception $Exception

    if ($script:restartCount -le $maxRestarts) {
        Write-Info "Waiting $restartDelay seconds before recovery attempt" -Module 'Core'
        Start-Sleep -Seconds $restartDelay

        # Attempt recovery
        try {
            $script:modulesLoaded = $false
            if (Initialize-Core) {
                Write-Info "Recovery successful" -Module 'Core'
                return
            }
        }
        catch {
            Write-ErrorLog "Recovery failed: $($_.Exception.Message)" -Module 'Core' -Exception $_
        }
    }

    Write-ErrorLog "Max restart attempts reached, shutting down" -Module 'Core'
    Request-Shutdown
}

function Stop-Core {
<#
.SYNOPSIS
    Stops the core engine and performs cleanup.
#>
    if ($script:appState -eq 'ShuttingDown') {
        return
    }

    $script:appState = 'ShuttingDown'
    $script:shutdownRequested = $true

    Write-Info "Shutting down Gaming Performance" -Module 'Core'

    # Cleanup modules
    try {
        if ($script:gameDetectionModule) {
            $script:gameDetectionModule | Cleanup-GameDetection
        }
        if ($script:monitoringModule) {
            $script:monitoringModule | Cleanup-Monitoring
        }
        if ($script:optimizationModule) {
            $script:optimizationModule | Cleanup-Optimizer
        }
        if ($script:processManagerModule) {
            $script:processManagerModule | Cleanup-ProcessManager
        }
        if ($script:networkOptimizerModule) {
            $script:networkOptimizerModule | Cleanup-NetworkOptimizer
        }
    }
    catch {
        Write-Warning "Error during module cleanup: $($_.Exception.Message)" -Module 'Core'
    }

    $uptime = Get-Uptime
    Write-Info "Uptime: $uptime" -Module 'Core'
    Write-Info "Shutdown complete" -Module 'Core'
}

function Get-AppState {
<#
.SYNOPSIS
    Gets the current application state.

.OUTPUTS
    System.String
#>
    return $script:appState
}

function Get-DetectedGame {
<#
.SYNOPSIS
    Gets information about the currently detected game.

.OUTPUTS
    System.Collections.Hashtable
#>
    return $script:detectedGame
}

function Request-Shutdown {
<#
.SYNOPSIS
    Requests graceful application shutdown.
#>
    $script:shutdownRequested = $true
}

function Get-Uptime {
<#
.SYNOPSIS
    Gets the application uptime.

.OUTPUTS
    System.TimeSpan
#>
    return (Get-Date) - $script:startupTime
}