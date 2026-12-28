# Windows installer (Inno Setup)

`godot/board_games_godot3` ships two Windows artifacts from CI
(`build-board-games-windows.yml`): the raw export zip
(`BoardGamesWindows.zip`) and a self-contained installer
(`BoardGamesSetup.exe`) compiled by
[`installer.iss`](../../../godot/board_games_godot3/installer.iss). Inno Setup
is only needed to **create** the installer — end users just run the
compiled `setup.exe`, which carries its own uninstaller.

## Install Inno Setup (one-time, Windows)

Any of:

```powershell
winget install JRSoftware.InnoSetup
```

```powershell
choco install innosetup -y
```

or download Inno Setup 6 from <https://jrsoftware.org/isinfo.php> and
run the installer. `ISCC.exe` lands at
`C:\Program Files (x86)\Inno Setup 6\ISCC.exe`.

## Build the installer locally

Mirrors the CI leg; run from a bash shell (Git Bash works):

```bash
cd godot/board_games_godot3

# 1. Export the game (needs the GDNative DLLs built first --
#    see AGENTS.md "Rebuilding Godot extensions").
godot3 --video-driver GLES2 --audio-driver Dummy \
  --export-debug Windows build/BoardGamesWindows.zip

# 2. Stage the payload the .iss packs.
rm -rf build/windows-payload
mkdir -p build/windows-payload
python -m zipfile -e build/BoardGamesWindows.zip build/windows-payload

# 3. Compile.
"/c/Program Files (x86)/Inno Setup 6/ISCC.exe" installer.iss
# -> build/BoardGamesSetup.exe
```

## Notes

- **AppId is permanent.** The GUID in `installer.iss` is how Windows
  recognizes the app across releases (install-over updates, Apps &
  Features entry). Never change it — a new GUID orphans existing
  installs.
- **Per-user install, no admin.** `PrivilegesRequired=lowest` puts the
  game under `%LOCALAPPDATA%\Programs\Board Games`.
- **Unsigned.** The installer is not code-signed, so SmartScreen warns
  on download — same as the raw zip's exe. Signing needs a paid cert.
- **Version.** CI passes `ISCC -DAppVersion=<ver>` where `<ver>` is the
  next release-tag version (latest `vX.Y.Z` + patch bump, same rule as
  `release.yml`), so the installer's Apps & Features version matches
  the GitHub release tag. Local builds fall back to `1.0` or whatever
  you pass yourself.
