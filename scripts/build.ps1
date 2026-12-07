<#
.SYNOPSIS
    Build script for Gaming Performance

.DESCRIPTION
    This script builds the Gaming Performance project in release mode,
    runs tests, and prepares the output for packaging.

.PARAMETER Configuration
    Build configuration (Debug or Release). Default: Release

.PARAMETER RunTests
    Whether to run tests after building. Default: $true

.PARAMETER OutputDir
    Output directory for build artifacts. Default: ./target/release

.EXAMPLE
    .\scripts\build.ps1 -Configuration Release -RunTests $true
#>

param(
    [Parameter(Mandatory=$false)]
    [ValidateSet("Debug", "Release")]
    [string]$Configuration = "Release",

    [Parameter(Mandatory=$false)]
    [bool]$RunTests = $true,

    [Parameter(Mandatory=$false)]
    [string]$OutputDir = "target/release"
)

$ErrorActionPreference = "Stop"

Write-Host "=== Gaming Performance Build Script ===" -ForegroundColor Green
Write-Host "Configuration: $Configuration" -ForegroundColor Cyan
Write-Host "Run Tests: $RunTests" -ForegroundColor Cyan
Write-Host "Output Directory: $OutputDir" -ForegroundColor Cyan

# Check if Rust is installed
if (-not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Error "Rust is not installed. Please install Rust from https://rustup.rs/"
    exit 1
}

# Check if cargo is available
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Cargo is not available. Please ensure Rust is properly installed."
    exit 1
}

# Show Rust version
$rustVersion = rustc --version
Write-Host "Rust Version: $rustVersion" -ForegroundColor Gray

# Build the project
Write-Host "`nBuilding project..." -ForegroundColor Yellow
$buildArgs = @("build", "--workspace", "--configuration", $Configuration.ToLower())
if ($Configuration -eq "Release") {
    $buildArgs += "--release"
}

$buildResult = cargo @buildArgs
if ($LASTEXITCODE -ne 0) {
    Write-Error "Build failed!"
    exit 1
}
Write-Host "Build successful!" -ForegroundColor Green

# Run tests if requested
if ($RunTests) {
    Write-Host "`nRunning tests..." -ForegroundColor Yellow
    $testArgs = @("test", "--workspace", "--configuration", $Configuration.ToLower())
    if ($Configuration -eq "Release") {
        $testArgs += "--release"
    }

    $testResult = cargo @testArgs
    if ($LASTEXITCODE -ne 0) {
        Write-Error "Tests failed!"
        exit 1
    }
    Write-Host "All tests passed!" -ForegroundColor Green
}

# Verify binaries exist
Write-Host "`nVerifying binaries..." -ForegroundColor Yellow
$binaries = @(
    "gaming-performance-service.exe",
    "gaming-performance-agent.exe",
    "gaming-performance-installer.exe"
)

$allFound = $true
foreach ($binary in $binaries) {
    $path = Join-Path $OutputDir $binary
    if (Test-Path $path) {
        Write-Host "  Found: $binary" -ForegroundColor Green
    } else {
        Write-Warning "  Missing: $binary (expected at $path)"
        $allFound = $false
    }
}

if (-not $allFound) {
    Write-Error "Some binaries are missing!"
    exit 1
}

Write-Host "`n=== Build Completed Successfully ===" -ForegroundColor Green
Write-Host "Output directory: $OutputDir" -ForegroundColor Cyan