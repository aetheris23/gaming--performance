# GameDetection.psm1 - Game Detection Module
# Automatically detects running games and identifies game processes

<#
.SYNOPSIS
    Game detection module for Gaming Performance.

.DESCRIPTION
    Monitors Windows processes to identify game applications,
    detects game startup and shutdown events, and provides
    game process information to the core engine.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:configModule = $null
$script:loggerModule = $null
$script:knownGameProcesses = @()
$script:excludeProcesses = @()
$script:minimumGameMemoryMB = 100
$script:lastProcessSnapshot = @{}
$script:onGameDetectedCallback = $null
$script:onGameClosedCallback = $null
$script:onPreGameOptimizationCallback = $null
$script:preGameOptimizationConfig = $null
$script:preGameOptimizationTriggered = $false
$script:initialized = $false

function Initialize-GameDetection {
<#
.SYNOPSIS
    Initializes the game detection module.

.DESCRIPTION
    Loads configuration, sets up known game process lists,
    and prepares detection logic.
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
        $script:knownGameProcesses = $script:configModule | Get-Config 'gameDetection.knownGameProcesses'
        $script:excludeProcesses = $script:configModule | Get-Config 'gameDetection.excludeProcesses'
        $script:minimumGameMemoryMB = $script:configModule | Get-Config 'gameDetection.minimumGameMemoryMB'
        $script:preGameOptimizationConfig = $script:configModule | Get-Config 'gameDetection.preGameOptimization'

        # Normalize to lowercase for comparison
        $script:knownGameProcesses = $script:knownGameProcesses | ForEach-Object { $_.ToLower() }
        $script:excludeProcesses = $script:excludeProcesses | ForEach-Object { $_.ToLower() }

        Write-Info "Game detection initialized" -Module 'GameDetection'
        Write-Debug "Known game processes: $($script:knownGameProcesses.Count)" -Module 'GameDetection'
        Write-Debug "Excluded processes: $($script:excludeProcesses.Count)" -Module 'GameDetection'
        if ($script:preGameOptimizationConfig.enabled) {
            Write-Info "Pre-game optimization enabled for all games" -Module 'GameDetection'
        }

        $script:initialized = $true
    }
    catch {
        if ($script:loggerModule) {
            Write-ErrorLog "Game detection initialization failed: $($_.Exception.Message)" -Module 'GameDetection' -Exception $_
        }
        throw
    }
}

function Register-GameDetectionCallbacks {
    param (
        [scriptblock]$OnGameDetected,
        [scriptblock]$OnGameClosed,
        [scriptblock]$OnPreGameOptimization
    )

<#
.SYNOPSIS
    Registers callbacks for game detection events.

.PARAMETER OnGameDetected
    Scriptblock to invoke when a game is detected. Receives game info hashtable.

.PARAMETER OnGameClosed
    Scriptblock to invoke when a game closes.

.PARAMETER OnPreGameOptimization
    Scriptblock to invoke when pre-game optimization should run (e.g., Riot Client detected).
#>
    $script:onGameDetectedCallback = $OnGameDetected
    $script:onGameClosedCallback = $OnGameClosed
    $script:onPreGameOptimizationCallback = $OnPreGameOptimization
}

function Invoke-GameDetection {
<#
.SYNOPSIS
    Performs a lightweight game detection scan.

.DESCRIPTION
    Checks only known game processes by name to avoid full process enumeration.
    Uses targeted Get-Process -Name queries which are far lighter than enumerating all processes.

.OUTPUTS
    System.Collections.Hashtable - Game info if detected, $null otherwise.
#>
    if (-not $script:initialized) {
        Initialize-GameDetection
    }

    try {
        # Track known game launchers and game processes for pre-game optimization
        $gameLauncherDetected = $false
        $gameProcessDetected = $false

        # Known launcher processes (subset of knownGameProcesses that are launchers)
        $launcherProcesses = @(
            'steam', 'epicgameslauncher', 'riotclientservices',
            'battlenet', 'origin', 'uplay', 'goggalaxy',
            'xboxapp', 'gamebar', 'msedgewebview2',
            'ldplayer', 'dnplayer', 'nox', 'bluestacks',
            'hd-player', 'memu', 'memuc', 'androidemu',
            'qemu-system-x86_64', 'genymotion', 'virtualbox', 'vmware'
        )

        # Check launchers first (lightweight - just check if process exists)
        if ($script:preGameOptimizationConfig.enabled) {
            foreach ($launcher in $launcherProcesses) {
                $proc = Get-Process -Name $launcher -ErrorAction SilentlyContinue
                if ($proc) {
                    $gameLauncherDetected = $true
                    $proc.Dispose()
                    break
                }
            }
        }

        # Check for actual game processes (only known game processes, not all processes)
        $newGames = @()
        if ($script:preGameOptimizationConfig.enabled -or $true) {
            foreach ($gameProcName in $script:knownGameProcesses) {
                # Skip launchers (already checked above)
                if ($launcherProcesses -contains $gameProcName) {
                    continue
                }

                $procs = Get-Process -Name $gameProcName -ErrorAction SilentlyContinue
                if ($procs) {
                    foreach ($proc in $procs) {
                        try {
                            $memMB = $proc.WorkingSet64 / 1MB
                            $hasHighMemory = $memMB -ge $script:minimumGameMemoryMB
                            $hasVisibleWindow = ![string]::IsNullOrEmpty($proc.MainWindowTitle)

                            if ($hasHighMemory -or $hasVisibleWindow) {
                                $gameProcessDetected = $true
                                $newGames += @{
                                    Id = $proc.Id
                                    ProcessName = $proc.ProcessName
                                    MainWindowTitle = $proc.MainWindowTitle
                                    WorkingSet64 = $proc.WorkingSet64
                                    StartTime = $proc.StartTime
                                }
                            }
                            $proc.Dispose()
                        }
                        catch {
                            # Skip inaccessible processes
                        }
                    }
                }
            }
        }

        # Trigger pre-game optimization when game launcher detected
        if ($script:preGameOptimizationConfig.enabled -and $script:preGameOptimizationConfig.triggerOnGameLauncher) {
            if ($gameLauncherDetected -and -not $script:preGameOptimizationTriggered) {
                Write-Info "Game launcher detected - triggering pre-game optimization" -Module 'GameDetection'
                if ($script:onPreGameOptimizationCallback) {
                    & $script:onPreGameOptimizationCallback @{ Reason = 'GameLauncherDetected' }
                }
                $script:preGameOptimizationTriggered = $true
            }
        }

        # Trigger pre-game optimization when actual game process detected
        if ($script:preGameOptimizationConfig.enabled -and $script:preGameOptimizationConfig.triggerOnGameProcess) {
            if ($gameProcessDetected -and -not $script:preGameOptimizationTriggered) {
                Write-Info "Game process detected - triggering pre-game optimization" -Module 'GameDetection'
                if ($script:onPreGameOptimizationCallback) {
                    & $script:onPreGameOptimizationCallback @{ Reason = 'GameProcessDetected' }
                }
                $script:preGameOptimizationTriggered = $true
            }
        }

        # Reset trigger when no game launcher or game process is running
        if (-not $gameLauncherDetected -and -not $gameProcessDetected) {
            $script:preGameOptimizationTriggered = $false
        }

        # Return first detected game (priority to known game processes, then by memory)
        if ($newGames.Count -gt 0) {
            $sorted = $newGames | Sort-Object @{
                Expression = { $script:knownGameProcesses -contains $_.ProcessName.ToLower() }
                Descending = $true
            }, @{
                Expression = { $_.WorkingSet64 }
                Descending = $true
            }

            $game = $sorted[0]
            return @{
                Id = $game.Id
                ProcessName = $game.ProcessName
                MainWindowTitle = $game.MainWindowTitle
                WorkingSet64 = $game.WorkingSet64
                StartTime = $game.StartTime
                DetectedAt = Get-Date
            }
        }

        return $null
    }
    catch {
        Write-ErrorLog "Game detection scan failed: $($_.Exception.Message)" -Module 'GameDetection' -Exception $_
        return $null
    }
}

function Test-GameRunning {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess
    )

<#
.SYNOPSIS
    Tests if a previously detected game is still running.

.PARAMETER GameProcess
    The game process hashtable returned by Invoke-GameDetection.

.OUTPUTS
    System.Boolean
#>
    try {
        $proc = Get-Process -Id $GameProcess.Id -ErrorAction SilentlyContinue
        if ($null -eq $proc) {
            return $false
        }

        # Verify it's still the same process (not recycled PID)
        if ($proc.ProcessName -ne $GameProcess.ProcessName) {
            return $false
        }

        # Check if process is responsive
        if ($proc.HasExited) {
            return $false
        }

        return $true
    }
    catch {
        return $false
    }
}

function Get-RunningGames {
<#
.SYNOPSIS
    Gets all currently running potential games (lightweight version).

.OUTPUTS
    System.Collections.ArrayList
#>
    if (-not $script:initialized) {
        Initialize-GameDetection
    }

    $games = @()

    foreach ($gameProcName in $script:knownGameProcesses) {
        $procs = Get-Process -Name $gameProcName -ErrorAction SilentlyContinue
        if ($procs) {
            foreach ($proc in $procs) {
                try {
                    $procNameLower = $proc.ProcessName.ToLower()

                    if ($script:excludeProcesses -contains $procNameLower) {
                        continue
                    }

                    $memMB = $proc.WorkingSet64 / 1MB
                    $isKnownGame = $true
                    $hasHighMemory = $memMB -ge $script:minimumGameMemoryMB
                    $hasVisibleWindow = ![string]::IsNullOrEmpty($proc.MainWindowTitle)

                    if (($isKnownGame -and $hasHighMemory) -or ($hasHighMemory -and $hasVisibleWindow)) {
                        $games += @{
                            Id = $proc.Id
                            ProcessName = $proc.ProcessName
                            MainWindowTitle = $proc.MainWindowTitle
                            WorkingSet64 = $proc.WorkingSet64
                            StartTime = $proc.StartTime
                            MemoryMB = [math]::Round($memMB, 1)
                            IsKnownGame = $isKnownGame
                        }
                    }
                    $proc.Dispose()
                }
                catch {
                    # Skip inaccessible processes
                }
            }
        }
    }

    return $games
}

function Cleanup-GameDetection {
<#
.SYNOPSIS
    Cleans up game detection resources.
#>
    $script:lastProcessSnapshot.Clear()
    $script:onGameDetectedCallback = $null
    $script:onGameClosedCallback = $null
    $script:initialized = $false

    Write-Info "Game detection cleaned up" -Module 'GameDetection'
}

Export-ModuleMember -Function @(
    'Initialize-GameDetection',
    'Invoke-GameDetection',
    'Test-GameRunning',
    'Get-RunningGames',
    'Register-GameDetectionCallbacks',
    'Cleanup-GameDetection'
)