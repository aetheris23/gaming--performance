<#
.SYNOPSIS
    Installer script for Gaming Performance

.DESCRIPTION
    Installs Gaming Performance, creates configuration, sets up Task Scheduler
    for automatic startup, and validates the installation.

.NOTES
    Author: Gaming Performance Team
    Version: 1.2.0
#>

#Requires -RunAsAdministrator

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent

Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "  Gaming Performance Installer" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host ""

# Check Windows version
$osVersion = [System.Environment]::OSVersion.Version
Write-Host "Windows Version: $osVersion" -ForegroundColor Gray

if ($osVersion.Major -lt 10) {
    Write-Error "This application requires Windows 10 or later"
    exit 1
}

# Check PowerShell version
Write-Host "PowerShell Version: $($PSVersionTable.PSVersion)" -ForegroundColor Gray
if ($PSVersionTable.PSVersion.Major -lt 5) {
    Write-Error "This application requires PowerShell 5.1 or later"
    exit 1
}

# Check architecture
$is64Bit = [Environment]::Is64BitOperatingSystem
Write-Host "Architecture: $(if ($is64Bit) { '64-bit' } else { '32-bit' })" -ForegroundColor Gray
if (-not $is64Bit) {
    Write-Error "This application requires 64-bit Windows"
    exit 1
}

# Define installation paths
$installDir = "C:\Program Files\GamingPerformance"
$configDir = "$env:APPDATA\GamingPerformance"
$logsDir = Join-Path $configDir 'logs'
$startupTaskName = "GamingPerformanceStartup"

Write-Host ""
Write-Host "Installation directory: $installDir" -ForegroundColor Gray
Write-Host "Configuration directory: $configDir" -ForegroundColor Gray

# Create directories
Write-Host "`nCreating directories..." -ForegroundColor Yellow
try {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
    New-Item -ItemType Directory -Path $configDir -Force | Out-Null
    New-Item -ItemType Directory -Path $logsDir -Force | Out-Null
    Write-Host "  Directories created" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to create directories: $($err.Exception.Message)"
    exit 1
}

# Copy application files
Write-Host "`nCopying application files..." -ForegroundColor Yellow
try {
    $filesToCopy = @(
        'GamingPerformance.ps1',
        'src',
        'config'
    )

    foreach ($item in $filesToCopy) {
        $src = Join-Path $projectDir $item
        $dst = Join-Path $installDir $item
        if (Test-Path $src) {
            if (Test-Path $dst) {
                Remove-Item -Path $dst -Recurse -Force -ErrorAction SilentlyContinue
            }
            Copy-Item -Path $src -Destination $dst -Recurse -Force
            Write-Host "  Copied: $item" -ForegroundColor Green
        }
        else {
            Write-Warning "Source not found: $src"
        }
    }
}
catch {
    $err = $_
    Write-Error "Failed to copy files: $($err.Exception.Message)"
    exit 1
}

# Create default user config if not exists
$userConfigPath = Join-Path $configDir 'config.json'
if (-not (Test-Path $userConfigPath)) {
    Write-Host "`nCreating default user configuration..." -ForegroundColor Yellow
    try {
        $defaultConfig = Get-Content (Join-Path $installDir 'config\default.json') -Raw
        $defaultConfig | Set-Content $userConfigPath -Encoding UTF8
        Write-Host "  User configuration created" -ForegroundColor Green
    }
    catch {
        $err = $_
        Write-Warning "Failed to create user config: $($err.Exception.Message)"
    }
}

# Create Task Scheduler task for startup
Write-Host "`nCreating startup task..." -ForegroundColor Yellow
try {
    # Create a wrapper script that handles startup delay
    $wrapperScript = Join-Path $installDir 'scripts\startup-wrapper.ps1'
    $wrapperContent = @"
# Gaming Performance Startup Wrapper
# Waits for system to settle before starting the optimizer

Start-Sleep -Seconds 30

# Start the main application
`$ErrorActionPreference = 'Stop'
try {
    & "$installDir\GamingPerformance.ps1" run
}
catch {
    # Log error to file (EventLog requires registered source)
    `$err = `$_
    `$errorMsg = "Failed to start Gaming Performance: \$(\$err.Exception.Message)"
    `$logFile = "$env:APPDATA\GamingPerformance\logs\startup-error.log"
    `$timestamp = Get-Date -Format 'yyyy-MM-dd HH:mm:ss'
    "`$timestamp ERROR `$errorMsg" | Add-Content -Path `$logFile -Encoding UTF8 -ErrorAction SilentlyContinue
}
"@
    $wrapperContent | Set-Content $wrapperScript -Encoding UTF8

    $action = New-ScheduledTaskAction `
        -Execute 'PowerShell.exe' `
        -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$wrapperScript`""

    # Use -RandomDelay for compatibility with Windows PowerShell 5.1
    # This adds a random delay up to 30 seconds (close to fixed 30s)
    $trigger = New-ScheduledTaskTrigger -AtLogOn -RandomDelay '00:00:30'

    $settings = New-ScheduledTaskSettingsSet `
        -AllowStartIfOnBatteries `
        -DontStopIfGoingOnBatteries `
        -StartWhenAvailable `
        -Hidden `
        -RunOnlyIfNetworkAvailable:$false

    $principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest

    # Register the task
    Register-ScheduledTask `
        -TaskName $startupTaskName `
        -Action $action `
        -Trigger $trigger `
        -Settings $settings `
        -Principal $principal `
        -Description "Gaming Performance - Automatic gaming optimizer startup" `
        -Force

    Write-Host "  Startup task created: $startupTaskName" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to create startup task: $($err.Exception.Message)"
    exit 1
}

# Validate installation
Write-Host "`nValidating installation..." -ForegroundColor Yellow
$validationPassed = $true

# Check main script
if (Test-Path (Join-Path $installDir 'GamingPerformance.ps1')) {
    Write-Host "  [OK] Main script present" -ForegroundColor Green
}
else {
    Write-Host "  [FAIL] Main script missing" -ForegroundColor Red
    $validationPassed = $false
}

# Check core modules
$modules = @('Core\Core.psm1', 'Core\ProcessManager.psm1', 'GameDetection\GameDetection.psm1', 'Monitoring\SystemMonitor.psm1', 'Optimization\Optimizer.psm1', 'Network\NetworkOptimizer.psm1', 'Config\Config.psm1', 'Logging\Logger.psm1')
foreach ($module in $modules) {
    if (Test-Path (Join-Path $installDir 'src' $module)) {
        Write-Host "  [OK] $module" -ForegroundColor Green
    }
    else {
        Write-Host "  [FAIL] $module" -ForegroundColor Red
        $validationPassed = $false
    }
}

# Check config
if (Test-Path (Join-Path $installDir 'config\default.json')) {
    Write-Host "  [OK] Default configuration" -ForegroundColor Green
}
else {
    Write-Host "  [FAIL] Default configuration" -ForegroundColor Red
    $validationPassed = $false
}

# Check startup task
$task = Get-ScheduledTask -TaskName $startupTaskName -ErrorAction SilentlyContinue
if ($task) {
    Write-Host "  [OK] Startup task registered" -ForegroundColor Green
}
else {
    Write-Host "  [FAIL] Startup task missing" -ForegroundColor Red
    $validationPassed = $false
}

Write-Host ""
if ($validationPassed) {
    Write-Host "===========================================" -ForegroundColor Green
    Write-Host "  Installation Successful!" -ForegroundColor Green
    Write-Host "===========================================" -ForegroundColor Green
    Write-Host ""
    Write-Host "Gaming Performance has been installed and will start" -ForegroundColor Gray
    Write-Host "automatically when you log into Windows." -ForegroundColor Gray
    Write-Host ""
    Write-Host "To start it now without rebooting:" -ForegroundColor Gray
    Write-Host "  PowerShell -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$installDir\GamingPerformance.ps1`" run" -ForegroundColor Gray
    Write-Host ""
    Write-Host "To test the installation:" -ForegroundColor Gray
    Write-Host "  `"$installDir\GamingPerformance.ps1`" test" -ForegroundColor Gray
    Write-Host ""
    Write-Host "To check status:" -ForegroundColor Gray
    Write-Host "  `"$installDir\GamingPerformance.ps1`" status" -ForegroundColor Gray
    exit 0
}
else {
    Write-Host "===========================================" -ForegroundColor Red
    Write-Host "  Installation Completed with Errors" -ForegroundColor Red
    Write-Host "===========================================" -ForegroundColor Red
    Write-Host ""
    Write-Host "Some components failed validation. Please check the output above." -ForegroundColor Red
    exit 1
}