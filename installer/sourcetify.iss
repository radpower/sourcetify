; Sourcetify Inno Setup 6 Script (v0.2.1)
; Sourcetify — Spicetify-Style Rust Patcher & Studio
; Per-user installation into %LOCALAPPDATA%\Programs\Sourcetify (no UAC prompt required).
;
; Build example from repository root (PowerShell):
;   iscc /DMyAppVersion=0.2.1 .\installer\sourcetify.iss

#ifndef MyAppVersion
  #define MyAppVersion "0.2.1"
#endif

#ifndef MyExePath
  #define MyExePath "..\target\release\sourcetify-app.exe"
#endif

#ifndef MyOutputBaseFilename
  #define MyOutputBaseFilename "Sourcetify-InnoSetup-" + MyAppVersion
#endif

#define MyAppName "Sourcetify"
#define MyAppPublisher "radpower"
#define MyAppURL "https://github.com/radpower/sourcetify"
#define MyAppExeName "sourcetify-app.exe"

[Setup]
AppId={{8F5E3B9A-4D2C-4E91-9A7B-3C1E2D4F6A08}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\LICENSE-MIT
SetupIconFile=..\assets\logo\sourcetify.ico
UninstallDisplayIcon={app}\sourcetify.ico
UninstallDisplayName={#MyAppName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
OutputDir=..\dist
OutputBaseFilename={#MyOutputBaseFilename}
CloseApplications=yes
RestartApplications=no
ChangesAssociations=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#MyExePath}"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion
Source: "..\assets\logo\sourcetify.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sourcetify.ico"; Comment: "Sourcetify — Spicetify-Style Rust Patcher & Studio"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"; IconFilename: "{app}\sourcetify.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\sourcetify.ico"; Tasks: desktopicon; Comment: "Sourcetify — Spicetify-Style Rust Patcher & Studio"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
