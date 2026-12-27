#define AppVersion "0.1.0"

[Setup]
AppId={{65935D55-30EE-4C25-84FF-E79BF1F9669A}
AppName=Keystone
AppVersion={#AppVersion}
AppVerName=Keystone {#AppVersion} (Device Diagnostics)
DefaultDirName={localappdata}\Programs\Keystone
DefaultGroupName=Keystone
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
OutputDir=..\dist
OutputBaseFilename=Keystone-Diagnostics-{#AppVersion}-x64
UninstallDisplayIcon={app}\Keystone.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\keystone-desktop.exe"; DestDir: "{app}"; DestName: "Keystone.exe"; Flags: ignoreversion
Source: "..\target\x86_64-pc-windows-msvc\release\keystone.exe"; DestDir: "{app}"; DestName: "keystone-diagnostics.exe"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\docs\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Keystone"; Filename: "{app}\Keystone.exe"
