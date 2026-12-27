; Inno Setup script for the godot/board_games_godot3 Windows export.
;
; Compiled by ISCC.exe in .github/workflows/build-board-games-godot3-windows.yml
; into build/BoardGamesGodot3Setup.exe. The payload (exe + pck + DLLs) is the
; unzipped BoardGamesGodot3Windows.zip export, staged in build/windows-payload.
;
; AppId is permanent: it is how Windows/Inno recognize this app across
; releases for install-over updates and the Apps & Features entry.
; Changing it orphans existing installs.

#define AppName "Board Games (Godot 3)"
; -DAppVersion=<ver> on the ISCC command line overrides this (CI passes
; the next release-tag version); the fallback is for local builds.
#ifndef AppVersion
#define AppVersion "1.0"
#endif
#define AppExeName "BoardGamesGodot3Windows.exe"
#define SourceDir "build\windows-payload"

[Setup]
AppId={{4B8D0C32-6E5F-4A90-B3D4-0E1F8C9D0A1B}}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
PrivilegesRequired=lowest
OutputDir=build
OutputBaseFilename=BoardGamesGodot3Setup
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