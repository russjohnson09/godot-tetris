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
# Build the entire workspace
cargo build --manifest-path rust/Cargo.toml --workspace

# Run checks (fmt + clippy + tests)
./scripts/check.sh

# Run a single game app
cargo run --manifest-path rust/Cargo.toml -p <crate>

# Test a single crate
cargo test --manifest-path rust/Cargo.toml -p <crate>

# Format check
cargo fmt --manifest-path rust/Cargo.toml -- --check

# Screenshot capture
./build-scripts/capture-ggez-screenshots.sh

# OpenCode tasks
source scripts/opencode-common.sh
```

## Docker Build

The repository can be built in a single Ubuntu image:

```bash
# From repo root
docker build -t godot-tetris -f build-scripts/Dockerfile .
```

See `build-scripts/README.MD` for full breakdown of installed components.

## Key Files

- `rust/rust-toolchain.toml` — toolchain config (stable + clippy + rustfmt)
- `rust/Cargo.toml` — shared workspace manifest
- `build-scripts/Dockerfile` — full build environment
- `scripts/check.sh` — CI gate mirror
- `AGENTS.MD` — monorepo-wide guidance
