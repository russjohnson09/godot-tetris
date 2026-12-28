# Deploy targets

Notes on which platforms `godot/board_games_godot3` (and its sibling Godot
projects / Rust crates) can plausibly target, what each target
requires, and what is likely to work well.

| Target | Doc | Status |
|---|---|---|
| Raspberry Pi 3 Model B (arm64/arm32 Linux) | [raspberry_pi/](raspberry_pi/) | Godot 4 blocked — GLES2-only GPU; the whole project moved to Godot 3.6/GLES2 |
| Android | generated `godot/board_games_godot3/export_presets.cfg` | In-tree; `godot/board_games_godot3/Dockerfile` + `build-board-games-godot3-android.yml` |
| Windows / Linux x86_64 / Linux arm64 / Web | `export_presets.cfg` (presets 1–4) | In-tree export presets |
| Windows installer (Inno Setup) | [WINDOWS_INSTALLER.MD](WINDOWS_INSTALLER.MD) | In-tree; `installer.iss` + windows CI leg |

Add one file per target as they are investigated; keep each doc
focused on: hardware facts, export/build steps, constraints, and a
"what to verify" checklist.
