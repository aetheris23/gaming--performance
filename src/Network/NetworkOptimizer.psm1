# NetworkOptimizer.psm1 - Network Optimization Module
# Applies TCP/IP stack optimizations, network adapter tuning, and QoS for gaming

<#
.SYNOPSIS
    Network optimization module for Gaming Performance.

.DESCRIPTION
    Applies safe network optimizations to reduce latency, packet loss,
    and jitter. Includes TCP tuning, adapter settings, and QoS/DSCP marking.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:configModule = $null
$script:loggerModule = $null
$script:networkOptimizationEnabled = $true
$script:disableNagleAlgorithm = $true
$script:increaseTcpBuffers = $true
$script:optimizeNetworkAdapter = $true
$script:setDscpForGaming = $true
$script:originalTcpSettings = @{}
$script:originalAdapterSettings = @{}
$script:initialized = $false

Export-ModuleMember -Function @(
    'Initialize-NetworkOptimizer',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-TcpOptimization',
    'Invoke-AdapterOptimization',
    'Invoke-QoSOptimization',
    'Cleanup-NetworkOptimizer'
)

function Initialize-NetworkOptimizer {
<#
.SYNOPSIS
    Initializes the network optimizer module.
#>
    if ($script:initialized) {
        return
    }

    try {
        $configPath = Join-Path $PSScriptRoot '..\Config\Config.psm1'
        $script:configModule = Import-Module -Name $configPath -PassThru -Force -ErrorAction Stop

        $loggerPath = Join-Path $PSScriptRoot '..\Logging\Logger.psm1'
        Import-Module -Name $loggerPath -Force -ErrorAction Stop

        # Load configuration
        $netOpt = $script:configModule | Get-Config 'optimization.networkOptimization'

        $script:networkOptimizationEnabled = $netOpt.enabled
        $script:disableNagleAlgorithm = $netOpt.disableNagleAlgorithm
        $script:increaseTcpBuffers = $netOpt.increaseTcpBuffers
        $script:optimizeNetworkAdapter = $netOpt.optimizeNetworkAdapter
        $script:setDscpForGaming = $netOpt.setDscpForGaming

        Write-Info "Network optimizer initialized" -Module 'NetworkOptimizer'
        Write-Debug "Nagle: $($script:disableNagleAlgorithm), TCP buffers: $($script:increaseTcpBuffers), Adapter: $($script:optimizeNetworkAdapter), QoS: $($script:setDscpForGaming)" -Module 'NetworkOptimizer'

        $script:initialized = $true
    }
    catch {
        Write-ErrorLog "Network optimizer initialization failed: $($_.Exception.Message)" -Module 'NetworkOptimizer' -Exception $_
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
    Called when Gaming Mode starts - applies network optimizations.

.PARAMETER GameProcess
    The detected game process info.
#>
    if (-not $script:networkOptimizationEnabled) {
        return
    }

    Write-Info "NetworkOptimizer: Gaming Mode started - applying network optimizations" -Module 'NetworkOptimizer'

    try {
        # 1. TCP/IP stack optimizations
        if ($script:disableNagleAlgorithm -or $script:increaseTcpBuffers) {
            Invoke-TcpOptimization -Enable $true
        }

        # 2. Network adapter optimizations
        if ($script:optimizeNetworkAdapter) {
            Invoke-AdapterOptimization -Enable $true
        }

        # 3. QoS/DSCP for gaming traffic
        if ($script:setDscpForGaming) {
            Invoke-QoSOptimization -Enable $true
        }

        Write-Info "Network optimizations applied" -Module 'NetworkOptimizer'
    }
    catch {
        Write-ErrorLog "Network optimization failed: $($_.Exception.Message)" -Module 'NetworkOptimizer' -Exception $_
    }
}

function On-GamingModeEnded {
<#
.SYNOPSIS
    Called when Gaming Mode ends - restores network settings.
#>
    if (-not $script:networkOptimizationEnabled) {
        return
    }

    Write-Info "NetworkOptimizer: Gaming Mode ended - restoring network settings" -Module 'NetworkOptimizer'

    try {
        # Restore TCP settings
        if ($script:disableNagleAlgorithm -or $script:increaseTcpBuffers) {
            Invoke-TcpOptimization -Enable $false
        }

        # Restore adapter settings
        if ($script:optimizeNetworkAdapter) {
            Invoke-AdapterOptimization -Enable $false
        }

        # Restore QoS
        if ($script:setDscpForGaming) {
            Invoke-QoSOptimization -Enable $false
        }

        Write-Info "Network settings restored" -Module 'NetworkOptimizer'
    }
    catch {
        Write-ErrorLog "Network restore failed: $($_.Exception.Message)" -Module 'NetworkOptimizer' -Exception $_
    }
}

function Invoke-TcpOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Optimizes TCP/IP stack settings for gaming.

.DESCRIPTION
    Disables Nagle's algorithm (reduces latency for small packets),
    increases TCP buffer sizes (improves throughput),
    enables TCP Fast Open, and tunes congestion control.

.PARAMETER Enable
    $true to apply optimizations, $false to restore defaults.
#>
    if ($Enable) {
        Write-Debug "Applying TCP/IP optimizations..." -Module 'NetworkOptimizer'

        try {
            # Disable Nagle's algorithm (TcpNoDelay = 1)
            # This reduces latency for small packets (game packets are typically small)
            if ($script:disableNagleAlgorithm) {
                $regPath = 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters'
                if (-not (Test-Path $regPath)) {
                    New-Item -Path $regPath -Force | Out-Null
                }

                # Store original
                $orig = Get-ItemProperty -Path $regPath -Name 'TcpNoDelay' -ErrorAction SilentlyContinue
                if ($orig -and $orig.TcpNoDelay -ne $null) {
                    $script:originalTcpSettings.TcpNoDelay = $orig.TcpNoDelay
                }

                Set-ItemProperty -Path $regPath -Name 'TcpNoDelay' -Value 1 -Type DWord -Force -ErrorAction SilentlyContinue
                Write-Debug "Nagle's algorithm disabled (TcpNoDelay=1)" -Module 'NetworkOptimizer'
            }

            # Increase TCP buffer sizes
            if ($script:increaseTcpBuffers) {
                $regPath = 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters'

                # TCP receive window (64KB -> 256KB for better throughput)
                $orig = Get-ItemProperty -Path $regPath -Name 'TcpWindowSize' -ErrorAction SilentlyContinue
                if ($orig -and $orig.TcpWindowSize -ne $null) {
                    $script:originalTcpSettings.TcpWindowSize = $orig.TcpWindowSize
                }
                Set-ItemProperty -Path $regPath -Name 'TcpWindowSize' -Value 262144 -Type DWord -Force -ErrorAction SilentlyContinue

                # TCP send buffer
                $orig = Get-ItemProperty -Path $regPath -Name 'TcpSendBuffer' -ErrorAction SilentlyContinue
                if ($orig -and $orig.TcpSendBuffer -ne $null) {
                    $script:originalTcpSettings.TcpSendBuffer = $orig.TcpSendBuffer
                }
                Set-ItemProperty -Path $regPath -Name 'TcpSendBuffer' -Value 262144 -Type DWord -Force -ErrorAction SilentlyContinue

                # TCP receive buffer
                $orig = Get-ItemProperty -Path $regPath -Name 'TcpRecvBuffer' -ErrorAction SilentlyContinue
                if ($orig -and $orig.TcpRecvBuffer -ne $null) {
                    $script:originalTcpSettings.TcpRecvBuffer = $orig.TcpRecvBuffer
                }
                Set-ItemProperty -Path $regPath -Name 'TcpRecvBuffer' -Value 262144 -Type DWord -Force -ErrorAction SilentlyContinue

                # Enable TCP Fast Open (Windows 10 1607+)
                $orig = Get-ItemProperty -Path $regPath -Name 'TcpFastOpen' -ErrorAction SilentlyContinue
                if ($orig -and $orig.TcpFastOpen -ne $null) {
                    $script:originalTcpSettings.TcpFastOpen = $orig.TcpFastOpen
                }
                Set-ItemProperty -Path $regPath -Name 'TcpFastOpen' -Value 3 -Type DWord -Force -ErrorAction SilentlyContinue

                # Set congestion control to CTCP (Compound TCP) or CUBIC for better gaming
                try {
                    netsh int tcp set supplemental template=internet congestionprovider=ctcp | Out-Null
                    Write-Debug "TCP congestion provider set to CTCP" -Module 'NetworkOptimizer'
                }
                catch { }

                Write-Debug "TCP buffer sizes increased" -Module 'NetworkOptimizer'
            }

            # Apply changes (requires reboot for some, but most take effect immediately)
            Write-Info "TCP/IP optimizations applied (some require reboot)" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "TCP optimization failed: $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
    else {
        Write-Debug "Restoring TCP/IP settings..." -Module 'NetworkOptimizer'

        try {
            $regPath = 'HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters'

            # Restore Nagle
            if ($script:originalTcpSettings.ContainsKey('TcpNoDelay')) {
                Set-ItemProperty -Path $regPath -Name 'TcpNoDelay' -Value $script:originalTcpSettings.TcpNoDelay -Type DWord -Force -ErrorAction SilentlyContinue
            }
            else {
                Remove-ItemProperty -Path $regPath -Name 'TcpNoDelay' -ErrorAction SilentlyContinue
            }

            # Restore buffers
            foreach ($key in @('TcpWindowSize', 'TcpSendBuffer', 'TcpRecvBuffer', 'TcpFastOpen')) {
                if ($script:originalTcpSettings.ContainsKey($key)) {
                    Set-ItemProperty -Path $regPath -Name $key -Value $script:originalTcpSettings[$key] -Type DWord -Force -ErrorAction SilentlyContinue
                }
                else {
                    Remove-ItemProperty -Path $regPath -Name $key -ErrorAction SilentlyContinue
                }
            }

            # Restore congestion control to default
            try {
                netsh int tcp set supplemental template=internet congestionprovider=default | Out-Null
            }
            catch { }

            $script:originalTcpSettings.Clear()
            Write-Info "TCP/IP settings restored" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "TCP restore failed: $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
}

function Invoke-AdapterOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Optimizes network adapter settings for gaming.

.DESCRIPTION
    Configures interrupt moderation, RSS (Receive Side Scaling),
    checksum offload, and other adapter settings to reduce latency.
    These are per-adapter settings applied via PowerShell NetAdapter cmdlets.

.PARAMETER Enable
    $true to apply optimizations, $false to restore defaults.
#>
    if ($Enable) {
        Write-Debug "Optimizing network adapters..." -Module 'NetworkOptimizer'

        try {
            # Get physical network adapters (exclude virtual, tunnel, etc.)
            $adapters = Get-NetAdapter -Physical -ErrorAction SilentlyContinue | Where-Object { $_.Status -eq 'Up' }

            foreach ($adapter in $adapters) {
                $name = $adapter.Name
                $ifIndex = $adapter.ifIndex

                # Store original settings
                $script:originalAdapterSettings[$name] = @{}

                # 1. Disable Interrupt Moderation (reduces latency, increases CPU slightly)
                try {
                    $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName 'Interrupt Moderation' -ErrorAction SilentlyContinue
                    if ($orig) {
                        $script:originalAdapterSettings[$name].InterruptModeration = $orig.DisplayValue
                        Set-NetAdapterAdvancedProperty -Name $name -DisplayName 'Interrupt Moderation' -DisplayValue 'Disabled' -NoRestart -ErrorAction SilentlyContinue
                    }
                }
                catch { }

                # 2. Enable RSS (Receive Side Scaling) - distributes receive processing across cores
                try {
                    $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName 'Receive Side Scaling' -ErrorAction SilentlyContinue
                    if ($orig) {
                        $script:originalAdapterSettings[$name].RSS = $orig.DisplayValue
                        Set-NetAdapterAdvancedProperty -Name $name -DisplayName 'Receive Side Scaling' -DisplayValue 'Enabled' -NoRestart -ErrorAction SilentlyContinue
                    }
                }
                catch { }

                # 3. Enable Checksum Offload (IPv4 and IPv6)
                try {
                    foreach ($offload in @('IPv4 Checksum Offload', 'TCP Checksum Offload (IPv4)', 'TCP Checksum Offload (IPv6)', 'UDP Checksum Offload (IPv4)', 'UDP Checksum Offload (IPv6)')) {
                        $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName $offload -ErrorAction SilentlyContinue
                        if ($orig) {
                            $script:originalAdapterSettings[$name][$offload] = $orig.DisplayValue
                            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $offload -DisplayValue 'Enabled' -NoRestart -ErrorAction SilentlyContinue
                        }
                    }
                }
                catch { }

                # 4. Enable Large Send Offload (LSO)
                try {
                    foreach ($lso in @('Large Send Offload v2 (IPv4)', 'Large Send Offload v2 (IPv6)')) {
                        $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName $lso -ErrorAction SilentlyContinue
                        if ($orig) {
                            $script:originalAdapterSettings[$name][$lso] = $orig.DisplayValue
                            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $lso -DisplayValue 'Enabled' -NoRestart -ErrorAction SilentlyContinue
                        }
                    }
                }
                catch { }

                # 5. Set RSS Queue Count to maximum (if supported)
                try {
                    $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName 'RSS Queue Count' -ErrorAction SilentlyContinue
                    if ($orig) {
                        $script:originalAdapterSettings[$name].RssQueueCount = $orig.DisplayValue
                        # Use maximum available
                        Set-NetAdapterAdvancedProperty -Name $name -DisplayName 'RSS Queue Count' -DisplayValue 'Maximum' -NoRestart -ErrorAction SilentlyContinue
                    }
                }
                catch { }

                # 6. Disable Flow Control (can cause head-of-line blocking)
                try {
                    $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName 'Flow Control' -ErrorAction SilentlyContinue
                    if ($orig) {
                        $script:originalAdapterSettings[$name].FlowControl = $orig.DisplayValue
                        Set-NetAdapterAdvancedProperty -Name $name -DisplayName 'Flow Control' -DisplayValue 'Disabled' -NoRestart -ErrorAction SilentlyContinue
                    }
                }
                catch { }

                # 7. Disable Green Ethernet / Energy Efficient Ethernet
                try {
                    foreach ($green in @('Green Ethernet', 'Energy Efficient Ethernet', 'EEE')) {
                        $orig = Get-NetAdapterAdvancedProperty -Name $name -DisplayName $green -ErrorAction SilentlyContinue
                        if ($orig) {
                            $script:originalAdapterSettings[$name][$green] = $orig.DisplayValue
                            Set-NetAdapterAdvancedProperty -Name $name -DisplayName $green -DisplayValue 'Disabled' -NoRestart -ErrorAction SilentlyContinue
                        }
                    }
                }
                catch { }

                Write-Debug "Optimized adapter: $name" -Module 'NetworkOptimizer'
            }

            Write-Info "Network adapter optimizations applied to $($adapters.Count) adapter(s)" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "Adapter optimization failed: $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
    else {
        Write-Debug "Restoring network adapter settings..." -Module 'NetworkOptimizer'

        try {
            foreach ($name in $script:originalAdapterSettings.Keys) {
                $settings = $script:originalAdapterSettings[$name]

                foreach ($displayName in $settings.Keys) {
                    try {
                        Set-NetAdapterAdvancedProperty -Name $name -DisplayName $displayName -DisplayValue $settings[$displayName] -NoRestart -ErrorAction SilentlyContinue
                    }
                    catch { }
                }
            }

            $script:originalAdapterSettings.Clear()
            Write-Info "Network adapter settings restored" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "Adapter restore failed: $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
}

function Invoke-QoSOptimization {
    param (
        [Parameter(Mandatory=$true)]
        [bool]$Enable
    )

<#
.SYNOPSIS
    Configures QoS/DSCP marking for gaming traffic.

.DESCRIPTION
    Sets DSCP value 46 (EF - Expedited Forwarding) for outbound game traffic
    via Windows QoS Policy. This prioritizes game packets at the network level.
    Requires admin and may need Group Policy for domain-joined machines.

.PARAMETER Enable
    $true to apply QoS policy, $false to remove it.
#>
    if ($Enable) {
        Write-Debug "Configuring QoS/DSCP for gaming..." -Module 'NetworkOptimizer'

        try {
            # Create QoS policy for common game ports
            # DSCP 46 = EF (Expedited Forwarding) - highest priority
            $policyName = 'GamingPerformance_GameTraffic'

            # Remove existing policy if present
            Remove-NetQosPolicy -Name $policyName -Confirm:$false -ErrorAction SilentlyContinue

            # Create new policy for common gaming port ranges
            # This marks outbound packets with DSCP 46
            New-NetQosPolicy -Name $policyName `
                -IPProtocolMatchCondition Both `
                -DSCPAction 46 `
                -NetworkProfile All `
                -ErrorAction SilentlyContinue

            # Also create policy for specific common game ports
            $gamePorts = @(
                @{ Name = 'GamingPerformance_Valorant'; Ports = '7000-7500, 8000-8500, 20000-20500' }
                @{ Name = 'GamingPerformance_CS2'; Ports = '27015-27030' }
                @{ Name = 'GamingPerformance_Apex'; Ports = '37000-37050' }
                @{ Name = 'GamingPerformance_Fortnite'; Ports = '5000-5500, 7777, 8080, 9000' }
                @{ Name = 'GamingPerformance_Overwatch'; Ports = '11000-12000' }
                @{ Name = 'GamingPerformance_LoL'; Ports = '5000-5500, 8088, 8393-8400' }
            )

            foreach ($gamePort in $gamePorts) {
                Remove-NetQosPolicy -Name $gamePort.Name -Confirm:$false -ErrorAction SilentlyContinue
                New-NetQosPolicy -Name $gamePort.Name `
                    -IPProtocolMatchCondition Both `
                    -DestinationPortMatchCondition $gamePort.Ports `
                    -DSCPAction 46 `
                    -NetworkProfile All `
                    -ErrorAction SilentlyContinue
            }

            Write-Info "QoS/DSCP policies created for gaming traffic (DSCP 46/EF)" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "QoS optimization failed (may require admin/Group Policy): $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
    else {
        Write-Debug "Removing QoS/DSCP policies..." -Module 'NetworkOptimizer'

        try {
            $policies = @(
                'GamingPerformance_GameTraffic',
                'GamingPerformance_Valorant',
                'GamingPerformance_CS2',
                'GamingPerformance_Apex',
                'GamingPerformance_Fortnite',
                'GamingPerformance_Overwatch',
                'GamingPerformance_LoL'
            )

            foreach ($policy in $policies) {
                Remove-NetQosPolicy -Name $policy -Confirm:$false -ErrorAction SilentlyContinue
            }

            Write-Info "QoS/DSCP policies removed" -Module 'NetworkOptimizer'
        }
        catch {
            Write-Warning "QoS restore failed: $($_.Exception.Message)" -Module 'NetworkOptimizer'
        }
    }
}

function Cleanup-NetworkOptimizer {
<#
.SYNOPSIS
    Cleans up network optimizer resources.
#>
    if ($script:networkOptimizationEnabled) {
        On-GamingModeEnded
    }

    $script:initialized = $false

    Write-Info "Network optimizer cleaned up" -Module 'NetworkOptimizer'
}

Export-ModuleMember -Function @(
    'Initialize-NetworkOptimizer',
    'On-GamingModeStarted',
    'On-GamingModeEnded',
    'Invoke-TcpOptimization',
    'Invoke-AdapterOptimization',
    'Invoke-QosOptimization',
    'Cleanup-NetworkOptimizer'
)