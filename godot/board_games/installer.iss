; Inno Setup script for the godot/board_games Windows export.
;
; Compiled by ISCC.exe in .github/workflows/build-board-games-windows.yml
; into build/BoardGamesSetup.exe. The payload (exe + pck + DLLs) is the
; unzipped BoardGamesWindows.zip export, staged in build/windows-payload.
;
; AppId is permanent: it is how Windows/Inno recognize this app across
; releases for install-over updates and the Apps & Features entry.
; Changing it orphans existing installs.

#define AppName "Board Games"
; -DAppVersion=<ver> on the ISCC command line overrides this (CI passes
; the next release-tag version); the fallback is for local builds.
#ifndef AppVersion
#define AppVersion "1.0"
#endif
#define AppExeName "BoardGamesWindows.exe"
#define SourceDir "build\windows-payload"

[Setup]
AppId={{3E7A9C21-5B4D-4E8F-A1C2-9D0E6F7B8A9C}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
OutputDir=build
OutputBaseFilename=BoardGamesSetup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes
UninstallDisplayName={#AppName}

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs

[Icons]
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExeName}"
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon
