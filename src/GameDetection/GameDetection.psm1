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

Export-ModuleMember -Function @(
    'Initialize-GameDetection',
    'Invoke-GameDetection',
    'Test-GameRunning',
    'Get-RunningGames',
    'Register-GameDetectionCallbacks',
    'Cleanup-GameDetection'
)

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
        $script:loggerModule = Import-Module -Name $loggerPath -PassThru -Force -ErrorAction Stop

        # Load configuration
        $script:knownGameProcesses = $script:configModule | Get-Config 'gameDetection.knownGameProcesses'
        $script:excludeProcesses = $script:configModule | Get-Config 'gameDetection.excludeProcesses'
        $script:minimumGameMemoryMB = $script:configModule | Get-Config 'gameDetection.minimumGameMemoryMB'
        $script:preGameOptimizationConfig = $script:configModule | Get-Config 'gameDetection.preGameOptimization'

        # Normalize to lowercase for comparison
        $script:knownGameProcesses = $script:knownGameProcesses | ForEach-Object { $_.ToLower() }
        $script:excludeProcesses = $script:excludeProcesses | ForEach-Object { $_.ToLower() }

        $script:loggerModule | Write-Info "Game detection initialized" -Module 'GameDetection'
        $script:loggerModule | Write-Debug "Known game processes: $($script:knownGameProcesses.Count)" -Module 'GameDetection'
        $script:loggerModule | Write-Debug "Excluded processes: $($script:excludeProcesses.Count)" -Module 'GameDetection'
        if ($script:preGameOptimizationConfig.enabled) {
            $script:loggerModule | Write-Info "Pre-game optimization enabled for all games" -Module 'GameDetection'
        }

        $script:initialized = $true
    }
    catch {
        if ($script:loggerModule) {
            $script:loggerModule | Write-ErrorLog "Game detection initialization failed: $($_.Exception.Message)" -Module 'GameDetection' -Exception $_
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
    Performs a single game detection scan.

.DESCRIPTION
    Enumerates processes and identifies potential games based on
    known process names, memory usage, and window titles.

.OUTPUTS
    System.Collections.Hashtable - Game info if detected, $null otherwise.
#>
    if (-not $script:initialized) {
        Initialize-GameDetection
    }

    try {
        $processes = Get-Process -ErrorAction SilentlyContinue
        $currentSnapshot = @{}

        # Track known game launchers and game processes for pre-game optimization
        $gameLauncherDetected = $false
        $gameProcessDetected = $false

        # Known launcher processes (subset of knownGameProcesses that are launchers)
        $launcherProcesses = @(
            'steam.exe', 'epicgameslauncher.exe', 'riotclientservices.exe',
            'battlenet.exe', 'origin.exe', 'uplay.exe', 'goggalaxy.exe',
            'xboxapp.exe', 'gamebar.exe', 'msedgewebview2.exe',
            'ldplayer.exe', 'dnplayer.exe', 'nox.exe', 'bluestacks.exe',
            'hd-player.exe', 'memu.exe', 'memuc.exe', 'androidemu.exe',
            'qemu-system-x86_64.exe', 'genymotion.exe', 'virtualbox.exe', 'vmware.exe'
        ) | ForEach-Object { $_.ToLower() }

        foreach ($proc in $processes) {
            try {
                $procName = $proc.ProcessName.ToLower()
                $currentSnapshot[$proc.Id] = @{
                    Id = $proc.Id
                    ProcessName = $proc.ProcessName
                    MainWindowTitle = $proc.MainWindowTitle
                    WorkingSet64 = $proc.WorkingSet64
                    StartTime = $proc.StartTime
                    CPU = $proc.TotalProcessorTime
                }

                # Check for game launcher processes (for pre-game optimization)
                if ($script:preGameOptimizationConfig.enabled) {
                    if ($launcherProcesses -contains $procName) {
                        $gameLauncherDetected = $true
                    }
                    # Check if it's a known game process (actual game, not launcher)
                    elseif ($script:knownGameProcesses -contains $procName) {
                        $memMB = $proc.WorkingSet64 / 1MB
                        if ($memMB -ge $script:minimumGameMemoryMB -or ![string]::IsNullOrEmpty($proc.MainWindowTitle)) {
                            $gameProcessDetected = $true
                        }
                    }
                }
            }
            catch {
                # Skip processes we can't access
            }
        }

        # Trigger pre-game optimization when game launcher detected
        if ($script:preGameOptimizationConfig.enabled -and $script:preGameOptimizationConfig.triggerOnGameLauncher) {
            if ($gameLauncherDetected -and -not $script:preGameOptimizationTriggered) {
                $script:loggerModule | Write-Info "Game launcher detected - triggering pre-game optimization" -Module 'GameDetection'
                if ($script:onPreGameOptimizationCallback) {
                    & $script:onPreGameOptimizationCallback @{ Reason = 'GameLauncherDetected' }
                }
                $script:preGameOptimizationTriggered = $true
            }
        }

        # Trigger pre-game optimization when actual game process detected
        if ($script:preGameOptimizationConfig.enabled -and $script:preGameOptimizationConfig.triggerOnGameProcess) {
            if ($gameProcessDetected -and -not $script:preGameOptimizationTriggered) {
                $script:loggerModule | Write-Info "Game process detected - triggering pre-game optimization" -Module 'GameDetection'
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

        # Detect new game processes
        $newGames = @()
        foreach ($proc in $currentSnapshot.Values) {
            $procNameLower = $proc.ProcessName.ToLower()

            # Skip excluded processes
            if ($script:excludeProcesses -contains $procNameLower) {
                continue
            }

            # Skip if already tracked
            if ($script:lastProcessSnapshot.ContainsKey($proc.Id)) {
                continue
            }

            # Check if it's a known game process
            $isKnownGame = $script:knownGameProcesses -contains $procNameLower

            # Check memory threshold (games typically use more memory)
            $memMB = $proc.WorkingSet64 / 1MB
            $hasHighMemory = $memMB -ge $script:minimumGameMemoryMB

            # Check for game-like window title
            $hasGameWindow = $false
            if ($proc.MainWindowTitle) {
                $titleLower = $proc.MainWindowTitle.ToLower()
                $gameKeywords = @('game', 'play', 'steam', 'epic', 'riot', 'valorant', 'battle.net', 'origin', 'uplay', 'gog', 'xbox', 'pcsx2', 'rpcs3', 'dolphin', 'citra', 'ryujinx', 'yuzu', 'ppsspp', 'retroarch', 'ldplayer', 'nox', 'bluestacks', 'memu', 'genymotion')
                foreach ($keyword in $gameKeywords) {
                    if ($titleLower -like "*$keyword*") {
                        $hasGameWindow = $true
                        break
                    }
                }
            }

            # Check if process has a visible window (most games do)
            $hasVisibleWindow = ![string]::IsNullOrEmpty($proc.MainWindowTitle)

            # Determine if this is likely a game
            $isGame = $false
            if ($isKnownGame -and ($hasHighMemory -or $hasVisibleWindow)) {
                $isGame = $true
            }
            elseif ($hasHighMemory -and $hasGameWindow -and $hasVisibleWindow) {
                $isGame = $true
            }

            if ($isGame) {
                $newGames += $proc
            }
        }

        # Update snapshot
        $script:lastProcessSnapshot = $currentSnapshot

        # Return first detected game (priority to known game processes)
        if ($newGames.Count -gt 0) {
            # Sort: known games first, then by memory usage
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
        $script:loggerModule | Write-ErrorLog "Game detection scan failed: $($_.Exception.Message)" -Module 'GameDetection' -Exception $_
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
    Gets all currently running potential games.

.OUTPUTS
    System.Collections.ArrayList
#>
    if (-not $script:initialized) {
        Initialize-GameDetection
    }

    $games = @()
    $processes = Get-Process -ErrorAction SilentlyContinue

    foreach ($proc in $processes) {
        try {
            $procNameLower = $proc.ProcessName.ToLower()

            if ($script:excludeProcesses -contains $procNameLower) {
                continue
            }

            $memMB = $proc.WorkingSet64 / 1MB
            $isKnownGame = $script:knownGameProcesses -contains $procNameLower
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
        }
        catch {
            # Skip inaccessible processes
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

    if ($script:loggerModule) {
        $script:loggerModule | Write-Info "Game detection cleaned up" -Module 'GameDetection'
    }
}