<#
.SYNOPSIS
    Pester tests for SystemMonitor module

.DESCRIPTION
    Unit tests for the System Monitoring module functionality.
#>

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent
$srcDir = Join-Path $projectDir 'src'

Import-Module (Join-Path $srcDir 'Monitoring\SystemMonitor.psm1') -Force
Import-Module (Join-Path $srcDir 'Config\Config.psm1') -Force
Import-Module (Join-Path $srcDir 'Logging\Logger.psm1') -Force

Describe "SystemMonitor Module" {
    BeforeAll {
        $logger = Get-Module Logger
        if ($logger) {
            $logger | Initialize-Logger -LogToConsole $true -LogLevel 'Debug'
        }
        Initialize-Monitoring
    }

    Context "Initialization" {
        It "Should initialize without errors" {
            $initialized = $true
            try {
                Initialize-Monitoring
            }
            catch {
                $initialized = $false
            }
            $initialized | Should -BeTrue
        }

        It "Should load configuration values" {
            $cpuInterval = Get-Variable -Scope Script -Name 'cpuCheckInterval' -ValueOnly
            $cpuInterval | Should -BeGreaterThan 0
        }
    }

    Context "Metric Retrieval" {
        It "Should get CPU usage" {
            $cpu = Get-CpuUsage
            $cpu | Should -Not -BeNullOrEmpty
            $cpu | Should -BeGreaterOrEqual 0
            $cpu | Should -BeLessOrEqual 100
        }

        It "Should get RAM usage" {
            $ram = Get-RamUsage
            $ram | Should -Not -BeNullOrEmpty
            $ram | Should -BeGreaterOrEqual 0
            $ram | Should -BeLessOrEqual 100
        }

        It "Should get GPU usage (may be 0 if not supported)" {
            $gpu = Get-GpuUsage
            $gpu | Should -Not -BeNullOrEmpty
            $gpu | Should -BeGreaterOrEqual 0
            $gpu | Should -BeLessOrEqual 100
        }

        It "Should get current metrics hashtable" {
            $metrics = Get-CurrentMetrics
            $metrics | Should -BeOfType 'System.Collections.Hashtable'
            $metrics.CpuUsage | Should -Not -BeNullOrEmpty
            $metrics.RamUsage | Should -Not -BeNullOrEmpty
            $metrics.RamTotalGB | Should -BeGreaterThan 0
            $metrics.Timestamp | Should -Not -BeNullOrEmpty
        }
    }

    Context "Mode Transitions" {
        It "Should handle Gaming Mode start" {
            $gameProcess = @{
                Id = $PID
                ProcessName = 'testgame.exe'
                MainWindowTitle = 'Test Game'
                WorkingSet64 = 500MB
                StartTime = (Get-Date).AddMinutes(-10)
            }

            On-GamingModeStarted -GameProcess $gameProcess

            $metrics = Get-CurrentMetrics
            $metrics | Should -Not -BeNullOrEmpty
        }

        It "Should handle Gaming Mode end" {
            On-GamingModeEnded
            # Should not throw
        }
    }

    Context "Monitoring Invocation" {
        It "Should invoke idle monitoring without errors" {
            Invoke-IdleMonitoring
            # Should not throw
        }

        It "Should invoke gaming monitoring without errors" {
            # First start gaming mode
            $gameProcess = @{
                Id = $PID
                ProcessName = 'testgame.exe'
                MainWindowTitle = 'Test Game'
                WorkingSet64 = 500MB
                StartTime = (Get-Date).AddMinutes(-10)
            }
            On-GamingModeStarted -GameProcess $gameProcess

            Invoke-GamingMonitoring
            # Should not throw

            On-GamingModeEnded
        }
    }

    AfterAll {
        Cleanup-Monitoring
    }
}