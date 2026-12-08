# Logger.psm1 - Logging Module
# Provides structured logging with file rotation and multiple log levels

<#
.SYNOPSIS
    Logging module for Gaming Performance.

.DESCRIPTION
    Provides structured logging capabilities with support for multiple
    log levels, file rotation, and configurable output destinations.

.NOTES
    Author: Gaming Performance Team
    Version: 1.0.0
#>

$script:ModuleVersion = '1.0.0'

# Private variables
$script:logDirectory = $null
$script:maxLogFiles = 10
$script:maxLogSizeMB = 5
$script:logToConsole = $false
$script:logToFile = $true
$script:includeTimestamp = $true
$script:includeModule = $true
$script:currentLogLevel = 'Info'
$script:logFile = $null
$script:initialized = $false
$script:logLevels = @{
    'Debug' = 0
    'Info' = 1
    'Warning' = 2
    'Error' = 3
}

Export-ModuleMember -Function @(
    'Initialize-Logger',
    'Write-Log',
    'Write-Debug',
    'Write-Info',
    'Write-Warning',
    'Write-ErrorLog',
    'Get-LogPath',
    'Rotate-Logs',
    'Set-LogLevel'
)

function Initialize-Logger {
    param (
        [string]$LogDirectory,
        [int]$MaxLogFiles = 10,
        [int]$MaxLogSizeMB = 5,
        [bool]$LogToConsole = $false,
        [bool]$LogToFile = $true,
        [bool]$IncludeTimestamp = $true,
        [bool]$IncludeModule = $true,
        [string]$LogLevel = 'Info'
    )

<#
.SYNOPSIS
    Initializes the logging system.

.DESCRIPTION
    Sets up the logging configuration, creates log directory,
    and prepares the current log file.

.PARAMETER LogDirectory
    Directory to store log files. Defaults to ./logs relative to script.

.PARAMETER MaxLogFiles
    Maximum number of log files to keep (rotation).

.PARAMETER MaxLogSizeMB
    Maximum size of each log file in MB before rotation.

.PARAMETER LogToConsole
    Whether to output logs to console.

.PARAMETER LogToFile
    Whether to write logs to file.

.PARAMETER IncludeTimestamp
    Whether to include timestamp in log entries.

.PARAMETER IncludeModule
    Whether to include module name in log entries.

.PARAMETER LogLevel
    Minimum log level to record (Debug, Info, Warning, Error).
#>
    if ($script:initialized) {
        return
    }

    # Load config if not provided
    if ($null -eq $LogDirectory -or $LogDirectory -eq '') {
        try {
            $configModule = Import-Module -Name (Join-Path $PSScriptRoot '..\Config\Config.psm1') -PassThru -ErrorAction Stop
            $LogDirectory = $configModule | Get-Config 'logging.logDirectory'
            $MaxLogFiles = $configModule | Get-Config 'logging.maxLogFiles'
            $MaxLogSizeMB = $configModule | Get-Config 'logging.maxLogSizeMB'
            $LogToConsole = $configModule | Get-Config 'logging.logToConsole'
            $LogToFile = $configModule | Get-Config 'logging.logToFile'
            $IncludeTimestamp = $configModule | Get-Config 'logging.includeTimestamp'
            $IncludeModule = $configModule | Get-Config 'logging.includeModule'
            $LogLevel = $configModule | Get-Config 'logging.logLevel'
        }
        catch {
            # Use defaults if config unavailable
            $LogDirectory = Join-Path $PSScriptRoot '..\..\logs'
        }
    }

    $script:logDirectory = $LogDirectory
    $script:maxLogFiles = $MaxLogFiles
    $script:maxLogSizeMB = $MaxLogSizeMB
    $script:logToConsole = $LogToConsole
    $script:logToFile = $LogToFile
    $script:includeTimestamp = $IncludeTimestamp
    $script:includeModule = $IncludeModule
    $script:currentLogLevel = $LogLevel

    # Create log directory
    if ($script:logToFile -and -not (Test-Path $script:logDirectory)) {
        try {
            New-Item -ItemType Directory -Path $script:logDirectory -Force | Out-Null
        }
        catch {
            Write-Warning "Failed to create log directory: $($_.Exception.Message)"
            $script:logToFile = $false
        }
    }

    # Set current log file
    if ($script:logToFile) {
        $timestamp = Get-Date -Format 'yyyy-MM-dd'
        $script:logFile = Join-Path $script:logDirectory "gaming-performance-$timestamp.log"
    }

    $script:initialized = $true
    Write-Log -Level 'Info' -Message 'Logger initialized' -Module 'Logger'
}

function Get-CurrentLogFile {
    if (-not $script:logToFile) {
        return $null
    }

    $today = Get-Date -Format 'yyyy-MM-dd'
    $expectedFile = Join-Path $script:logDirectory "gaming-performance-$today.log"

    if ($script:logFile -ne $expectedFile) {
        $script:logFile = $expectedFile
    }

    # Check rotation
    if (Test-Path $script:logFile) {
        $sizeMB = (Get-Item $script:logFile).Length / 1MB
        if ($sizeMB -ge $script:maxLogSizeMB) {
            Rotate-Logs
        }
    }

    return $script:logFile
}

function Format-LogEntry {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Level,

        [Parameter(Mandatory=$true)]
        [string]$Message,

        [string]$Module = '',
        [string]$Exception = ''
    )

    $parts = @()

    if ($script:includeTimestamp) {
        $parts += "[$(Get-Date -Format 'yyyy-MM-dd HH:mm:ss.fff')]"
    }

    $parts += "[$Level]"

    if ($script:includeModule -and $Module) {
        $parts += "[$Module]"
    }

    $parts += $Message

    if ($Exception) {
        $parts += "| Exception: $Exception"
    }

    return $parts -join ' '
}

function Should-Log {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Level
    )

    $currentLevelValue = $script:logLevels[$script:currentLogLevel]
    $messageLevelValue = $script:logLevels[$Level]

    if ($null -eq $currentLevelValue -or $null -eq $messageLevelValue) {
        return $true
    }

    return $messageLevelValue -ge $currentLevelValue
}

function Write-Log {
    param (
        [Parameter(Mandatory=$true)]
        [ValidateSet('Debug', 'Info', 'Warning', 'Error')]
        [string]$Level,

        [Parameter(Mandatory=$true)]
        [string]$Message,

        [string]$Module = '',
        [System.Exception]$Exception = $null
    )

<#
.SYNOPSIS
    Writes a log entry at the specified level.

.DESCRIPTION
    Core logging function that formats and outputs log entries
    to configured destinations.

.PARAMETER Level
    Log level: Debug, Info, Warning, Error.

.PARAMETER Message
    Log message.

.PARAMETER Module
    Name of the calling module.

.PARAMETER Exception
    Optional exception to log.
#>
    if (-not $script:initialized) {
        Initialize-Logger
    }

    if (-not (Should-Log -Level $Level)) {
        return
    }

    $exceptionMsg = ''
    if ($Exception) {
        $exceptionMsg = "$($Exception.GetType().Name): $($Exception.Message)"
        if ($Exception.StackTrace) {
            $exceptionMsg += "`n$($Exception.StackTrace)"
        }
    }

    $formatted = Format-LogEntry -Level $Level -Message $Message -Module $Module -Exception $exceptionMsg

    # Write to console
    if ($script:logToConsole) {
        $color = switch ($Level) {
            'Debug' { 'Gray' }
            'Info' { 'Green' }
            'Warning' { 'Yellow' }
            'Error' { 'Red' }
        }
        Write-Host $formatted -ForegroundColor $color
    }

    # Write to file
    if ($script:logToFile) {
        $logFile = Get-CurrentLogFile
        if ($logFile) {
            try {
                Add-Content -Path $logFile -Value $formatted -Encoding UTF8 -ErrorAction Stop
            }
            catch {
                # Fallback to console if file write fails
                if (-not $script:logToConsole) {
                    Write-Host "LOG WRITE FAILED: $formatted" -ForegroundColor Red
                }
            }
        }
    }
}

function Write-Debug {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Message,
        [string]$Module = '',
        [System.Exception]$Exception = $null
    )
<#
.SYNOPSIS
    Writes a debug level log entry.
#>
    Write-Log -Level 'Debug' -Message $Message -Module $Module -Exception $Exception
}

function Write-Info {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Message,
        [string]$Module = '',
        [System.Exception]$Exception = $null
    )
<#
.SYNOPSIS
    Writes an info level log entry.
#>
    Write-Log -Level 'Info' -Message $Message -Module $Module -Exception $Exception
}

function Write-Warning {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Message,
        [string]$Module = '',
        [System.Exception]$Exception = $null
    )
<#
.SYNOPSIS
    Writes a warning level log entry.
#>
    Write-Log -Level 'Warning' -Message $Message -Module $Module -Exception $Exception
}

function Write-ErrorLog {
    param (
        [Parameter(Mandatory=$true)]
        [string]$Message,
        [string]$Module = '',
        [System.Exception]$Exception = $null
    )
<#
.SYNOPSIS
    Writes an error level log entry.
#>
    Write-Log -Level 'Error' -Message $Message -Module $Module -Exception $Exception
}

function Get-LogPath {
<#
.SYNOPSIS
    Gets the current log file path.

.OUTPUTS
    System.String
#>
    if (-not $script:initialized) {
        Initialize-Logger
    }
    return Get-CurrentLogFile
}

function Rotate-Logs {
<#
.SYNOPSIS
    Rotates log files, removing oldest if exceeding max count.
#>
    if (-not $script:logToFile -or -not $script:logDirectory) {
        return
    }

    try {
        $logFiles = Get-ChildItem -Path $script:logDirectory -Filter 'gaming-performance-*.log' -File |
            Sort-Object LastWriteTime -Descending

        # Remove excess files
        if ($logFiles.Count -ge $script:maxLogFiles) {
            $filesToRemove = $logFiles | Select-Object -Skip ($script:maxLogFiles - 1)
            foreach ($file in $filesToRemove) {
                try {
                    Remove-Item $file.FullName -Force -ErrorAction Stop
                    Write-Debug "Rotated log file: $($file.Name)" -Module 'Logger'
                }
                catch {
                    Write-Warning "Failed to remove old log file: $($file.Name)" -Module 'Logger'
                }
            }
        }
    }
    catch {
        Write-Warning "Log rotation failed: $($_.Exception.Message)" -Module 'Logger'
    }
}

function Set-LogLevel {
    param (
        [Parameter(Mandatory=$true)]
        [ValidateSet('Debug', 'Info', 'Warning', 'Error')]
        [string]$Level
    )
<#
.SYNOPSIS
    Changes the minimum log level at runtime.

.PARAMETER Level
    New minimum log level.
#>
    $script:currentLogLevel = $Level
    Write-Info "Log level changed to: $Level" -Module 'Logger'
}

# Auto-initialize if config module is available
# But don't force it - let the core module initialize properly
# Initialize-Logger