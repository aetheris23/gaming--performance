<#
.SYNOPSIS
    Pester tests for GameDetection module

.DESCRIPTION
    Unit tests for the Game Detection module functionality.
#>

$scriptDir = Split-Path $MyInvocation.MyCommand.Definition -Parent
$projectDir = Split-Path $scriptDir -Parent
$srcDir = Join-Path $projectDir 'src'

Import-Module (Join-Path $srcDir 'GameDetection\GameDetection.psm1') -Force
Import-Module (Join-Path $srcDir 'Config\Config.psm1') -Force
Import-Module (Join-Path $srcDir 'Logging\Logger.psm1') -Force

Describe "GameDetection Module" {
    BeforeAll {
        $logger = Get-Module Logger
        if ($logger) {
            $logger | Initialize-Logger -LogToConsole $true -LogLevel 'Debug'
        }
        Initialize-GameDetection
    }

    Context "Initialization" {
        It "Should initialize without errors" {
            $initialized = $true
            try {
                Initialize-GameDetection
            }
            catch {
                $initialized = $false
            }
            $initialized | Should -BeTrue
        }

        It "Should load known game processes from config" {
            $knownProcesses = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $knownProcesses | Should -Not -BeNullOrEmpty
            $knownProcesses.Count | Should -BeGreaterThan 0
        }

        It "Should load excluded processes from config" {
            $excluded = Get-Variable -Scope Script -Name 'excludeProcesses' -ValueOnly
            $excluded | Should -Not -BeNullOrEmpty
        }
    }

    Context "Game Detection" {
        It "Should return hashtable or null from Invoke-GameDetection" {
            $result = Invoke-GameDetection
            if ($result) {
                $result | Should -BeOfType 'System.Collections.Hashtable'
                $result.Id | Should -Not -BeNullOrEmpty
                $result.ProcessName | Should -Not -BeNullOrEmpty
                $result.WorkingSet64 | Should -BeGreaterThan 0
            }
            else {
                $null | Should -BeNull
            }
        }

        It "Should get running games list" {
            $games = Get-RunningGames
            $games | Should -BeOfType 'System.Collections.ArrayList'
        }

        It "Should test if game is running" {
            # Test with a known running process (PowerShell itself)
            $currentProc = Get-Process -Id $PID
            $gameInfo = @{
                Id = $currentProc.Id
                ProcessName = $currentProc.ProcessName
                WorkingSet64 = $currentProc.WorkingSet64
            }

            $result = Test-GameRunning -GameProcess $gameInfo
            $result | Should -BeTrue -Because "Current process should be running"

            # Test with invalid PID
            $fakeGame = @{ Id = 999999; ProcessName = 'fake.exe'; WorkingSet64 = 100MB }
            $result = Test-GameRunning -GameProcess $fakeGame
            $result | Should -BeFalse -Because "Fake process should not be running"
        }
    }

    Context "Process Filtering" {
        It "Should exclude system processes" {
            $excluded = Get-Variable -Scope Script -Name 'excludeProcesses' -ValueOnly
            $excluded | Should -Contain 'explorer.exe'
            $excluded | Should -Contain 'dwm.exe'
            $excluded | Should -Contain 'taskmgr.exe'
        }

        It "Should include known game launchers" {
            $known = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $known | Should -Contain 'steam.exe'
            $known | Should -Contain 'epicgameslauncher.exe'
        }
    }

    Context "Pre-Game Optimization Config" {
        It "Should have preGameOptimization config" {
            $preGameConfig = Get-Variable -Scope Script -Name 'preGameOptimizationConfig' -ValueOnly
            $preGameConfig | Should -Not -BeNullOrEmpty
            $preGameConfig.enabled | Should -BeTrue
        }
    }

    Context "Emulator and Launcher Processes" {
        It "Should include PS2 emulator (PCSX2)" {
            $known = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $known | Should -Contain 'pcsx2.exe'
            $known | Should -Contain 'pcsx2-qt.exe'
        }

        It "Should include other console emulators" {
            $known = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $known | Should -Contain 'rpcs3.exe'
            $known | Should -Contain 'dolphin.exe'
            $known | Should -Contain 'citra.exe'
            $known | Should -Contain 'ryujinx.exe'
            $known | Should -Contain 'yuzu.exe'
            $known | Should -Contain 'ppsspp.exe'
            $known | Should -Contain 'retroarch.exe'
        }

        It "Should include Android emulators" {
            $known = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $known | Should -Contain 'ldplayer.exe'
            $known | Should -Contain 'nox.exe'
            $known | Should -Contain 'bluestacks.exe'
            $known | Should -Contain 'memu.exe'
            $known | Should -Contain 'genymotion.exe'
        }

        It "Should include VM/Virtualization" {
            $known = Get-Variable -Scope Script -Name 'knownGameProcesses' -ValueOnly
            $known | Should -Contain 'virtualbox.exe'
            $known | Should -Contain 'vmware.exe'
        }
    }

    AfterAll {
        Cleanup-GameDetection
    }
}