#!/usr/bin/env bash
set -euo pipefail

# Run Rust tests and clippy lint for all projects under rust/.
#
# Covers:
# - the shared ggez workspace at rust/Cargo.toml (members listed there)
# - each standalone project excluded from that workspace (see the
#   `exclude` list in rust/Cargo.toml) plus rust/sqlite_chat, which
#   declares its own [workspace] table.
#
# Usage:
#   ./scripts/run-rust-tests-and-lint.sh [--clean] [--install-sccache]
#
#   --clean   Run `cargo clean` in each workspace before testing.
#             Use this to force a full rebuild from scratch (e.g.
#             after a toolchain or dependency change); without it,
#             cargo reuses existing target/ artifacts.
#
#   --install-sccache
#             Run `cargo install sccache --locked` first if sccache is
#             not already on PATH (one-time; compiles from source, so
#             it is slow). sccache is used as RUSTC_WRAPPER whenever
#             it is available, which caches dependency builds across
#             workspaces and across `cargo clean`.
#
# The script exits on the first failure (set -e). To keep going
# after a failure, run with `bash -x` or relax `set -e` manually.

CLEAN=0
INSTALL_SCCACHE=0

while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --clean)
      CLEAN=1
      ;;
    --install-sccache)
      INSTALL_SCCACHE=1
      ;;
    --help | -h)
      sed -n '4,28p' "$0"
      exit 0
      ;;
    *)
      echo "ERROR: unknown option '$1'" >&2
      exit 2
      ;;
  esac
  shift
done

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"

if [[ "$INSTALL_SCCACHE" -eq 1 ]] && ! command -v sccache >/dev/null 2>&1; then
  echo "Installing sccache via cargo install (one-time; this compiles it from source)..."
  cargo install sccache --locked
fi

# Use sccache as the rustc wrapper when it is on PATH and the caller
# has not configured one already (CI sets RUSTC_WRAPPER itself). The
# cache is shared across workspaces and survives `cargo clean`, so
# dependency compilations are reused instead of rebuilt ~30 times.
if [[ -z "${RUSTC_WRAPPER:-}" ]]; then
  if command -v sccache >/dev/null 2>&1; then
    export RUSTC_WRAPPER=sccache
    echo "Using sccache as RUSTC_WRAPPER."
  else
    echo "note: sccache not found on PATH; pass --install-sccache to install it, or 'cargo install sccache' yourself, to cache dependency builds across workspaces and --clean runs." >&2
  fi
fi

run_for_manifest() {
  local manifest="$1"
  local label="$2"
  local dir
  dir="$(dirname "$manifest")"
  echo "=== $label ==="
  echo "Manifest: $manifest"
  # Run from the project directory so its `.cargo/config.toml` and
  # `rust-toolchain.toml` are honored (cargo discovers both by walking
  # up from the CWD, not from `--manifest-path`).
  (
    cd "$dir"
    if [[ "$CLEAN" -eq 1 ]]; then
      echo "--- cargo clean ---"
      cargo clean --workspace
    fi
    if [[ "$manifest" == *"rust/gba_rust/Cargo.toml" ]]; then
      # Bare-metal `thumbv4t-none-eabi` target: there are no
      # host-runnable tests (the runner is the mGBA emulator), so lint
      # only. Its `rust-toolchain.toml` pins nightly + `rust-src`
      # (needed for `build-std`); make sure that toolchain and the
      # clippy component are present, then use it explicitly so a
      # stray `RUSTUP_TOOLCHAIN` in the environment cannot override it.
      echo "--- cargo clippy (test skipped: bare-metal target) ---"
      rustup toolchain install nightly --profile minimal \
        --component rust-src --component clippy >/dev/null
      RUSTUP_TOOLCHAIN=nightly cargo clippy --workspace -- -D warnings
    else
      echo "--- cargo test ---"
      cargo test --workspace
      echo "--- cargo clippy ---"
      cargo clippy --workspace -- -D warnings
    fi
  )
  echo ""
}

# Main shared workspace (rust/Cargo.toml)
run_for_manifest "$RUST_DIR/Cargo.toml" "rust workspace (rust/Cargo.toml)"

# Standalone projects (kept in sync with the `exclude` list in
# rust/Cargo.toml, plus sqlite_chat which has its own workspace).
standalone_manifests=(
  "$RUST_DIR/chat_firebase/Cargo.toml"
  "$RUST_DIR/checkers/checkers_godot/Cargo.toml"
  "$RUST_DIR/crt_warp_shader/Cargo.toml"
  "$RUST_DIR/example_godot_extension/Cargo.toml"
  "$RUST_DIR/firebase/auth_godot/Cargo.toml"
  "$RUST_DIR/gba_rust/Cargo.toml"
  "$RUST_DIR/loss/Cargo.toml"
  "$RUST_DIR/microphone/Cargo.toml"
  "$RUST_DIR/openrouter_chat/Cargo.toml"
  "$RUST_DIR/othello/Cargo.toml"
  "$RUST_DIR/p2p_chat/Cargo.toml"
  "$RUST_DIR/platformer/Cargo.toml"
  "$RUST_DIR/script-tools/Cargo.toml"
  "$RUST_DIR/secure_password_store/Cargo.toml"
  "$RUST_DIR/soundboard/Cargo.toml"
  "$RUST_DIR/speech_synthesis/Cargo.toml"
  "$RUST_DIR/sqlite_chat/Cargo.toml"
  "$RUST_DIR/straycat_wrapper/Cargo.toml"
  "$RUST_DIR/stylophone/Cargo.toml"
  "$RUST_DIR/tetris/Cargo.toml"
  "$RUST_DIR/tetromino_sheet/Cargo.toml"
  "$RUST_DIR/tts_wrapper/Cargo.toml"
  "$RUST_DIR/tv_static_shader/Cargo.toml"
  "$RUST_DIR/voicebank_creator/Cargo.toml"
  "$RUST_DIR/webrtc_firebase/Cargo.toml"
)

for manifest in "${standalone_manifests[@]}"; do
  if [[ ! -f "$manifest" ]]; then
    echo "Skipping missing manifest: $manifest" >&2
    continue
  fi
  # Label is the path relative to repo root for readability.
  label="${manifest#$ROOT_DIR/}"
  run_for_manifest "$manifest" "$label"
done

echo "All Rust tests and clippy checks passed."
