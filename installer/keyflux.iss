#define AppVersion "0.1.0"

[Setup]
AppId={{463E86F7-1F63-4A0F-825F-23190DDFE45E}
AppName=Keyflux
AppVersion={#AppVersion}
AppVerName=Keyflux {#AppVersion} (Device Diagnostics)
DefaultDirName={localappdata}\Programs\Keyflux
DefaultGroupName=Keyflux
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\dist
OutputBaseFilename=Keyflux-Diagnostics-{#AppVersion}-x64
UninstallDisplayIcon={app}\Keyflux.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\keyflux-desktop.exe"; DestDir: "{app}"; DestName: "Keyflux.exe"; Flags: ignoreversion
Source: "..\target\x86_64-pc-windows-msvc\release\keyflux.exe"; DestDir: "{app}"; DestName: "keyflux-diagnostics.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Keyflux"; Filename: "{app}\Keyflux.exe"
