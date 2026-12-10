<#
.SYNOPSIS
    Post-install script for Inno Setup installer

.DESCRIPTION
    Runs after Inno Setup copies files. Creates user configuration and
    Task Scheduler startup task. Does NOT copy files (Inno Setup handles that).

.NOTES
    Author: Gaming Performance Team
    Version: 1.1.0
#>

#Requires -RunAsAdministrator

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$installDir = $scriptDir | Split-Path -Parent  # C:\Program Files\GamingPerformance

Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "  Gaming Performance - Post-Install Setup" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host ""

# Define paths
$configDir = "$env:APPDATA\GamingPerformance"
$logsDir = Join-Path $configDir 'logs'
$startupTaskName = "GamingPerformanceStartup"
$wrapperScript = Join-Path $installDir 'scripts\startup-wrapper.ps1'

Write-Host "Installation directory: $installDir" -ForegroundColor Gray
Write-Host "Configuration directory: $configDir" -ForegroundColor Gray
Write-Host ""

# Create user config directory and logs
Write-Host "Creating user configuration directories..." -ForegroundColor Yellow
try {
    New-Item -ItemType Directory -Path $configDir -Force | Out-Null
    New-Item -ItemType Directory -Path $logsDir -Force | Out-Null
    Write-Host "  Directories created" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to create directories: $($err.Exception.Message)"
    exit 1
}

# Create default user config if not exists
$userConfigPath = Join-Path $configDir 'config.json'
$defaultConfigPath = Join-Path $installDir 'config\default.json'
if (-not (Test-Path $userConfigPath)) {
    Write-Host "`nCreating default user configuration..." -ForegroundColor Yellow
    try {
        if (Test-Path $defaultConfigPath) {
            Copy-Item -Path $defaultConfigPath -Destination $userConfigPath -Force
            Write-Host "  User configuration created from default.json" -ForegroundColor Green
        }
        else {
            Write-Warning "Default config not found at: $defaultConfigPath"
        }
    }
    catch {
        $err = $_
        Write-Warning "Failed to create user config: $($err.Exception.Message)"
    }
}
else {
    Write-Host "`nUser configuration already exists, preserving" -ForegroundColor Green
}

# Create startup wrapper script
Write-Host "`nCreating startup wrapper script..." -ForegroundColor Yellow
try {
    $wrapperContent = @"
# Gaming Performance Startup Wrapper
# Waits for system to settle before starting the optimizer

Start-Sleep -Seconds 30

# Start the main application
\$ErrorActionPreference = 'Stop'
try {
    & "$installDir\GamingPerformance.ps1" run
}
catch {
    # Log error to file
    \$err = \$_
    \$errorMsg = "Failed to start Gaming Performance: \$(\$err.Exception.Message)"
    \$logFile = "$env:APPDATA\GamingPerformance\logs\startup-error.log"
    \$timestamp = Get-Date -Format 'yyyy-MM-dd HH:mm:ss'
    "\$timestamp ERROR \$errorMsg" | Add-Content -Path \$logFile -Encoding UTF8 -ErrorAction SilentlyContinue
}
"@
    $wrapperContent | Set-Content $wrapperScript -Encoding UTF8
    Write-Host "  Startup wrapper created" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to create startup wrapper: $($err.Exception.Message)"
    exit 1
}

# Create Task Scheduler task for startup
Write-Host "`nCreating startup task..." -ForegroundColor Yellow
try {
    $action = New-ScheduledTaskAction `
        -Execute 'PowerShell.exe' `
        -Argument "-NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$wrapperScript`""

    $trigger = New-ScheduledTaskTrigger -AtLogOn -RandomDelay '00:00:30'

    $settings = New-ScheduledTaskSettingsSet `
        -AllowStartIfOnBatteries `
        -DontStopIfGoingOnBatteries `
        -StartWhenAvailable `
        -Hidden `
        -RunOnlyIfNetworkAvailable:$false

    $principal = New-ScheduledTaskPrincipal -UserId 'SYSTEM' -LogonType ServiceAccount -RunLevel Highest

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
$modules = @('Core\Core.psm1', 'GameDetection\GameDetection.psm1', 'Monitoring\SystemMonitor.psm1', 'Optimization\Optimizer.psm1', 'Config\Config.psm1', 'Logging\Logger.psm1')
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