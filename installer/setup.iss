; Gaming Performance Installer Script for Inno Setup
; Compile with: ISCC.exe installer/setup.iss
; Version can be overridden: ISCC.exe /DMyAppVersion="1.0.0" installer/setup.iss

#define MyAppName "Gaming Performance"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Gaming Performance Team"
#define MyAppURL "https://github.com/aetheris23/gaming--performance"
#define MyAppExeName "gaming-performance-service.exe"
#define MyAppId "{{GAMING-PERFORMANCE-APP-ID}"

[Setup]
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={pf}\{#MyAppName}
DisableDirPage=yes
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=assets\LICENSE.txt
OutputDir=..
OutputBaseFilename=GamingPerformance-{#MyAppVersion}-Setup
SetupIconFile=assets\icon.ico
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=admin
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startmenu"; Description: "Create Start Menu shortcut"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checked

[Files]
Source: "..\target\release\gaming-performance-service.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\gaming-performance-agent.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\gaming-performance-installer.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\crates\config\default_config.toml"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\CHANGELOG.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\shaders\*"; DestDir: "{app}\shaders"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{group}\Service Status"; Filename: "{app}\gaming-performance-installer.exe"; Parameters: "status"; WorkingDir: "{app}"
Name: "{commondesktop}\{#MyAppName} Status"; Filename: "{app}\gaming-performance-installer.exe"; Parameters: "status"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\gaming-performance-installer.exe"; Parameters: "install"; Description: "Install Gaming Performance Service"; Flags: runhidden waituntilterminated

[UninstallRun]
Filename: "{app}\gaming-performance-installer.exe"; Parameters: "uninstall"; Description: "Uninstall Gaming Performance Service"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Registry]
; Add uninstall information
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "DisplayName"; ValueData: "{#MyAppName}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "DisplayVersion"; ValueData: "{#MyAppVersion}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "Publisher"; ValueData: "{#MyAppPublisher}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "URLInfoAbout"; ValueData: "{#MyAppURL}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "InstallLocation"; ValueData: "{app}"

[Code]
function InitializeSetup(): Boolean;
begin
  // Check Windows version (Windows 10/11 only)
  if not (GetWindowsVersion >= $0A000000) then begin
    MsgBox('Gaming Performance requires Windows 10 or later.', mbError, MB_OK);
    Result := False;
    Exit;
  end;

  // Check if running as administrator
  if not IsAdminLoggedOn() then begin
    MsgBox('This installer requires administrator privileges.', mbError, MB_OK);
    Result := False;
    Exit;
  end;

  Result := True;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    // Service is installed by the installer binary
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
end;