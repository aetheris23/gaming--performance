<#
.SYNOPSIS
    Uninstaller script for Gaming Performance

.DESCRIPTION
    Removes Gaming Performance application, startup task, and cleans up
    configuration and log files based on uninstall policy.

.NOTES
    Author: Gaming Performance Team
    Version: 1.1.0
#>

#Requires -RunAsAdministrator

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Continue'  # Continue on errors for cleanup

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent

Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "  Gaming Performance Uninstaller" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host ""

# Define paths
$installDir = "C:\Program Files\GamingPerformance"
$configDir = "$env:APPDATA\GamingPerformance"
$startupTaskName = "GamingPerformanceStartup"

# Stop running instance if any
Write-Host "Stopping any running instances..." -ForegroundColor Yellow
try {
    $processes = Get-Process -Name 'PowerShell' -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -like "*GamingPerformance*" }
    foreach ($proc in $processes) {
        try {
            Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue
            Write-Host "  Stopped process PID: $($proc.Id)" -ForegroundColor Green
        }
        catch {
            $err = $_
            Write-Warning "Failed to stop process PID $($proc.Id): $($err.Exception.Message)"
        }
    }
}
catch {
    $err = $_
    Write-Warning "Error checking for running processes: $($err.Exception.Message)"
}

# Remove startup task
Write-Host "`nRemoving startup task..." -ForegroundColor Yellow
try {
    $task = Get-ScheduledTask -TaskName $startupTaskName -ErrorAction SilentlyContinue
    if ($task) {
        Unregister-ScheduledTask -TaskName $startupTaskName -Confirm:$false -ErrorAction Stop
        Write-Host "  Startup task removed" -ForegroundColor Green
    }
    else {
        Write-Host "  No startup task found" -ForegroundColor Gray
    }
}
catch {
    $err = $_
    Write-Warning "Failed to remove startup task: $($err.Exception.Message)"
}

# Remove installation directory
Write-Host "`nRemoving installation files..." -ForegroundColor Yellow
try {
    if (Test-Path $installDir) {
        Remove-Item -Path $installDir -Recurse -Force -ErrorAction Stop
        Write-Host "  Installation directory removed" -ForegroundColor Green
    }
    else {
        Write-Host "  Installation directory not found" -ForegroundColor Gray
    }
}
catch {
    $err = $_
    Write-Warning "Failed to remove installation directory: $($err.Exception.Message)"
}

# Ask about configuration and logs
Write-Host "`nConfiguration and log files location: $configDir" -ForegroundColor Gray
Write-Host "These contain your settings and application logs." -ForegroundColor Gray

$removeConfig = $false
if ($PSCmdlet.ShouldProcess('User configuration and logs', 'Remove')) {
    $removeConfig = $true
}
else {
    # Check if running non-interactively
    $response = Read-Host "Remove configuration and logs? (y/N)"
    $removeConfig = $response -eq 'y' -or $response -eq 'Y'
}

if ($removeConfig) {
    Write-Host "`nRemoving configuration and logs..." -ForegroundColor Yellow
    try {
        if (Test-Path $configDir) {
            Remove-Item -Path $configDir -Recurse -Force -ErrorAction Stop
            Write-Host "  Configuration and logs removed" -ForegroundColor Green
        }
        else {
            Write-Host "  Configuration directory not found" -ForegroundColor Gray
        }
    }
    catch {
        $err = $_
        Write-Warning "Failed to remove configuration: $($err.Exception.Message)"
    }
}
else {
    Write-Host "`nConfiguration and logs preserved at: $configDir" -ForegroundColor Green
}

# Clean up any temporary files
Write-Host "`nCleaning temporary files..." -ForegroundColor Yellow
try {
    $tempPaths = @(
        "$env:TEMP\GamingPerformance*",
        "$env:TMP\GamingPerformance*"
    )
    foreach ($pattern in $tempPaths) {
        $items = Get-ChildItem -Path $pattern -ErrorAction SilentlyContinue
        foreach ($item in $items) {
            Remove-Item -Path $item.FullName -Recurse -Force -ErrorAction SilentlyContinue
        }
    }
    Write-Host "  Temporary files cleaned" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Warning "Failed to clean temporary files: $($err.Exception.Message)"
}

Write-Host ""
Write-Host "===========================================" -ForegroundColor Green
Write-Host "  Uninstallation Complete" -ForegroundColor Green
Write-Host "===========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Gaming Performance has been removed from your system." -ForegroundColor Gray
if (-not $removeConfig) {
    Write-Host "Your configuration and logs were preserved at:" -ForegroundColor Gray
    Write-Host "  $configDir" -ForegroundColor Gray
}
Write-Host ""