<#
.SYNOPSIS
    Package script for Gaming Performance

.DESCRIPTION
    This script creates distribution packages (ZIP and installer) for Gaming Performance.

.PARAMETER Version
    Version string for the package. Default: reads from Cargo.toml

.PARAMETER BuildDir
    Directory containing built binaries. Default: ./target/release

.PARAMETER OutputDir
    Output directory for packages. Default: ./dist

.PARAMETER SignTool
    Path to signtool.exe for code signing. Optional.

.PARAMETER CertificateThumbprint
    Certificate thumbprint for code signing. Optional.

.EXAMPLE
    .\scripts\package.ps1 -Version "1.0.0" -BuildDir "target/release" -OutputDir "dist"
#>

param(
    [Parameter(Mandatory=$false)]
    [string]$Version = "",

    [Parameter(Mandatory=$false)]
    [string]$BuildDir = "target/release",

    [Parameter(Mandatory=$false)]
    [string]$OutputDir = "dist",

    [Parameter(Mandatory=$false)]
    [string]$SignTool = "",

    [Parameter(Mandatory=$false)]
    [string]$CertificateThumbprint = ""
)

$ErrorActionPreference = "Stop"

Write-Host "=== Gaming Performance Package Script ===" -ForegroundColor Green

# Read version from Cargo.toml if not provided
if (-not $Version) {
    $cargoToml = Get-Content "Cargo.toml" -Raw
    if ($cargoToml -match 'version\s*=\s*"([^"]+)"') {
        $Version = $matches[1]
    } else {
        Write-Error "Could not determine version from Cargo.toml"
        exit 1
    }
}

Write-Host "Version: $Version" -ForegroundColor Cyan
Write-Host "Build Directory: $BuildDir" -ForegroundColor Cyan
Write-Host "Output Directory: $OutputDir" -ForegroundColor Cyan

# Create output directory
if (-not (Test-Path $OutputDir)) {
    New-Item -ItemType Directory -Path $OutputDir | Out-Null
}

# Verify build directory exists
if (-not (Test-Path $BuildDir)) {
    Write-Error "Build directory not found: $BuildDir"
    exit 1
}

# Define files to package
$packageFiles = @(
    "gaming-performance-service.exe",
    "gaming-performance-agent.exe",
    "gaming-performance-installer.exe"
)

$missingFiles = @()
foreach ($file in $packageFiles) {
    $path = Join-Path $BuildDir $file
    if (-not (Test-Path $path)) {
        $missingFiles += $file
    }
}

if ($missingFiles.Count -gt 0) {
    Write-Error "Missing files: $($missingFiles -join ', ')"
    exit 1
}

# Create staging directory
$stagingDir = Join-Path $OutputDir "staging"
if (Test-Path $stagingDir) {
    Remove-Item -Recurse -Force $stagingDir
}
New-Item -ItemType Directory -Path $stagingDir | Out-Null

# Copy binaries to staging
Write-Host "`nCopying binaries to staging..." -ForegroundColor Yellow
foreach ($file in $packageFiles) {
    $src = Join-Path $BuildDir $file
    $dst = Join-Path $stagingDir $file
    Copy-Item $src $dst -Force
    Write-Host "  Copied: $file" -ForegroundColor Green
}

# Copy configuration files
$configFiles = @(
    "crates/config/default_config.toml"
)

foreach ($file in $configFiles) {
    if (Test-Path $file) {
        $dst = Join-Path $stagingDir (Split-Path $file -Leaf)
        Copy-Item $file $dst -Force
        Write-Host "  Copied config: $file" -ForegroundColor Green
    }
}

# Copy documentation
$docFiles = @(
    "README.md",
    "LICENSE",
    "CHANGELOG.md"
)

foreach ($file in $docFiles) {
    if (Test-Path $file) {
        $dst = Join-Path $stagingDir $file
        Copy-Item $file $dst -Force
        Write-Host "  Copied doc: $file" -ForegroundColor Green
    }
}

# Copy shaders if they exist
$shaderDirs = @(
    "shaders/upscaling",
    "shaders/sharpening",
    "shaders/frame_generation"
)

foreach ($dir in $shaderDirs) {
    if (Test-Path $dir) {
        $dst = Join-Path $stagingDir $dir
        Copy-Item $dir $dst -Recurse -Force
        Write-Host "  Copied shaders: $dir" -ForegroundColor Green
    }
}

# Create version file
$versionInfo = @"
Gaming Performance Version: $Version
Build Date: $(Get-Date -Format "yyyy-MM-dd HH:mm:ss")
Build Configuration: Release
"@
Set-Content -Path (Join-Path $stagingDir "VERSION.txt") -Value $versionInfo -Encoding UTF8

# Sign binaries if signtool provided
if ($SignTool -and $CertificateThumbprint) {
    Write-Host "`nSigning binaries..." -ForegroundColor Yellow
    foreach ($file in $packageFiles) {
        $path = Join-Path $stagingDir $file
        & $SignTool sign /tr http://timestamp.digicert.com /td sha256 /fd sha256 /sha1 $CertificateThumbprint $path
        if ($LASTEXITCODE -eq 0) {
            Write-Host "  Signed: $file" -ForegroundColor Green
        } else {
            Write-Warning "  Failed to sign: $file"
        }
    }
}

# Create ZIP package
Write-Host "`nCreating ZIP package..." -ForegroundColor Yellow
$zipName = "GamingPerformance-$Version-windows-x64.zip"
$zipPath = Join-Path $OutputDir $zipName

if (Test-Path $zipPath) {
    Remove-Item $zipPath
}

Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory($stagingDir, $zipPath)
Write-Host "Created: $zipPath" -ForegroundColor Green

# Create installer using Inno Setup if available
$innoSetupPath = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (-not (Test-Path $innoSetupPath)) {
    $innoSetupPath = "${env:ProgramFiles}\Inno Setup 6\ISCC.exe"
}

if (Test-Path $innoSetupPath) {
    Write-Host "`nCreating installer with Inno Setup..." -ForegroundColor Yellow
    $issPath = "installer/setup.iss"
    if (Test-Path $issPath) {
        $installerName = "GamingPerformance-$Version-Setup.exe"
        $installerPath = Join-Path $OutputDir $installerName

        # Pass version as define to Inno Setup
        & $innoSetupPath /Q /O$OutputDir /F$installerName /DMyAppVersion=$Version $issPath
        if ($LASTEXITCODE -eq 0) {
            Write-Host "Created: $installerPath" -ForegroundColor Green
        } else {
            Write-Warning "Inno Setup compilation failed"
        }
    } else {
        Write-Warning "Inno Setup script not found: $issPath"
    }
} else {
    Write-Warning "Inno Setup not found. Skipping installer creation."
    Write-Host "Install Inno Setup from https://jrsoftware.org/isinfo.php" -ForegroundColor Gray
}

# Cleanup staging
Remove-Item -Recurse -Force $stagingDir

# Generate SHA256 checksums
Write-Host "`nGenerating checksums..." -ForegroundColor Yellow
$checksumFile = Join-Path $OutputDir "SHA256SUMS.txt"
$checksums = @()
foreach ($file in Get-ChildItem $OutputDir -File | Where-Object { $_.Extension -in @(".zip", ".exe") }) {
    $hash = Get-FileHash -Algorithm SHA256 $file.FullName
    $checksums += "$($hash.Hash)  $($file.Name)"
}
Set-Content -Path $checksumFile -Value ($checksums -join "`n") -Encoding UTF8
Write-Host "Checksums saved to: $checksumFile" -ForegroundColor Green

Write-Host "`n=== Packaging Completed Successfully ===" -ForegroundColor Green
Write-Host "Output directory: $OutputDir" -ForegroundColor Cyan
Write-Host "Files created:" -ForegroundColor Cyan
Get-ChildItem $OutputDir -File | ForEach-Object { Write-Host "  $($_.Name) ($([math]::Round($_.Length/1MB, 2)) MB)" }