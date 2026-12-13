# Config.psm1 - Configuration Management Module
# Handles loading, saving, and accessing application configuration

<#
.SYNOPSIS
    Configuration management module for Gaming Performance.

.DESCRIPTION
    Provides functions to load, save, and access configuration settings
    from JSON configuration files. Supports default configuration and
    user overrides.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

# Module version
$script:ModuleVersion = '1.0.0'

# Private variables
$script:configPath = Join-Path $PSScriptRoot '..\..\config\default.json'
$script:userConfigPath = Join-Path $env:APPDATA 'GamingPerformance\config.json'
$script:config = $null
$script:configLoaded = $false

function Get-ConfigPath {
<#
.SYNOPSIS
    Gets the configuration file paths.

.DESCRIPTION
    Returns the paths for both default and user configuration files.

.OUTPUTS
    System.Collections.Hashtable
#>
    return @{
        DefaultPath = $script:configPath
        UserPath = $script:userConfigPath
    }
}

function Load-DefaultConfig {
<#
.SYNOPSIS
    Loads the default configuration from the embedded JSON file.

.OUTPUTS
    System.Collections.Hashtable
#>
    try {
        if (Test-Path $script:configPath) {
            $jsonContent = Get-Content $script:configPath -Raw -Encoding UTF8
            # ConvertFrom-Json in PS 5.1 doesn't support -Depth parameter
            $config = $jsonContent | ConvertFrom-Json
            return ConvertTo-Hashtable $config
        }
        else {
            Write-Error "Default configuration file not found at: $script:configPath"
            return $null
        }
    }
    catch {
        Write-Error "Failed to load default configuration: $($_.Exception.Message)"
        return $null
    }
}

function Load-UserConfig {
<#
.SYNOPSIS
    Loads user configuration overrides if they exist.

.OUTPUTS
    System.Collections.Hashtable
#>
    try {
        if (Test-Path $script:userConfigPath) {
            $jsonContent = Get-Content $script:userConfigPath -Raw -Encoding UTF8
            $config = $jsonContent | ConvertFrom-Json
            return ConvertTo-Hashtable $config
        }
        return @{}
    }
    catch {
        Write-Warning "Failed to load user configuration: $($_.Exception.Message)"
        return @{}
    }
}

function ConvertTo-Hashtable {
    param (
        [Parameter(Mandatory=$true)]
        $InputObject
    )

    if ($InputObject -is [hashtable]) {
        return $InputObject
    }
    if ($InputObject -is [PSCustomObject]) {
        $hash = @{}
        foreach ($prop in $InputObject.PSObject.Properties) {
            $hash[$prop.Name] = ConvertTo-Hashtable $prop.Value
        }
        return $hash
    }
    if ($InputObject -is [array]) {
        $result = @()
        foreach ($item in $InputObject) {
            $result += ConvertTo-Hashtable $item
        }
        return $result
    }
    return $InputObject
}

function Merge-Config {
    param (
        [Parameter(Mandatory=$true)]
        [hashtable]$DefaultConfig,

        [Parameter(Mandatory=$true)]
        [hashtable]$UserConfig
    )

<#
.SYNOPSIS
    Recursively merges user configuration into default configuration.

.DESCRIPTION
    Deep merges two hashtables, with user config values taking precedence
    over default values.

.OUTPUTS
    System.Collections.Hashtable
#>
    $merged = @{}

    foreach ($key in $DefaultConfig.Keys) {
        if ($UserConfig.ContainsKey($key)) {
            $defaultValue = $DefaultConfig[$key]
            $userValue = $UserConfig[$key]

            if ($defaultValue -is [hashtable] -and $userValue -is [hashtable]) {
                $merged[$key] = Merge-Config -DefaultConfig $defaultValue -UserConfig $userValue
            }
            else {
                $merged[$key] = $userValue
            }
        }
        else {
            $merged[$key] = $DefaultConfig[$key]
        }
    }

    # Add any user-only keys
    foreach ($key in $UserConfig.Keys) {
        if (-not $DefaultConfig.ContainsKey($key)) {
            $merged[$key] = $UserConfig[$key]
        }
    }

    return $merged
}

function Initialize-Config {
<#
.SYNOPSIS
    Initializes the configuration system.

.DESCRIPTION
    Loads default configuration, merges with user overrides,
    and caches the result for subsequent calls.
#>
    if ($script:configLoaded) {
        return
    }

    $defaultConfig = Load-DefaultConfig
    if ($null -eq $defaultConfig) {
        throw "Failed to load default configuration"
    }

    $userConfig = Load-UserConfig
    $script:config = Merge-Config -DefaultConfig $defaultConfig -UserConfig $userConfig
    $script:configLoaded = $true
}

function Get-Config {
    param (
        [string]$Path,
        $DefaultValue = $null
    )

<#
.SYNOPSIS
    Gets a configuration value by dot-notation path.

.DESCRIPTION
    Retrieves a configuration value using a dot-separated path
    (e.g., "gameDetection.checkIntervalSeconds").

.PARAMETER Path
    Dot-separated path to the configuration value.

.PARAMETER DefaultValue
    Value to return if the path is not found.

.OUTPUTS
    System.Object
#>
    if (-not $script:configLoaded) {
        Initialize-Config
    }

    if ($null -eq $Path -or $Path -eq '') {
        return $script:config
    }

    $parts = $Path.Split('.')
    $current = $script:config

    foreach ($part in $parts) {
        if ($current -is [hashtable] -and $current.ContainsKey($part)) {
            $current = $current[$part]
        }
        elseif ($current -is [PSObject] -and $current.PSObject.Properties.Match($part)) {
            $current = $current.$part
        }
        else {
            return $DefaultValue
        }
    }

    return $current
}

function Set-Config {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Path,

        [Parameter(Mandatory=$true)]
        $Value
    )

<#
.SYNOPSIS
    Sets a configuration value by dot-notation path.

.DESCRIPTION
    Updates a configuration value in the cached configuration.
    Changes are not persisted until Save-Config is called.

.PARAMETER Path
    Dot-separated path to the configuration value.

.PARAMETER Value
    The new value to set.
#>
    if (-not $script:configLoaded) {
        Initialize-Config
    }

    $parts = $Path.Split('.')
    $current = $script:config

    for ($i = 0; $i -lt $parts.Count - 1; $i++) {
        $part = $parts[$i]
        if (-not $current.ContainsKey($part)) {
            $current[$part] = @{}
        }
        $current = $current[$part]
    }

    $current[$parts[-1]] = $Value
}

function Save-Config {
<#
.SYNOPSIS
    Saves the current configuration to the user config file.

.DESCRIPTION
    Persists the current configuration (including any runtime changes)
    to the user configuration file in AppData.
#>
    if (-not $script:configLoaded) {
        Initialize-Config
    }

    try {
        $userConfigDir = Split-Path $script:userConfigPath -Parent
        if (-not (Test-Path $userConfigDir)) {
            New-Item -ItemType Directory -Path $userConfigDir -Force | Out-Null
        }

        $json = $script:config | ConvertTo-Json -Compress
        $json | Set-Content $script:userConfigPath -Encoding UTF8
        return $true
    }
    catch {
        Write-Error "Failed to save configuration: $($_.Exception.Message)"
        return $false
    }
}

function Reload-Config {
<#
.SYNOPSIS
    Reloads configuration from disk.

.DESCRIPTION
    Forces a reload of both default and user configuration files,
    discarding any unsaved runtime changes.
#>
    $script:configLoaded = $false
    $script:config = $null
    Initialize-Config
}

function Test-ConfigValid {
<#
.SYNOPSIS
    Validates the current configuration structure.

.DESCRIPTION
    Checks that all required configuration sections exist
    and have valid values.

.OUTPUTS
    System.Boolean
#>
    if (-not $script:configLoaded) {
        Initialize-Config
    }

    $requiredSections = @(
        'application',
        'gameDetection',
        'monitoring',
        'optimization',
        'logging',
        'startup',
        'recovery'
    )

    foreach ($section in $requiredSections) {
        if (-not $script:config.ContainsKey($section)) {
            Write-Error "Missing required configuration section: $section"
            return $false
        }
    }

    # Validate specific critical values
    $checkInterval = Get-Config 'gameDetection.checkIntervalSeconds'
    if ($null -eq $checkInterval -or $checkInterval -lt 1) {
        Write-Error "Invalid gameDetection.checkIntervalSeconds"
        return $false
    }

    $logLevel = Get-Config 'logging.logLevel'
    $validLevels = @('Debug', 'Info', 'Warning', 'Error')
    if ($validLevels -notcontains $logLevel) {
        Write-Error "Invalid logging.logLevel: $logLevel"
        return $false
    }

    return $true
}

Export-ModuleMember -Function @(
    'Get-Config',
    'Set-Config',
    'Save-Config',
    'Reload-Config',
    'Get-ConfigPath',
    'Test-ConfigValid'
)

# Initialize on module import
Initialize-Config

# Module manifest information
$script:moduleInfo = @{
    Version = $script:ModuleVersion
    Author = 'Gaming Performance Team'
    Description = 'Configuration management for Gaming Performance'
}