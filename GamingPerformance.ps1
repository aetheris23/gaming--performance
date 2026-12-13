<#
.SYNOPSIS
    Gaming Performance - Automatic Windows Gaming Optimizer

.DESCRIPTION
    A lightweight, automatic Windows gaming optimizer that runs in the background,
    detects running games, and applies safe system optimizations.

.NOTES
    Author: Gaming Performance Team
    Version: 1.2.0
    Requires: Windows PowerShell 5.1 or PowerShell 7.x
#>

param(
    [Parameter(Position = 0)]
    [ValidateSet('run', 'install', 'uninstall', 'test', 'status')]
    [string]$Command = 'run',

    [switch]$Help,
    [switch]$Version,
    [switch]$VerboseOutput,
    [switch]$DebugOutput
)

# Prevent running in restricted environments
if ($PSVersionTable.PSVersion.Major -lt 5) {
    Write-Error "This script requires PowerShell 5.1 or later"
    exit 1
}

# Set strict mode for better error handling
Set-StrictMode -Version Latest

# Error handling preference
$ErrorActionPreference = 'Stop'

# Get script directory
$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$srcDir = Join-Path $scriptDir 'src'

# Import logger module first (required for Core module)
$loggerPath = Join-Path $srcDir 'Logging\Logger.psm1'
if (-not (Test-Path $loggerPath)) {
    Write-Error "Logger module not found at: $loggerPath"
    exit 1
}

try {
    Import-Module -Name $loggerPath -Force -ErrorAction Stop
    Initialize-Logger -LogToConsole $VerboseOutput
}
catch {
    Write-Error "Failed to load logger module: $($_.Exception.Message)"
    exit 1
}

# Import core module
$corePath = Join-Path $srcDir 'Core\Core.psm1'
if (-not (Test-Path $corePath)) {
    Write-Error "Core module not found at: $corePath"
    exit 1
}

try {
    $coreModule = Import-Module -Name $corePath -PassThru -Force -ErrorAction Stop
}
catch {
    Write-Error "Failed to load core module: $($_.Exception.Message)"
    exit 1
}

# Parse command line arguments
$command = $Command
$showHelp = $false
$showVersion = $false

if ($Help) { $showHelp = $true }
if ($Version) { $showVersion = $true }

function Show-Help {
    @"
Gaming Performance v1.1.0 - Automatic Windows Gaming Optimizer

USAGE:
    GamingPerformance.ps1 [COMMAND] [OPTIONS]

COMMANDS:
    run         Run the optimizer (default)
    install     Install and configure startup
    uninstall   Remove application and startup task
    test        Run self-test and diagnostics
    status      Show current application status

OPTIONS:
    -Help, -h       Show this help message
    -Version, -v    Show version information
    -Verbose        Enable verbose output
    -Debug          Enable debug logging

EXAMPLES:
    GamingPerformance.ps1 run
    GamingPerformance.ps1 install
    GamingPerformance.ps1 test -Verbose

The application runs silently in the background after installation.
No GUI is displayed during normal operation.

Core Principle: Install Once. Run Silently. Optimize Automatically. Play Normally.
"@
}

function Show-Version {
    $version = $coreModule | Get-Config 'application.version'
    $name = $coreModule | Get-Config 'application.name'
    Write-Host "$name v$version"
    Write-Host "PowerShell: $($PSVersionTable.PSVersion)"
    Write-Host "OS: $([System.Environment]::OSVersion.Version)"
}

function Run-Test {
    param([bool]$VerboseOutput)

    Write-Host "Running Gaming Performance self-test..." -ForegroundColor Cyan

    $tests = @()
    $passed = 0
    $failed = 0

    # Test 1: Configuration loading
    try {
        # Import Config module explicitly
        $configPath = Join-Path $srcDir 'Config\Config.psm1'
        $configMod = Import-Module -Name $configPath -PassThru -Force
        & $configMod Initialize-Config
        $config = & $configMod Get-Config ''
        if ($config -and $config.application) {
            $tests += @{ Name = 'Configuration Loading'; Result = 'PASS'; Detail = "Version: $($config.application.version)" }
            $passed++
        }
        else {
            $tests += @{ Name = 'Configuration Loading'; Result = 'FAIL'; Detail = 'Config object invalid' }
            $failed++
        }
    }
    catch {
        $tests += @{ Name = 'Configuration Loading'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Test 2: Logger initialization
    try {
        $loggerPath = Join-Path $srcDir 'Logging\Logger.psm1'
        $logger = Import-Module -Name $loggerPath -PassThru -Force
        & $logger Initialize-Logger -LogToConsole $VerboseOutput
        & $logger Write-Info "Logger test message" -Module 'Test'
        $tests += @{ Name = 'Logger Initialization'; Result = 'PASS'; Detail = 'Logger functional' }
        $passed++
    }
    catch {
        $tests += @{ Name = 'Logger Initialization'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Test 3: Game Detection
    try {
        $gdPath = Join-Path $srcDir 'GameDetection\GameDetection.psm1'
        $gd = Import-Module -Name $gdPath -PassThru -Force
        & $gd Initialize-GameDetection
        $games = & $gd Get-RunningGames
        $count = if ($games -is [array]) { $games.Count } elseif ($null -eq $games) { 0 } else { 1 }
        $tests += @{ Name = 'Game Detection'; Result = 'PASS'; Detail = "Found $count potential games" }
        $passed++
    }
    catch {
        $tests += @{ Name = 'Game Detection'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Test 4: System Monitoring
    try {
        $monPath = Join-Path $srcDir 'Monitoring\SystemMonitor.psm1'
        $mon = Import-Module -Name $monPath -PassThru -Force
        & $mon Initialize-Monitoring
        $cpu = & $mon Get-CpuUsage
        $ram = & $mon Get-RamUsage
        $gpu = & $mon Get-GpuUsage
        $tests += @{ Name = 'System Monitoring'; Result = 'PASS'; Detail = "CPU: $cpu%, RAM: $ram%, GPU: $gpu%" }
        $passed++
    }
    catch {
        $tests += @{ Name = 'System Monitoring'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Test 5: Optimizer
    try {
        $optPath = Join-Path $srcDir 'Optimization\Optimizer.psm1'
        $opt = Import-Module -Name $optPath -PassThru -Force
        & $opt Initialize-Optimizer
        $tests += @{ Name = 'Optimizer'; Result = 'PASS'; Detail = 'Optimizer initialized' }
        $passed++
    }
    catch {
        $tests += @{ Name = 'Optimizer'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Test 6: Core Initialization
    try {
        if (& $coreModule Initialize-Core) {
            $state = & $coreModule Get-AppState
            $tests += @{ Name = 'Core Initialization'; Result = 'PASS'; Detail = "State: $state" }
            $passed++
            & $coreModule Stop-Core
        }
        else {
            $tests += @{ Name = 'Core Initialization'; Result = 'FAIL'; Detail = 'Initialize-Core returned false' }
            $failed++
        }
    }
    catch {
        $tests += @{ Name = 'Core Initialization'; Result = 'FAIL'; Detail = $_.Exception.Message }
        $failed++
    }

    # Output results
    Write-Host ""
    Write-Host "Test Results:" -ForegroundColor Cyan
    Write-Host "=============" -ForegroundColor Cyan

    foreach ($test in $tests) {
        $color = if ($test.Result -eq 'PASS') { 'Green' } else { 'Red' }
        Write-Host "  [$($test.Result)] $($test.Name)" -ForegroundColor $color -NoNewline
        Write-Host " - $($test.Detail)"
    }

    Write-Host ""
    Write-Host "Summary: $passed passed, $failed failed" -ForegroundColor (if ($failed -eq 0) { 'Green' } else { 'Red' })

    return $failed -eq 0
}

function Run-Install {
    Write-Host "Installing Gaming Performance..." -ForegroundColor Cyan

    $installScript = Join-Path $scriptDir 'scripts\install.ps1'
    if (Test-Path $installScript) {
        & $installScript
    }
    else {
        Write-Error "Install script not found: $installScript"
        exit 1
    }
}

function Run-Uninstall {
    Write-Host "Uninstalling Gaming Performance..." -ForegroundColor Cyan

    $uninstallScript = Join-Path $scriptDir 'scripts\uninstall.ps1'
    if (Test-Path $uninstallScript) {
        & $uninstallScript
    }
    else {
        Write-Error "Uninstall script not found: $uninstallScript"
        exit 1
    }
}

function Run-Status {
    Write-Host "Gaming Performance Status" -ForegroundColor Cyan
    Write-Host "=========================" -ForegroundColor Cyan

    try {
        if (& $coreModule Initialize-Core) {
            $state = & $coreModule Get-AppState
            $uptime = & $coreModule Get-Uptime
            $game = & $coreModule Get-DetectedGame

            Write-Host "State: $state"
            Write-Host "Uptime: $($uptime.ToString('hh\:mm\:ss'))"

            if ($game) {
                Write-Host "Current Game: $($game.ProcessName) (PID: $($game.Id))"
                Write-Host "Window Title: $($game.MainWindowTitle)"
                Write-Host "Memory: $([math]::Round($game.WorkingSet64 / 1MB, 1)) MB"
            }
            else {
                Write-Host "Current Game: None"
            }

            $metrics = $null
            try {
                $monPath = Join-Path $srcDir 'Monitoring\SystemMonitor.psm1'
                $mon = Import-Module -Name $monPath -PassThru -Force
                & $mon Initialize-Monitoring
                $metrics = & $mon Get-CurrentMetrics
            }
            catch { }

            if ($metrics) {
                Write-Host "CPU Usage: $($metrics.CpuUsage)%"
                Write-Host "RAM Usage: $($metrics.RamUsage)%"
                Write-Host "GPU Usage: $($metrics.GpuUsage)%"
                Write-Host "Background Processes: $($metrics.BackgroundProcessCount)"
            }

            & $coreModule Stop-Core
        }
        else {
            Write-Host "Application not running" -ForegroundColor Yellow
        }
    }
    catch {
        Write-Error "Failed to get status: $($_.Exception.Message)"
    }
}

# Main execution
$exitCode = 0
try {
    switch ($command) {
        'run' {
            if ($showHelp) { Show-Help; exit 0 }
            if ($showVersion) { Show-Version; exit 0 }

            Write-Host "Starting Gaming Performance..." -ForegroundColor Green
            Write-Host "Press Ctrl+C to stop" -ForegroundColor Gray

            # Initialize and start core
            if (& $coreModule Initialize-Core) {
                & $coreModule Start-Core
            }
            else {
                Write-Error "Failed to initialize core"
                $exitCode = 1
            }
        }
        'install' { Run-Install }
        'uninstall' { Run-Uninstall }
        'test' { $result = Run-Test -VerboseOutput $VerboseOutput; if (-not $result) { $exitCode = 1 } }
        'status' { Run-Status }
        default {
            Show-Help
            $exitCode = 1
        }
    }
}
catch {
    if ($_.Exception.Message -like "*OperationStopped*") {
        # Ctrl+C pressed, clean exit
        exit 0
    }
    Write-Error "Fatal error: $($_.Exception.Message)"
    if ($DebugOutput) {
        Write-Error $_.ScriptStackTrace
    }
    $exitCode = 1
}
finally {
    # Ensure cleanup
    try {
        & $coreModule Stop-Core
    }
    catch { }
    exit $exitCode
}