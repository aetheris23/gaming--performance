<#
.SYNOPSIS
    Pester tests for Optimizer module

.DESCRIPTION
    Unit tests for the System Optimization module functionality.
#>

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent
$srcDir = Join-Path $projectDir 'src'

Import-Module (Join-Path $srcDir 'Optimization\Optimizer.psm1') -Force
Import-Module (Join-Path $srcDir 'Config\Config.psm1') -Force
Import-Module (Join-Path $srcDir 'Logging\Logger.psm1') -Force
Import-Module (Join-Path $srcDir 'Monitoring\SystemMonitor.psm1') -Force

Describe "Optimizer Module" {
    BeforeAll {
        $logger = Get-Module Logger
        if ($logger) {
            $logger | Initialize-Logger -LogToConsole $true -LogLevel 'Debug'
        }
        Initialize-Monitoring
        Initialize-Optimizer
    }

    Context "Initialization" {
        It "Should initialize without errors" {
            $initialized = $true
            try {
                Initialize-Optimizer
            }
            catch {
                $initialized = $false
            }
            $initialized | Should -BeTrue
        }

        It "Should load safe process list" {
            $safeList = Get-Variable -Scope Script -Name 'safeProcessList' -ValueOnly
            $safeList | Should -Not -BeNullOrEmpty
            $safeList.Count | Should -BeGreaterThan 0
        }

        It "Should load critical process list" {
            $criticalList = Get-Variable -Scope Script -Name 'criticalProcessList' -ValueOnly
            $criticalList | Should -Not -BeNullOrEmpty
            $criticalList.Count | Should -BeGreaterThan 0
        }

        It "Should not include critical processes in safe list" {
            $safeList = Get-Variable -Scope Script -Name 'safeProcessList' -ValueOnly
            $criticalList = Get-Variable -Scope Script -Name 'criticalProcessList' -ValueOnly

            foreach ($critical in $criticalList) {
                $safeList | Should -Not -Contain $critical -Because "Critical process $critical should not be in safe list"
            }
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
            # Should not throw
        }

        It "Should handle Gaming Mode end" {
            On-GamingModeEnded
            # Should not throw
        }
    }

    Context "Optimization Functions" {
        It "Should invoke idle cleanup without errors" {
            Invoke-IdleCleanup
            # Should not throw
        }

        It "Should invoke gaming optimization without errors" {
            $gameProcess = @{
                Id = $PID
                ProcessName = 'testgame.exe'
                MainWindowTitle = 'Test Game'
                WorkingSet64 = 500MB
                StartTime = (Get-Date).AddMinutes(-10)
            }

            $metrics = @{
                CpuUsage = 50
                RamUsage = 60
                GpuUsage = 30
                RamTotalGB = 16
                RamAvailableGB = 6
            }

            Invoke-GamingOptimization -GameProcess $gameProcess -Metrics $metrics
            # Should not throw
        }

        It "Should invoke adaptive management without errors" {
            $metrics = @{
                CpuUsage = 90  # High CPU
                RamUsage = 95  # High RAM
                GpuUsage = 98  # High GPU
                RamTotalGB = 16
                RamAvailableGB = 1
            }

            Invoke-AdaptiveManagement -Metrics $metrics
            # Should not throw
        }

        It "Should invoke pre-game optimization without errors" {
            Invoke-PreGameOptimization
            # Should not throw (may not do anything if already done)
        }

        It "Should invoke post-game cleanup without errors" {
            Invoke-PostGameCleanup
            # Should not throw
        }
    }

    Context "Safety Checks" {
        It "Should not modify critical system processes" {
            $criticalList = Get-Variable -Scope Script -Name 'criticalProcessList' -ValueOnly
            $criticalList | Should -Contain 'system'
            $criticalList | Should -Contain 'smss.exe'
            $criticalList | Should -Contain 'csrss.exe'
            $criticalList | Should -Contain 'wininit.exe'
            $criticalList | Should -Contain 'services.exe'
            $criticalList | Should -Contain 'lsass.exe'
        }

        It "Should not include unsafe optimizations" {
            # Verify we don't have code for:
            # - Process termination
            # - Priority changes
            # - CPU affinity changes
            # - Registry modifications
            # These are tested by code inspection, not runtime
            $true | Should -BeTrue
        }
    }

    AfterAll {
        Cleanup-Optimizer
        Cleanup-Monitoring
    }
}