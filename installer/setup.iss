; Gaming Performance - Inno Setup Script
; Compile with Inno Setup 7+
; 
; This installer deploys Gaming Performance v1.1.0
; Universal pre-game optimizer for all games (Steam, Epic, Emulators, Android)

#define MyAppName "Gaming Performance"
#define MyAppVersion "1.1.0"
#define MyAppPublisher "Gaming Performance Team"
#define MyAppURL "https://github.com/aetheris23/gaming--performance"
#define MyAppExeName "GamingPerformance.ps1"

[Setup]
AppId={{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={autopf}\GamingPerformance
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
OutputDir=Output
OutputBaseFilename=GamingPerformance-{#MyAppVersion}-windows-x64-setup
SetupIconFile=..\assets\icon.ico
Compression=lzma
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=admin
UsePreviousAppDir=no
UninstallDisplayIcon={app}\GamingPerformance.ps1
UninstallDisplayName={#MyAppName} {#MyAppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "indonesian"; MessagesFile: "compiler:Languages\Indonesian.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startup"; Description: "Start Gaming Performance automatically at Windows login"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checked

[Files]
Source: "..\GamingPerformance.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\src\*"; DestDir: "{app}\src"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\config\*"; DestDir: "{app}\config"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\scripts\*"; DestDir: "{app}\scripts"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Gaming Performance"; Filename: "{app}\GamingPerformance.ps1"; Parameters: "run"; WorkingDir: "{app}"; IconFilename: "{app}\GamingPerformance.ps1"; Comment: "Run Gaming Performance optimizer"
Name: "{group}\Uninstall Gaming Performance"; Filename: "{uninstallexe}"; Comment: "Uninstall Gaming Performance"
Name: "{commondesktop}\Gaming Performance"; Filename: "{app}\GamingPerformance.ps1"; Parameters: "run"; WorkingDir: "{app}"; Tasks: desktopicon; IconFilename: "{app}\GamingPerformance.ps1"; Comment: "Run Gaming Performance optimizer"

[Run]
Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\scripts\install.ps1"""; Description: "Configure Gaming Performance automatic startup"; StatusMsg: "Configuring startup task..."; Flags: runhidden waituntilterminated; Tasks: startup

[UninstallDelete]
Type: filesandordirs; Name: "{app}"
Type: files; Name: "{userappdata}\GamingPerformance\*"

[Registry]
Root: HKLM; Subkey: "Software\GamingPerformance"; ValueType: string; ValueName: "InstallPath"; ValueData: "{app}"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\GamingPerformance"; ValueType: string; ValueName: "Version"; ValueData: "{#MyAppVersion}"; Flags: uninsdeletekey

[Code]
function IsWin10OrLater: Boolean;
begin
  Result := (GetWindowsVersion >= $0A000000); // Windows 10 = 10.0
end;

function InitializeSetup(): Boolean;
begin
  // Check Windows version
  if not IsWin10OrLater then begin
    MsgBox('Gaming Performance requires Windows 10 or later.', mbError, MB_OK);
    Result := False;
    Exit;
  end;

  // Check for 64-bit
  if not Is64BitInstallMode then begin
    MsgBox('Gaming Performance requires 64-bit Windows.', mbError, MB_OK);
    Result := False;
    Exit;
  end;

  Result := True;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  Result := True;
  if CurPageID = wpReady then begin
    // Could add custom validation here
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    // Post-install actions handled by [Run] section
  end;
end;