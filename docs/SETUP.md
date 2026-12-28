# Setup Notes

This document records local setup notes for the godot-tetris monorepo, originally collected from early development (Ollama/OpenCode local-model notes).

## Environment

- **OS**: Ubuntu 24.04 (Docker image) or equivalent host Linux
- **Rust**: `rustup` with `stable` toolchain; `clippy` and `rustfmt` components installed (see `rust/rust-toolchain.toml`)
- **Godot**: Godot 3.6 stable editor (all remaining projects are Godot 3 / GDNative / GLES2); non-mono build
- **Android SDK/NDK**: needed only for the `board_games_godot3` Android export; see `godot/board_games_godot3/Dockerfile` for the pinned versions
- **Node.js**: From `.nvmrc`; `npm ci` required for some scripts
- **OpenCode**: Sourced via `source scripts/opencode-common.sh`

## Common Commands

```bash
# Build the entire workspace (per-game workspaces live at rust/<game>/;
# rust/build-all.sh builds them all)
./rust/build-all.sh

# Run checks (fmt + clippy + tests)
./scripts/check.sh

# Run a single game app (each game is its own workspace at rust/<game>/)
cargo run --manifest-path rust/<game>/Cargo.toml -p <crate>

# Test a single crate
cargo test --manifest-path rust/<game>/Cargo.toml -p <crate>

# Format check
cargo fmt --manifest-path rust/<game>/Cargo.toml -- --check

# Screenshot capture
./build-scripts/capture-ggez-screenshots.sh

# OpenCode tasks
source scripts/opencode-common.sh
```

## Windows setup

The repo's Godot scripts assume a `godot` (or `godot3`) executable on
`PATH`. On Windows the editor lives outside the repo; put a shim on
`PATH` once:

```powershell
# Godot 3.6 stable Windows binaries (console build so --version and
# stdout reach the terminal)
mkdir "$env:USERPROFILE\bin"   # already on PATH in Git Bash

# Git Bash shim: ~/bin/godot3 (WriteAllText keeps LF endings;
# CRLF breaks the shebang)
[IO.File]::WriteAllText("$env:USERPROFILE\bin\godot3",
  "#!/usr/bin/env bash`nexec `"/c/Godot_v3.6-stable_win64.exe/Godot_v3.6-stable_win64.exe`" `"`$@`"`n")

# cmd/PowerShell shim: ~/bin/godot3.cmd
[IO.File]::WriteAllText("$env:USERPROFILE\bin\godot3.cmd",
  "@echo off`r`n`"C:\Godot_v3.6-stable_win64.exe\Godot_v3.6-stable_win64.exe`" %*`r`n")
```

Then in Git Bash run `chmod +x ~/bin/godot3` once, and
`godot3 --version` should print `3.6.stable...` in Git Bash, cmd,
and PowerShell.

For recording gameplay video, the standard path is Docker — it is
headless (no window, GPU, or sound card needed), captures audio, and
runs in CI (`.github/workflows/record-assets.yml` uploads MP4s as
artifacts). See `build-scripts/Dockerfile.record` and
`build-scripts/README.MD`:

```bash
# From Git Bash on Windows: MSYS_NO_PATHCONV=1 is required or Git Bash
# rewrites the container paths (/workspace, /out) to Windows paths.
docker build -f build-scripts/Dockerfile.record -t godot-tetris/record:latest .
MSYS_NO_PATHCONV=1 docker run --rm \
  -v "$PWD:/workspace" -v "$PWD/recordings:/out" \
  -e GODOT_PROJECT_DIR=/workspace/godot/board_games_godot3 \
  -e WIDTH=1280 -e HEIGHT=800 \
  -e RECORD_OUTPUT=/out/board_games_godot3.mp4 \
  godot-tetris/record:latest
```

## Key Files

- `rust/rust-toolchain.toml` — toolchain config (stable + clippy + rustfmt)
- `rust/<project>/Cargo.toml` — per-project workspace manifests (no shared root)
- `build-scripts/Dockerfile.record` — headless Godot 3 video recorder
- `build-scripts/Dockerfile.ggez-media` — ggez screenshot/video capture
- `godot/board_games_godot3/Dockerfile` — Android APK build environment
- `scripts/check.sh` — CI gate mirror
- `AGENTS.MD` — monorepo-wide guidance
