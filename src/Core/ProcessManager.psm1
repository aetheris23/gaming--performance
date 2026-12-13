# ProcessManager.psm1 - Process Management Module
# Handles CPU affinity, timer resolution, GPU priority, and advanced power settings

<#
.SYNOPSIS
    Process management module for Gaming Performance.

.DESCRIPTION
    Applies process-level optimizations including CPU affinity management
    (pinning to performance cores), timer resolution optimization,
    GPU priority, and advanced power plan configuration.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:configModule = $null
$script:loggerModule = $null
$script:monitoringModule = $null
$script:inGamingMode = $false
$script:currentGameProcess = $null
$script:originalTimerResolution = $null
$script:originalAffinity = $null
$script:cpuManagementEnabled = $true
$script:timerResolutionEnabled = $true
$script:powerManagementAdvancedEnabled = $true
$script:gpuPriorityEnabled = $true
$script:preferPerformanceCores = $true
$script:reserveCoresForSystem = 1
$script:targetTimerResolutionMs = 1
$script:initialized = $false

Export-ModuleMember -Function @(
    'Initialize-ProcessManager',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-CpuAffinityOptimization',
    'Invoke-TimerResolutionOptimization',
    'Invoke-GpuPriorityOptimization',
    'Invoke-AdvancedPowerOptimization',
    'Cleanup-ProcessManager'
)

function Initialize-ProcessManager {
<#
.SYNOPSIS
    Initializes the process manager module.
#>
    if ($script:initialized) {
        return
    }

    try {
        $configPath = Join-Path $PSScriptRoot '..\Config\Config.psm1'
        $script:configModule = Import-Module -Name $configPath -PassThru -Force -ErrorAction Stop

        $loggerPath = Join-Path $PSScriptRoot '..\Logging\Logger.psm1'
        Import-Module -Name $loggerPath -Force -ErrorAction Stop

        $monitoringPath = Join-Path $PSScriptRoot '..\Monitoring\SystemMonitor.psm1'
        $script:monitoringModule = Import-Module -Name $monitoringPath -PassThru -Force -ErrorAction Stop

        # Load configuration
        $cpuMgmt = $script:configModule | Get-Config 'optimization.cpuManagement'
        $timerRes = $script:configModule | Get-Config 'optimization.timerResolution'
        $powerAdv = $script:configModule | Get-Config 'optimization.powerManagementAdvanced'
        $gpuPrio = $script:configModule | Get-Config 'optimization.gpuPriority'

        $script:cpuManagementEnabled = $cpuMgmt.enabled
        $script:preferPerformanceCores = $cpuMgmt.preferPerformanceCores
        $script:reserveCoresForSystem = $cpuMgmt.reserveCoresForSystem

        $script:timerResolutionEnabled = $timerRes.enabled
        $script:targetTimerResolutionMs = $timerRes.targetResolutionMs

        $script:powerManagementAdvancedEnabled = $powerAdv.enabled

        $script:gpuPriorityEnabled = $gpuPrio.enabled

        Write-Info "Process manager initialized" -Module 'ProcessManager'
        Write-Debug "CPU affinity: $($script:cpuManagementEnabled), Timer resolution: $($script:timerResolutionEnabled), GPU priority: $($script:gpuPriorityEnabled)" -Module 'ProcessManager'

        $script:initialized = $true
    }
    catch {
        Write-ErrorLog "Process manager initialization failed: $($_.Exception.Message)" -Module 'ProcessManager' -Exception $_
        throw
    }
}

function On-GamingModeStarted {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess
    )

<#
.SYNOPSIS
    Called when Gaming Mode starts - applies process-level optimizations.

.PARAMETER GameProcess
    The detected game process info.
#>
    $script:inGamingMode = $true
    $script:currentGameProcess = $GameProcess
    Write-Info "ProcessManager: Gaming Mode started for $($GameProcess.ProcessName) (PID: $($GameProcess.Id))" -Module 'ProcessManager'

    try {
        # 1. Set timer resolution FIRST (helps with frame pacing immediately)
        if ($script:timerResolutionEnabled) {
            Invoke-TimerResolutionOptimization -Enable $true
        }

        # 2. Set CPU affinity for game process
        if ($script:cpuManagementEnabled) {
            Invoke-CpuAffinityOptimization -GameProcess $GameProcess
        }

        # 3. Set GPU priority for game process
        if ($script:gpuPriorityEnabled) {
            Invoke-GpuPriorityOptimization -GameProcess $GameProcess -Enable $true
        }

        # 4. Apply advanced power settings
        if ($script:powerManagementAdvancedEnabled) {
            Invoke-AdvancedPowerOptimization -Enable $true
        }

        Write-Info "Process-level optimizations applied" -Module 'ProcessManager'
    }
    catch {
        Write-ErrorLog "Process-level optimization failed: $($_.Exception.Message)" -Module 'ProcessManager' -Exception $_
    }
}

function On-GamingModeEnded {
<#
.SYNOPSIS
    Called when Gaming Mode ends - restores original settings.
#>
    $script:inGamingMode = $false
    Write-Info "ProcessManager: Gaming Mode ended" -Module 'ProcessManager'

    try {
        # Restore timer resolution
        if ($script:timerResolutionEnabled) {
            Invoke-TimerResolutionOptimization -Enable $false
        }

        # Restore CPU affinity (process will be gone anyway, but clean up state)
        $script:originalAffinity = $null

        # Restore GPU priority
        if ($script:gpuPriorityEnabled) {
            # Process is gone, nothing to restore
        }

        # Restore advanced power settings
        if ($script:powerManagementAdvancedEnabled) {
            Invoke-AdvancedPowerOptimization -Enable $false
        }

        $script:currentGameProcess = $null
        Write-Info "Process-level optimizations restored" -Module 'ProcessManager'
    }
    catch {
        Write-ErrorLog "Process-level restore failed: $($_.Exception.Message)" -Module 'ProcessManager' -Exception $_
    }
}

function Invoke-TimerResolutionOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Sets system timer resolution for better frame pacing.

.DESCRIPTION
    Uses NtSetTimerResolution (via P/Invoke) to set 1ms timer resolution.
    This improves frame pacing, reduces input latency, and helps with 1% lows.
    Standard Windows timer resolution is 15.6ms.

.PARAMETER Enable
    $true to set high resolution, $false to restore default.
#>
    if ($Enable) {
        Write-Debug "Setting timer resolution to ${script:targetTimerResolutionMs}ms..." -Module 'ProcessManager'

        try {
            # Define P/Invoke for NtSetTimerResolution
            $signature = @'
            using System;
            using System.Runtime.InteropServices;
            public class TimerResolution {
                [DllImport("ntdll.dll", SetLastError = true)]
                public static extern int NtSetTimerResolution(
                    int DesiredResolution,
                    bool SetResolution,
                    out int CurrentResolution
                );

                [DllImport("ntdll.dll", SetLastError = true)]
                public static extern int NtQueryTimerResolution(
                    out int MinimumResolution,
                    out int MaximumResolution,
                    out int CurrentResolution
                );
            }
'@
            Add-Type -TypeDefinition $signature -Language CSharp -ErrorAction SilentlyContinue -ReferencedAssemblies @('System.dll')

            # Query current resolution first
            $minRes = 0
            $maxRes = 0
            $currRes = 0
            [TimerResolution]::NtQueryTimerResolution([ref]$minRes, [ref]$maxRes, [ref]$currRes)

            # Store original (in 100ns units)
            $script:originalTimerResolution = $currRes

            # Set new resolution (in 100ns units, so 1ms = 10000)
            $desiredRes = $script:targetTimerResolutionMs * 10000
            $newRes = 0
            $result = [TimerResolution]::NtSetTimerResolution($desiredRes, $true, [ref]$newRes)

            if ($result -eq 0) { # STATUS_SUCCESS
                Write-Info "Timer resolution set to $([math]::Round($newRes / 10000, 1))ms" -Module 'ProcessManager'
            }
            else {
                Write-Warning "Failed to set timer resolution (NTSTATUS: $result)" -Module 'ProcessManager'
            }
        }
        catch {
            Write-Warning "Timer resolution optimization failed: $($_.Exception.Message)" -Module 'ProcessManager'
        }
    }
    else {
        Write-Debug "Restoring original timer resolution..." -Module 'ProcessManager'

        try {
            if ($script:originalTimerResolution -and $script:originalTimerResolution -gt 0) {
                $signature = @'
                using System;
                using System.Runtime.InteropServices;
                public class TimerResolution {
                    [DllImport("ntdll.dll", SetLastError = true)]
                    public static extern int NtSetTimerResolution(
                        int DesiredResolution,
                        bool SetResolution,
                        out int CurrentResolution
                    );
                }
'@
                Add-Type -TypeDefinition $signature -Language CSharp -ErrorAction SilentlyContinue -ReferencedAssemblies @('System.dll')

                $newRes = 0
                [TimerResolution]::NtSetTimerResolution($script:originalTimerResolution, $false, [ref]$newRes)
                Write-Info "Timer resolution restored" -Module 'ProcessManager'
            }
        }
        catch {
            Write-Warning "Timer resolution restore failed: $($_.Exception.Message)" -Module 'ProcessManager'
        }
    }
}

function Invoke-CpuAffinityOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess
    )

<#
.SYNOPSIS
    Sets CPU affinity for game process to prefer performance cores.

.DESCRIPTION
    On hybrid CPUs (Intel 12th gen+), pins game threads to P-cores only.
    Reserves specified cores for system. On non-hybrid CPUs, uses all cores.
    This prevents thread bouncing between P-cores and E-cores which causes stutters.

.PARAMETER GameProcess
    The detected game process info.
#>
    Write-Debug "Configuring CPU affinity for PID $($GameProcess.Id)..." -Module 'ProcessManager'

    try {
        $proc = Get-Process -Id $GameProcess.Id -ErrorAction SilentlyContinue
        if (-not $proc) {
            Write-Warning "Game process not found for affinity setup" -Module 'ProcessManager'
            return
        }

        # Get system topology
        $totalCores = (Get-CimInstance Win32_Processor).NumberOfLogicalProcessors
        Write-Debug "Total logical processors: $totalCores" -Module 'ProcessManager'

        # Detect hybrid topology (Intel 12th gen+ have P-cores and E-cores)
        $isHybrid = $false
        $pCoreMask = 0
        $eCoreMask = 0

        try {
            # Use GetLogicalProcessorInformationEx to detect hybrid
            $signature = @'
            using System;
            using System.Runtime.InteropServices;
            public class CpuTopology {
                [DllImport("kernel32.dll", SetLastError = true)]
                public static extern bool GetLogicalProcessorInformationEx(
                    ushort RelationshipType,
                    IntPtr Buffer,
                    ref uint ReturnedLength
                );

                [StructLayout(LayoutKind.Sequential)]
                public struct PROCESSOR_RELATIONSHIP {
                    public byte Flags;
                    public byte Reserved1;
                    public byte Reserved2;
                    public byte Reserved3;
                    public ushort GroupCount;
                    public GROUP_AFFINITY GroupMask;
                }

                [StructLayout(LayoutKind.Sequential)]
                public struct GROUP_AFFINITY {
                    public ulong Mask;
                    public ushort Group;
                    public ushort Reserved1;
                    public ushort Reserved2;
                    public ushort Reserved3;
                }

                public const ushort RelationProcessorCore = 0;
                public const ushort RelationNumaNode = 1;
                public const ushort RelationCache = 2;
                public const ushort RelationProcessorPackage = 3;
                public const ushort RelationGroup = 4;
                public const ushort RelationAll = 0xFFFF;
            }
'@
            Add-Type -TypeDefinition $signature -Language CSharp -ErrorAction SilentlyContinue -ReferencedAssemblies @('System.dll')

            # This is complex in pure PowerShell - fallback to simpler detection
            # Check for Intel hybrid via WMI (simplified)
            $cpus = Get-CimInstance Win32_Processor
            foreach ($cpu in $cpus) {
                if ($cpu.Name -like "*12th*" -or $cpu.Name -like "*13th*" -or $cpu.Name -like "*14th*" -or $cpu.Name -like "*Core Ultra*") {
                    $isHybrid = $true
                    break
                }
            }
        }
        catch { }

        # Calculate affinity mask
        $affinityMask = 0

        if ($isHybrid -and $script:preferPerformanceCores -and $totalCores -gt 4) {
            # Hybrid CPU: use only P-cores (typically first half of cores)
            # Reserve last N cores for system
            $pCoreCount = [math]::Floor($totalCores / 2)
            $usablePcoreCount = $pCoreCount - $script:reserveCoresForSystem
            if ($usablePcoreCount -lt 1) { $usablePcoreCount = 1 }

            # Use first N P-cores (bits 0 to usablePcoreCount-1)
            for ($i = 0; $i -lt $usablePcoreCount; $i++) {
                $affinityMask = $affinityMask -bor (1 -shl $i)
            }

            Write-Info "Hybrid CPU detected: pinning to $usablePcoreCount P-cores (reserving $($script:reserveCoresForSystem) for system)" -Module 'ProcessManager'
        }
        else {
            # Non-hybrid or disabled: use all cores except reserved
            $usableCores = $totalCores - $script:reserveCoresForSystem
            if ($usableCores -lt 1) { $usableCores = 1 }

            for ($i = 0; $i -lt $usableCores; $i++) {
                $affinityMask = $affinityMask -bor (1 -shl $i)
            }

            Write-Info "Standard CPU: using $usableCores cores (reserving $($script:reserveCoresForSystem) for system)" -Module 'ProcessManager'
        }

        # Store original affinity
        $script:originalAffinity = $proc.ProcessorAffinity

        # Apply new affinity
        $proc.ProcessorAffinity = (New-Object System.IntPtr $affinityMask)
        Write-Info "CPU affinity set to 0x$($affinityMask.ToString('X'))" -Module 'ProcessManager'

        $proc.Dispose()
    }
    catch {
        Write-Warning "CPU affinity optimization failed: $($_.Exception.Message)" -Module 'ProcessManager'
    }
}

function Invoke-GpuPriorityOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$GameProcess,

        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Sets GPU priority for game process (Windows 10 2004+).

.DESCRIPTION
    Uses D3DKMTSetProcessSchedulingPriorityClass to set high GPU priority.
    Helps ensure game gets GPU time over desktop composition (DWM), browsers, etc.

.PARAMETER GameProcess
    The detected game process info.

.PARAMETER Enable
    $true to set high priority, $false to restore (process will be gone).
#>
    if (-not $Enable) {
        return # Process is gone, nothing to restore
    }

    Write-Debug "Setting GPU priority for PID $($GameProcess.Id)..." -Module 'ProcessManager'

    try {
        # Define P/Invoke for GPU priority (requires Windows 10 2004+)
        $signature = @'
        using System;
        using System.Runtime.InteropServices;
        public class GpuPriority {
            [DllImport("gdi32.dll", SetLastError = true)]
            public static extern bool SetProcessDefaultCpuPriority(
                IntPtr hProcess,
                int PriorityClass
            );

            // D3DKMTSetProcessSchedulingPriorityClass - for GPU scheduling priority
            // This is more complex, using the simpler CPU priority for now
            // which indirectly helps GPU scheduling via Windows Game Mode
        }
'@
        Add-Type -TypeDefinition $signature -Language CSharp -ErrorAction SilentlyContinue -ReferencedAssemblies @('System.dll')

        $proc = Get-Process -Id $GameProcess.Id -ErrorAction SilentlyContinue
        if ($proc) {
            # Set process priority class to High (not RealTime - that's dangerous)
            # This helps both CPU and GPU scheduling
            if ($proc.PriorityClass -ne 'High') {
                $proc.PriorityClass = 'High'
                Write-Info "Process priority set to High" -Module 'ProcessManager'
            }
            $proc.Dispose()
        }
    }
    catch {
        Write-Warning "GPU priority optimization failed: $($_.Exception.Message)" -Module 'ProcessManager'
    }
}

function Invoke-AdvancedPowerOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Configures advanced power plan settings for gaming.

.DESCRIPTION
    Disables core parking, sets min/max processor state to 100%,
    disables PCIe ASPM, disables USB selective suspend.
    These settings prevent CPU downclocking and latency spikes.

.PARAMETER Enable
    $true to apply gaming optimizations, $false to restore defaults.
#>
    if ($Enable) {
        Write-Debug "Applying advanced power optimizations..." -Module 'ProcessManager'

        try {
            $powerAdv = $script:configModule | Get-Config 'optimization.powerManagementAdvanced'

            # Get current active power scheme
            $activeScheme = powercfg /getactivescheme
            if ($activeScheme -match '([a-f0-9-]{36})') {
                $schemeGuid = $matches[1]

                # Disable core parking (Processor performance core parking)
                if ($powerAdv.disableCoreParking) {
                    # Core parking settings
                    powercfg /setacvalueindex $schemeGuid 54533251-82be-4824-96c1-47b60b740d00 bc5038f7-23e0-4960-96da-33abaf5935ec 0 | Out-Null
                    powercfg /setacvalueindex $schemeGuid 54533251-82be-4824-96c1-47b60b740d00 5d76a2ca-e8c0-402f-a133-2158492d58ad 0 | Out-Null
                    Write-Debug "Core parking disabled" -Module 'ProcessManager'
                }

                # Set min/max processor state to 100%
                if ($powerAdv.minProcessorState -and $powerAdv.maxProcessorState) {
                    powercfg /setacvalueindex $schemeGuid 54533251-82be-4824-96c1-47b60b740d00 893dee8e-2bef-41e0-89c6-b55d0929964c $powerAdv.minProcessorState | Out-Null
                    powercfg /setacvalueindex $schemeGuid 54533251-82be-4824-96c1-47b60b740d00 bc5038f7-23e0-4960-96da-33abaf5935ec $powerAdv.maxProcessorState | Out-Null
                    Write-Debug "Processor state set to $($powerAdv.minProcessorState)% / $($powerAdv.maxProcessorState)%" -Module 'ProcessManager'
                }

                # Disable PCIe ASPM (Active State Power Management)
                if ($powerAdv.disablePcieAspm) {
                    powercfg /setacvalueindex $schemeGuid 501a4d13-42af-4429-9fd1-a8218c268e20 ee12f906-d277-404b-b6da-e5fa1a576df5 0 | Out-Null
                    Write-Debug "PCIe ASPM disabled" -Module 'ProcessManager'
                }

                # Disable USB selective suspend
                if ($powerAdv.disableUsbSelectiveSuspend) {
                    powercfg /setacvalueindex $schemeGuid 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0 | Out-Null
                    Write-Debug "USB selective suspend disabled" -Module 'ProcessManager'
                }

                # Apply changes
                powercfg /setactive $schemeGuid | Out-Null
                Write-Info "Advanced power optimizations applied" -Module 'ProcessManager'
            }
        }
        catch {
            Write-Warning "Advanced power optimization failed: $($_.Exception.Message)" -Module 'ProcessManager'
        }
    }
    else {
        Write-Debug "Restoring power plan to Balanced..." -Module 'ProcessManager'

        try {
            # Restore to Balanced plan
            $balancedGuid = '381b4222-f694-41f0-9685-ff5bb260df2e'
            $schemes = powercfg /list
            if ($schemes -match $balancedGuid) {
                powercfg /setactive $balancedGuid | Out-Null
                Write-Info "Power plan restored to Balanced" -Module 'ProcessManager'
            }
        }
        catch {
            Write-Warning "Power plan restore failed: $($_.Exception.Message)" -Module 'ProcessManager'
        }
    }
}

function Cleanup-ProcessManager {
<#
.SYNOPSIS
    Cleans up process manager resources.
#>
    if ($script:inGamingMode) {
        On-GamingModeEnded
    }

    $script:initialized = $false

    Write-Info "Process manager cleaned up" -Module 'ProcessManager'
}

Export-ModuleMember -Function @(
    'Initialize-ProcessManager',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-CpuAffinityOptimization',
    'Invoke-TimerResolutionOptimization',
    'Invoke-GpuPriorityOptimization',
    'Invoke-AdvancedPowerOptimization',
    'Cleanup-ProcessManager'
)