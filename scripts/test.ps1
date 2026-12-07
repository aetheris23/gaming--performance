<#
.SYNOPSIS
    Test script for Gaming Performance

.DESCRIPTION
    This script runs various tests for the Gaming Performance project.

.PARAMETER TestType
    Type of tests to run: unit, integration, compatibility, performance, all. Default: all

.PARAMETER Configuration
    Build configuration. Default: Release

.PARAMETER Filter
    Test filter pattern. Default: ""

.PARAMETER Verbose
    Verbose output. Default: $false

.EXAMPLE
    .\scripts\test.ps1 -TestType unit -Verbose
    .\scripts\test.ps1 -TestType integration -Filter "game_detection"
#>

param(
    [Parameter(Mandatory=$false)]
    [ValidateSet("unit", "integration", "compatibility", "performance", "all")]
    [string]$TestType = "all",

    [Parameter(Mandatory=$false)]
    [ValidateSet("Debug", "Release")]
    [string]$Configuration = "Release",

    [Parameter(Mandatory=$false)]
    [string]$Filter = "",

    [Parameter(Mandatory=$false)]
    [bool]$Verbose = $false
)

$ErrorActionPreference = "Stop"

Write-Host "=== Gaming Performance Test Script ===" -ForegroundColor Green
Write-Host "Test Type: $TestType" -ForegroundColor Cyan
Write-Host "Configuration: $Configuration" -ForegroundColor Cyan
Write-Host "Filter: $Filter" -ForegroundColor Cyan
Write-Host "Verbose: $Verbose" -ForegroundColor Cyan

# Check if Rust is installed
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Error "Cargo is not available. Please ensure Rust is properly installed."
    exit 1
}

$baseArgs = @("test", "--workspace", "--configuration", $Configuration.ToLower())
if ($Configuration -eq "Release") {
    $baseArgs += "--release"
}

if ($Verbose) {
    $baseArgs += "--verbose"
}

if ($Filter) {
    $baseArgs += "--"
    $baseArgs += $Filter
}

$exitCode = 0

function RunTests {
    param([string]$Name, [string[]]$Args)

    Write-Host "`n=== Running $Name Tests ===" -ForegroundColor Yellow
    $result = cargo @Args
    if ($LASTEXITCODE -ne 0) {
        Write-Error "$Name tests failed!"
        return $false
    }
    Write-Host "$Name tests passed!" -ForegroundColor Green
    return $true
}

# Run tests based on type
switch ($TestType) {
    "unit" {
        $success = RunTests "Unit" @($baseArgs + "--lib")
        if (-not $success) { $exitCode = 1 }
    }
    "integration" {
        $success = RunTests "Integration" @($baseArgs + "--test" + "integration")
        if (-not $success) { $exitCode = 1 }
    }
    "compatibility" {
        $success = RunTests "Compatibility" @($baseArgs + "--test" + "compatibility")
        if (-not $success) { $exitCode = 1 }
    }
    "performance" {
        $success = RunTests "Performance" @($baseArgs + "--test" + "performance")
        if (-not $success) { $exitCode = 1 }
    }
    "all" {
        $success = RunTests "Unit" @($baseArgs + "--lib")
        if (-not $success) { $exitCode = 1 }

        $success = RunTests "Integration" @($baseArgs + "--test" + "integration")
        if (-not $success) { $exitCode = 1 }

        $success = RunTests "Compatibility" @($baseArgs + "--test" + "compatibility")
        if (-not $success) { $exitCode = 1 }

        $success = RunTests "Performance" @($baseArgs + "--test" + "performance")
        if (-not $success) { $exitCode = 1 }
    }
}

# Run clippy for linting
Write-Host "`n=== Running Clippy ===" -ForegroundColor Yellow
$clippyArgs = @("clippy", "--workspace", "--configuration", $Configuration.ToLower(), "--", "-D", "warnings")
if ($Configuration -eq "Release") {
    $clippyArgs = @("clippy", "--workspace", "--release", "--", "-D", "warnings")
}
cargo @clippyArgs
if ($LASTEXITCODE -ne 0) {
    Write-Error "Clippy found issues!"
    $exitCode = 1
} else {
    Write-Host "Clippy passed!" -ForegroundColor Green
}

# Run rustfmt check
Write-Host "`n=== Checking Format ===" -ForegroundColor Yellow
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) {
    Write-Error "Format check failed! Run 'cargo fmt --all' to fix."
    $exitCode = 1
} else {
    Write-Host "Format check passed!" -ForegroundColor Green
}

# Run cargo audit if available
if (Get-Command cargo-audit -ErrorAction SilentlyContinue) {
    Write-Host "`n=== Running Security Audit ===" -ForegroundColor Yellow
    cargo audit
    if ($LASTEXITCODE -ne 0) {
        Write-Warning "Security audit found vulnerabilities!"
    } else {
        Write-Host "Security audit passed!" -ForegroundColor Green
    }
}

Write-Host "`n=== Test Summary ===" -ForegroundColor Green
if ($exitCode -eq 0) {
    Write-Host "All checks passed!" -ForegroundColor Green
} else {
    Write-Host "Some checks failed!" -ForegroundColor Red
}

exit $exitCode