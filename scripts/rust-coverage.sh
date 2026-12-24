#!/usr/bin/env bash
set -euo pipefail

# Generate Rust code-coverage reports with cargo-llvm-cov
# (https://github.com/taiki-e/cargo-llvm-cov) for the given workspaces.
#
# For each workspace this runs the instrumented test suite once
# (`cargo llvm-cov --no-report`) and then renders both an LCOV file and
# an HTML report from the cached profile data (`cargo llvm-cov report`),
# so tests are not re-run per format.
#
# Requires cargo-llvm-cov:
#   cargo install cargo-llvm-cov --locked
#
# Usage:
#   ./scripts/rust-coverage.sh [workspace-dir ...]
#
# Examples:
#   ./scripts/rust-coverage.sh                  # default workspaces (same list as check.sh)
#   ./scripts/rust-coverage.sh rust/tetris      # just tetris
#   COVERAGE_OUT=/tmp/cov ./scripts/rust-coverage.sh rust
#
# Output layout (under $COVERAGE_OUT, default <repo>/coverage):
#   coverage/<workspace-path>/lcov.info
#   coverage/<workspace-path>/html/index.html
#
# Not covered: rust/gba_rust (bare-metal thumbv4t target — llvm-cov
# needs a host-runnable test binary) and crates that need hardware or
# secrets to build/test.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
OUT_ROOT="${COVERAGE_OUT:-$ROOT_DIR/coverage}"

# Same default workspaces as scripts/check.sh.
default_workspaces=(
  "$RUST_DIR"                    # Shared workspace (rust/Cargo.toml: checkers, golf_kids)
  "$RUST_DIR/canasta"
  "$RUST_DIR/chess"
  "$RUST_DIR/chinese_checkers"
  "$RUST_DIR/golf"
  "$RUST_DIR/klondike"
  "$RUST_DIR/mancala"
  "$RUST_DIR/math_quiz"
  "$RUST_DIR/marbles"
  "$RUST_DIR/racing"
  "$RUST_DIR/peggle"
  "$RUST_DIR/pyramid"
  "$RUST_DIR/scrabble"
  "$RUST_DIR/tower_of_hanoi"
  "$RUST_DIR/wine_glasses"
  "$RUST_DIR/spider_solitaire"
  "$RUST_DIR/tripeaks"
  "$RUST_DIR/tetris"             # Tetris workspace
  "$RUST_DIR/microphone"         # Microphone workspace
  "$RUST_DIR/othello"            # Othello workspace
  "$RUST_DIR/soundboard"         # Soundboard workspace
  "$RUST_DIR/openrouter_chat"    # OpenRouter chat workspace
)

if [[ $# -gt 0 ]]; then
  workspaces=("$@")
else
  workspaces=("${default_workspaces[@]}")
fi

if ! cargo llvm-cov --version >/dev/null 2>&1; then
  echo "error: cargo-llvm-cov is not installed." >&2
  echo "install it with: cargo install cargo-llvm-cov --locked" >&2
  exit 1
fi

mkdir -p "$OUT_ROOT"

for workspace_dir in "${workspaces[@]}"; do
  # Accept dirs relative to the repo root or absolute paths.
  case "$workspace_dir" in
    /*|[A-Za-z]:*) ;;
    *) workspace_dir="$ROOT_DIR/$workspace_dir" ;;
  esac

  if [[ ! -f "$workspace_dir/Cargo.toml" ]]; then
    echo "Skipping $workspace_dir (no Cargo.toml found)" >&2
    continue
  fi

  if [[ "$workspace_dir" == "$RUST_DIR/gba_rust" ]]; then
    echo "Skipping rust/gba_rust (bare-metal target; no host tests)" >&2
    continue
  fi

  label="${workspace_dir#$ROOT_DIR/}"
  label="${label//\//_}"
  out_dir="$OUT_ROOT/$label"
  mkdir -p "$out_dir"

  echo "=== coverage: $label ==="
  echo "output: $out_dir"

  # Run from the workspace dir so its .cargo/config.toml and
  # rust-toolchain.toml are honored (same as run-rust-tests-and-lint.sh).
  (
    cd "$workspace_dir"
    echo "--- cargo llvm-cov (instrumented test run) ---"
    cargo llvm-cov --workspace --no-report
    echo "--- lcov ---"
    cargo llvm-cov report --lcov --output-path "$out_dir/lcov.info"
    echo "--- html ---"
    cargo llvm-cov report --html --output-dir "$out_dir"
  )
  echo ""
done

echo "Coverage reports written under $OUT_ROOT"
echo "Open e.g. $OUT_ROOT/rust/html/index.html in a browser."
