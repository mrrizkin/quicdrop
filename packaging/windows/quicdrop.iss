; Inno Setup script for the Windows release. The workflow hands the version and
; the two paths over in the environment so the script needs no defines.
#define AppVersion GetEnv("QUICDROP_VERSION")
#define SourceDir GetEnv("QUICDROP_SOURCE_DIR")
#define OutDir GetEnv("QUICDROP_OUT_DIR")

[Setup]
AppId={{8C3F0B6E-4D2A-4E63-9F5C-2E1B7A9D4C11}
AppName=QuicDrop
AppVersion={#AppVersion}
AppVerName=QuicDrop {#AppVersion}
AppPublisher=quicdrop contributors
AppPublisherURL=https://github.com/mrrizkin/quicdrop
AppSupportURL=https://github.com/mrrizkin/quicdrop
AppUpdatesURL=https://github.com/mrrizkin/quicdrop/releases
DefaultDirName={autopf}\QuicDrop
DefaultGroupName=QuicDrop
DisableProgramGroupPage=yes
LicenseFile={#SourceDir}\LICENSE-MIT
OutputDir={#OutDir}
OutputBaseFilename=quicdrop-{#AppVersion}-windows-x86_64-setup
SetupIconFile={#SourceDir}\assets\icons\icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\quicdrop-desktop.exe

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "{#SourceDir}\target\release\quicdrop-desktop.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\target\release\qd.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\target\release\quicdropd.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme

[Icons]
Name: "{group}\QuicDrop"; Filename: "{app}\quicdrop-desktop.exe"
Name: "{group}\Uninstall QuicDrop"; Filename: "{uninstallexe}"
Name: "{autodesktop}\QuicDrop"; Filename: "{app}\quicdrop-desktop.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\quicdrop-desktop.exe"; Description: "Launch QuicDrop"; Flags: nowait postinstall skipifsilent
