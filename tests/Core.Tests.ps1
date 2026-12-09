<#
.SYNOPSIS
    Pester tests for Core module

.DESCRIPTION
    Unit tests for the Core engine module functionality.
#>

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent
$srcDir = Join-Path $projectDir 'src'

# Import modules
Import-Module (Join-Path $srcDir 'Core\Core.psm1') -Force
Import-Module (Join-Path $srcDir 'Config\Config.psm1') -Force
Import-Module (Join-Path $srcDir 'Logging\Logger.psm1') -Force

Describe "Core Module" {
    BeforeAll {
        # Initialize logger for tests
        $logger = Get-Module Logger
        if ($logger) {
            $logger | Initialize-Logger -LogToConsole $true -LogLevel 'Debug'
        }
    }

    Context "Configuration" {
        It "Should load default configuration" {
            $config = Get-Config ''
            $config | Should -Not -BeNullOrEmpty
            $config.application | Should -Not -BeNullOrEmpty
            $config.application.version | Should -Not -BeNullOrEmpty
        }

        It "Should have all required sections" {
            $requiredSections = @('application', 'gameDetection', 'monitoring', 'optimization', 'logging', 'startup', 'recovery')
            foreach ($section in $requiredSections) {
                $config = Get-Config $section
                $config | Should -Not -BeNullOrEmpty -Because "Missing required section: $section"
            }
        }

        It "Should get specific config values" {
            $interval = Get-Config 'gameDetection.checkIntervalSeconds'
            $interval | Should -BeGreaterThan 0
            $interval | Should -BeLessThan 300
        }

        It "Should validate configuration" {
            $result = Test-ConfigValid
            $result | Should -BeTrue
        }
    }

    Context "Core Initialization" {
        It "Should initialize successfully" {
            $result = Initialize-Core
            $result | Should -BeTrue
        }

        It "Should report correct initial state" {
            $state = Get-AppState
            $state | Should -Be 'Idle'
        }

        It "Should have no detected game initially" {
            $game = Get-DetectedGame
            $game | Should -BeNullOrEmpty
        }

        It "Should track uptime" {
            $uptime = Get-Uptime
            $uptime | Should -Not -BeNullOrEmpty
            $uptime.TotalSeconds | Should -BeGreaterThan 0
        }

        AfterAll {
            Stop-Core
        }
    }

    Context "State Management" {
        BeforeAll {
            Initialize-Core
        }

        It "Should transition to Gaming Mode on game detection" {
            $gameInfo = @{
                Id = 1234
                ProcessName = 'testgame.exe'
                MainWindowTitle = 'Test Game'
                WorkingSet64 = 500MB
                StartTime = (Get-Date).AddMinutes(-10)
                DetectedAt = Get-Date
            }

            Register-GameDetected $gameInfo

            $state = Get-AppState
            $state | Should -Be 'Gaming'

            $detected = Get-DetectedGame
            $detected | Should -Not -BeNullOrEmpty
            $detected.ProcessName | Should -Be 'testgame.exe'
        }

        It "Should transition back to Idle Mode on game close" {
            Register-GameClosed

            $state = Get-AppState
            $state | Should -Be 'Idle'

            $detected = Get-DetectedGame
            $detected | Should -BeNullOrEmpty
        }

        It "Should handle pre-game optimization trigger" {
            $optInfo = @{ Reason = 'RiotClientDetected' }
            Register-PreGameOptimization $optInfo
            # Should not throw
        }

        AfterAll {
            Stop-Core
        }
    }

    Context "Shutdown" {
        It "Should request shutdown gracefully" {
            Initialize-Core
            Request-Shutdown
            $state = Get-AppState
            $state | Should -Be 'ShuttingDown'
            Stop-Core
        }
    }
}