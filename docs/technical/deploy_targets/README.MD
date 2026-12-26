# Deploy targets

Notes on which platforms `godot/board_games` (and its sibling Godot
projects / Rust crates) can plausibly target, what each target
requires, and what is likely to work well.

| Target | Doc | Status |
|---|---|---|
| Raspberry Pi 3 Model B (arm64/arm32 Linux) | [raspberry_pi/](raspberry_pi/) | Blocked for GPU-accelerated Godot 4 — GLES2-only GPU; software rendering only proven |
| Android | `godot/board_games/export_presets.cfg` (preset 0) | In-tree; `tools/build_gdextensions.sh --android` |
| Windows / Linux x86_64 / Linux arm64 / Web | `export_presets.cfg` (presets 1–4) | In-tree export presets |
| Windows installer (Inno Setup) | [WINDOWS_INSTALLER.MD](WINDOWS_INSTALLER.MD) | In-tree; `installer.iss` + windows CI leg |

Add one file per target as they are investigated; keep each doc
focused on: hardware facts, export/build steps, constraints, and a
"what to verify" checklist.
