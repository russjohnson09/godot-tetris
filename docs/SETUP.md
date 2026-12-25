# Setup Notes

This document records local setup notes for the godot-tetris monorepo, originally collected from early development (Ollama/OpenCode local-model notes).

## Environment

- **OS**: Ubuntu 24.04 (Docker image) or equivalent host Linux
- **Rust**: `rustup` with `stable` toolchain; `clippy` and `rustfmt` components installed (see `rust/rust-toolchain.toml`)
- **Godot**: Godot 4.7.2 stable editor; non-mono build preferred
- **Android SDK/NDK**: Pre-installed in Dockerfile; see `build-scripts/Dockerfile` for versions (NDK 27.2.12479018, build-tools 35.0.1, platform android-35)
- **Node.js**: From `.nvmrc`; `npm ci` required for some scripts
- **OpenCode**: Sourced via `source scripts/opencode-common.sh`

## Common Commands

```bash
# Build the entire workspace (per-game workspaces live at rust/<game>/;
# rust/build-all.sh builds them all)
./rust/build-all.sh

# Run checks (fmt + clippy + tests)
./scripts/check.sh

# Run a single crate (each project is its own workspace at rust/<name>/)
cargo run --manifest-path rust/<project>/Cargo.toml -p <crate>

# Test a single crate
cargo test --manifest-path rust/<project>/Cargo.toml -p <crate>

# Format check
cargo fmt --manifest-path rust/<project>/Cargo.toml -- --check

# Rust tests + clippy across every workspace under rust/
./scripts/run-rust-tests-and-lint.sh

# OpenCode tasks
source scripts/opencode-common.sh
```

## Windows setup

The repo's scripts assume a `godot` executable on `PATH`. On Windows
the editor lives outside the repo; put a shim on `PATH` once:

```powershell
# Godot 4.8 stable Windows binaries (console build so --version and
# headless output reach the terminal)
mkdir "$env:USERPROFILE\bin"   # already on PATH in Git Bash

# Git Bash shim: ~/bin/godot (WriteAllText keeps LF endings;
# CRLF breaks the shebang)
[IO.File]::WriteAllText("$env:USERPROFILE\bin\godot",
  "#!/usr/bin/env bash`nexec `"/c/Godot_v4.8-stable_win64.exe/Godot_v4.8-stable_win64_console.exe`" `"`$@`"`n")

# cmd/PowerShell shim: ~/bin/godot.cmd
[IO.File]::WriteAllText("$env:USERPROFILE\bin\godot.cmd",
  "@echo off`r`n`"C:\Godot_v4.8-stable_win64.exe\Godot_v4.8-stable_win64_console.exe`" %*`r`n")
```

Then in Git Bash run `chmod +x ~/bin/godot` once, and
`godot --version` should print `4.8.stable...` in Git Bash, cmd,
and PowerShell. Use the `_console.exe` build — the plain
`Godot_v4.8-stable_win64.exe` is GUI-subsystem and produces no stdout.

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
  -e GODOT_PROJECT_DIR=/workspace/godot/marbles \
  -e WIDTH=1024 -e HEIGHT=768 \
  -e RECORD_OUTPUT=/out/marbles.mp4 \
  godot-tetris/record:latest
```

`scripts/record-bpm-docker.sh` and `scripts/record-marbles-docker.sh`
wrap this for `godot/bpm` (taps Space at a target `BPM`) and
`godot/marbles` (self-playing, no input):

```bash
./scripts/record-bpm-docker.sh            # 40 taps @ 120 BPM
BPM=90 TAPS=30 ./scripts/record-bpm-docker.sh
./scripts/record-marbles-docker.sh        # 20s of the screensaver
```

For native Windows captures without Docker (`scripts/record-bpm-video.ps1`,
`scripts/record-bpm-movie.ps1`, `scripts/record-marbles-movie.ps1`):

- `winget install Gyan.FFmpeg` for `ffmpeg`/`ffprobe`
- OBS Studio (`winget install OBSProject.OBSStudio`) — the script's
  default `obs` mode needs a `bpm-rec` scene collection + profile under
  `%APPDATA%\obs-studio\basic\` (Window Capture on the Godot window +
  Desktop Audio). `-Mode gdigrab` skips OBS but records video only.
- The `*-movie.ps1` scripts use Godot's built-in `--write-movie` AVI
  export (video only, renders ~3x real-time) and need no OBS.

## Docker Build

The repository can be built in a single Ubuntu image:

```bash
# From repo root
docker build -t godot-tetris -f build-scripts/Dockerfile .
```

See `build-scripts/README.MD` for full breakdown of installed components.

## Key Files

- `rust/rust-toolchain.toml` — toolchain config (stable + clippy + rustfmt)
- `rust/<project>/Cargo.toml` — per-project workspace manifests (no shared root)
- `build-scripts/Dockerfile` — full build environment
- `scripts/check.sh` — CI gate mirror
- `AGENTS.MD` — monorepo-wide guidance
