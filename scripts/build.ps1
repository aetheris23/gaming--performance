<#
.SYNOPSIS
    Build script for Gaming Performance

.DESCRIPTION
    Creates distribution packages (ZIP and Inno Setup installer) for Gaming Performance.

.NOTES
    Author: Gaming Performance Team
    Version: 1.1.0
#>

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent
$buildDir = Join-Path $projectDir 'build'
$distDir = Join-Path $projectDir 'dist'

# Get version from config
$configPath = Join-Path $projectDir 'config\default.json'
$version = '1.1.0'
if (Test-Path $configPath) {
    try {
        $config = Get-Content $configPath -Raw | ConvertFrom-Json
        $version = $config.application.version
    }
    catch { $err = $_ }
}

Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "  Gaming Performance Build Script" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "Version: $version" -ForegroundColor Gray
Write-Host ""

# Clean previous builds
Write-Host "Cleaning previous builds..." -ForegroundColor Yellow
if (Test-Path $buildDir) {
    Remove-Item -Path $buildDir -Recurse -Force
}
if (Test-Path $distDir) {
    Remove-Item -Path $distDir -Recurse -Force
}
New-Item -ItemType Directory -Path $buildDir -Force | Out-Null
New-Item -ItemType Directory -Path $distDir -Force | Out-Null

# Prepare build directory structure
$packageDir = Join-Path $buildDir "GamingPerformance-$version"
$packageInstallDir = Join-Path $packageDir 'GamingPerformance'

Write-Host "Preparing package files..." -ForegroundColor Yellow
try {
    # Copy application structure
    $itemsToCopy = @(
        'GamingPerformance.ps1',
        'src',
        'config',
        'README.md',
        'LICENSE'
    )

    foreach ($item in $itemsToCopy) {
        $src = Join-Path $projectDir $item
        $dst = Join-Path $packageInstallDir $item
        if (Test-Path $src) {
            Copy-Item -Path $src -Destination $dst -Recurse -Force
        }
        else {
            Write-Warning "Source not found: $item"
        }
    }

    # Create a simple start script for the package
    $startScript = @"
@echo off
title Gaming Performance
powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "%~dp0GamingPerformance.ps1" run
"@
    $startScript | Set-Content (Join-Path $packageInstallDir 'Start-GamingPerformance.bat') -Encoding ASCII

    Write-Host "  Package files prepared" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to prepare package: $($err.Exception.Message)"
    exit 1
}

# Create ZIP package
Write-Host "`nCreating ZIP package..." -ForegroundColor Yellow
try {
    $zipPath = Join-Path $distDir "GamingPerformance-$version-windows-x64.zip"
    Compress-Archive -Path $packageDir -DestinationPath $zipPath -Force -ErrorAction Stop
    $zipSize = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
    Write-Host "  Created: $zipPath ($zipSize MB)" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Error "Failed to create ZIP: $($err.Exception.Message)"
    exit 1
}

# Check for Inno Setup (version 7+)
$innoSetupPaths = @(
    'C:\Program Files (x86)\Inno Setup 7\ISCC.exe',
    'C:\Program Files\Inno Setup 7\ISCC.exe',
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
)

$innoSetupPath = $null
foreach ($path in $innoSetupPaths) {
    if (Test-Path $path) {
        $innoSetupPath = $path
        break
    }
}

$innoScriptPath = Join-Path $projectDir 'installer\setup.iss'
if ($innoSetupPath -and Test-Path $innoScriptPath) {
    Write-Host "`nCreating Inno Setup installer..." -ForegroundColor Yellow
    try {
        # Update version in ISS script
        $issContent = Get-Content $innoScriptPath -Raw
        $issContent = $issContent -replace '#define MyAppVersion ".*"', "#define MyAppVersion `"$version`""
        $issContent | Set-Content $innoScriptPath -Encoding UTF8

        # Run Inno Setup compiler
        $output = & $innoSetupPath $innoScriptPath 2>&1
        $exitCode = $LASTEXITCODE

        if ($exitCode -eq 0) {
            $exePath = Join-Path $projectDir 'installer\Output\GamingPerformance-Setup.exe'
            if (Test-Path $exePath) {
                $finalExePath = Join-Path $distDir "GamingPerformance-$version-windows-x64-setup.exe"
                Copy-Item -Path $exePath -Destination $finalExePath -Force
                $exeSize = [math]::Round((Get-Item $finalExePath).Length / 1MB, 2)
                Write-Host "  Created: $finalExePath ($exeSize MB)" -ForegroundColor Green
            }
            else {
                Write-Warning "Inno Setup output not found at expected location"
            }
        }
        else {
            Write-Warning "Inno Setup compilation failed with exit code $exitCode"
            Write-Host $output
        }
    }
    catch {
        $err = $_
        Write-Warning "Inno Setup build failed: $($err.Exception.Message)"
    }
}
else {
    if (-not $innoSetupPath) {
        Write-Host "`nInno Setup not found, skipping EXE installer creation" -ForegroundColor Gray
        Write-Host "  Install Inno Setup 7+ on Windows to enable EXE installer creation" -ForegroundColor Gray
        Write-Host "  Note: EXE installer cannot be built on Linux/macOS" -ForegroundColor Gray
    }
    else {
        Write-Warning "Inno Setup script not found: $innoScriptPath"
    }
}

# Generate checksums
Write-Host "`nGenerating checksums..." -ForegroundColor Yellow
try {
    $checksumFile = Join-Path $distDir "CHECKSUMS.txt"
    $checksums = @()

    Get-ChildItem -Path $distDir -Filter '*.zip' -File | ForEach-Object {
        $sha256 = Get-FileHash -Path $_.FullName -Algorithm SHA256
        $checksums += "$($sha256.Hash)  $($_.Name)"
    }

    Get-ChildItem -Path $distDir -Filter '*.exe' -File | ForEach-Object {
        $sha256 = Get-FileHash -Path $_.FullName -Algorithm SHA256
        $checksums += "$($sha256.Hash)  $($_.Name)"
    }

    $checksums -join "`n" | Set-Content $checksumFile -Encoding UTF8
    Write-Host "  Checksums saved to: $checksumFile" -ForegroundColor Green
}
catch {
    $err = $_
    Write-Warning "Failed to generate checksums: $($err.Exception.Message)"
}

# Summary
Write-Host ""
Write-Host "===========================================" -ForegroundColor Green
Write-Host "  Build Complete" -ForegroundColor Green
Write-Host "===========================================" -ForegroundColor Green
Write-Host ""
Write-Host "Distribution files in: $distDir" -ForegroundColor Gray
Get-ChildItem -Path $distDir -File | ForEach-Object {
    $size = [math]::Round($_.Length / 1MB, 2)
    Write-Host "  $($_.Name) ($size MB)" -ForegroundColor Gray
}
Write-Host ""