#!/usr/bin/env bash
set -euo pipefail

# Run Rust tests and clippy lint for all projects under rust/.
#
# Covers every workspace root under rust/ — the per-game workspaces
# (canasta, chess, checkers, ...), standalone projects, and
# rust/egui_apps (which covers sqlite_chat's former workspace).
#
# Usage:
#   ./scripts/run-rust-tests-and-lint.sh [--clean] [--install-sccache] [--update-locks] [--jobs N]
#
#   --clean   Run `cargo clean` in each workspace before testing.
#             Use this to force a full rebuild from scratch (e.g.
#             after a toolchain or dependency change); without it,
#             cargo reuses existing target/ artifacts.
#
#   --update-locks
#             Run `cargo update` in each workspace before testing.
#             Refreshes every Cargo.lock to the newest semver-
#             compatible versions and rewrites the lockfiles (review
#             the diff afterwards). Useful for picking up shared
#             dependency releases across workspaces; note it can also
#             pull in releases published very recently.
#
#   --install-sccache
#             Run `cargo install sccache --locked` first if sccache is
#             not already on PATH (one-time; compiles from source, so
#             it is slow). sccache is used as RUSTC_WRAPPER whenever
#             it is available, which caches dependency builds across
#             workspaces and across `cargo clean`.
#
#   --jobs N   Run up to N workspaces concurrently (default: 1,
#             serial). The workspaces have independent target/
#             directories, so there is no cargo lock contention;
#             parallel rustc processes do compete for CPU and RAM.
#             With N > 1 each workspace's output is captured to a
#             per-workspace log and only failures are printed, in a
#             summary at the end (logs are kept in a temp dir whose
#             path is printed).
#
#   --godot-extensions
#             Only test/lint the Rust GDExtension crates (the same
#             spec list .github/actions/build-gdextensions uses),
#             via `cargo test/clippy -p <pkg>` inside each crate's
#             workspace. Local-use only; CI inlines the same specs in
#             .github/workflows/rust-checks.yml.
#
# The script exits on the first failure (set -e) when running
# serially; with --jobs N > 1 it runs every workspace and exits
# non-zero if any failed. To keep going after a failure in serial
# mode, run with `bash -x` or relax `set -e` manually.

CLEAN=0
INSTALL_SCCACHE=0
UPDATE_LOCKS=0
JOBS=1
GODOT_EXTENSIONS=0

while [[ "$#" -gt 0 ]]; do
  case "$1" in
    --clean)
      CLEAN=1
      ;;
    --install-sccache)
      INSTALL_SCCACHE=1
      ;;
    --update-locks)
      UPDATE_LOCKS=1
      ;;
    --godot-extensions)
      GODOT_EXTENSIONS=1
      ;;
    --jobs | -j)
      JOBS="${2:-}"
      shift
      ;;
    --jobs=*)
      JOBS="${1#--jobs=}"
      ;;
    --help | -h)
      sed -n '4,47p' "$0"
      exit 0
      ;;
    *)
      echo "ERROR: unknown option '$1'" >&2
      exit 2
      ;;
  esac
  shift
done

if ! [[ "$JOBS" =~ ^[1-9][0-9]*$ ]]; then
  echo "ERROR: --jobs requires a positive integer (got '${JOBS}')" >&2
  exit 2
fi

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
  # Optional package name: restrict cargo test/clippy to -p <pkg>
  # instead of the whole workspace (used by --godot-extensions).
  local pkg="${3:-}"
  local dir
  dir="$(dirname "$manifest")"
  echo "=== $label ==="
  echo "Manifest: $manifest"
  # Run from the project directory so its `.cargo/config.toml` and
  # `rust-toolchain.toml` are honored (cargo discovers both by walking
  # up from the CWD, not from `--manifest-path`).
  (
    cd "$dir"
    if [[ "$UPDATE_LOCKS" -eq 1 ]]; then
      echo "--- cargo update ---"
      cargo update
    fi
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
    elif [[ -n "$pkg" ]]; then
      echo "--- cargo test -p $pkg ---"
      cargo test -p "$pkg"
      echo "--- cargo clippy -p $pkg ---"
      cargo clippy -p "$pkg" --all-targets -- -D warnings
    else
      echo "--- cargo test ---"
      cargo test --workspace
      echo "--- cargo clippy ---"
      cargo clippy --workspace -- -D warnings
    fi
  )
  echo ""
}

# Run every entry in work_items ("manifest|label" pairs) with up to
# JOBS concurrent subshells. Output goes to per-workspace logs; a
# summary of ok/FAIL is printed at the end and failed logs are dumped
# inline. Returns non-zero if any workspace failed.
run_parallel() {
  local logdir
  logdir="$(mktemp -d)"
  echo "Running ${#work_items[@]} workspaces, up to $JOBS at a time;"
  echo "per-workspace logs in $logdir"

  # Parallel arrays indexed together: running job pid, its label, its log.
  local -a pids=() plabels=() plogs=() results=()
  local item manifest label safe_label log i wstatus=0

  for item in "${work_items[@]}"; do
    # Throttle before launching: when JOBS are already running, block
    # on the oldest one. Younger jobs may finish first but their
    # statuses are still collectable later.
    if ((${#pids[@]} >= JOBS)); then
      wait "${pids[0]}" || wstatus=$?
      results+=("${plabels[0]}|${wstatus:-0}|${plogs[0]}")
      wstatus=0
      pids=("${pids[@]:1}")
      plabels=("${plabels[@]:1}")
      plogs=("${plogs[@]:1}")
    fi

    IFS='|' read -r manifest label pkg <<<"$item"
    safe_label="$(printf '%s' "$label" | tr '/ ' '__')"
    log="$logdir/$safe_label.log"
    ( run_for_manifest "$manifest" "$label" "$pkg" >"$log" 2>&1 ) &
    pids+=("$!")
    plabels+=("$label")
    plogs+=("$log")
  done
  for i in "${!pids[@]}"; do
    wait "${pids[$i]}" || wstatus=$?
    results+=("${plabels[$i]}|${wstatus:-0}|${plogs[$i]}")
    wstatus=0
  done

  local failed=0 entry status
  for entry in "${results[@]}"; do
    IFS='|' read -r label status log <<<"$entry"
    if [[ "$status" -eq 0 ]]; then
      echo "ok   - $label"
    else
      echo "FAIL - $label (exit $status)"
      echo "----- output: $log -----"
      cat "$log"
      failed=1
    fi
  done

  if (( failed )); then
    echo "One or more workspaces failed; logs kept in $logdir" >&2
    return 1
  fi
}

# Work list: "manifest|label" pairs. There is no longer a shared
# rust/Cargo.toml workspace — every game/tool is its own workspace.
work_items=()

# Standalone projects (kept in sync with the workspace roots under
# rust/, plus egui_apps and sqlite_chat's former workspace, which are
# covered via rust/egui_apps/Cargo.toml). The per-game workspaces
# split out of the old shared ggez workspace are listed first.
standalone_manifests=(
  "$RUST_DIR/canasta/Cargo.toml"
  "$RUST_DIR/checkers/Cargo.toml"
  "$RUST_DIR/chess/Cargo.toml"
  "$RUST_DIR/chinese_checkers/Cargo.toml"
  "$RUST_DIR/golf/Cargo.toml"
  "$RUST_DIR/klondike/Cargo.toml"
  "$RUST_DIR/klondike/klondike_godot/Cargo.toml"
  "$RUST_DIR/mancala/Cargo.toml"
  "$RUST_DIR/math_quiz/Cargo.toml"
  "$RUST_DIR/marbles/Cargo.toml"
  "$RUST_DIR/racing/Cargo.toml"
  "$RUST_DIR/peggle/Cargo.toml"
  "$RUST_DIR/pyramid/Cargo.toml"
  "$RUST_DIR/scrabble/Cargo.toml"
  "$RUST_DIR/tower_of_hanoi/Cargo.toml"
  "$RUST_DIR/wine_glasses/Cargo.toml"
  "$RUST_DIR/spider_solitaire/Cargo.toml"
  "$RUST_DIR/tripeaks/Cargo.toml"
  "$RUST_DIR/golf_kids/Cargo.toml"
  "$RUST_DIR/chat_firebase/Cargo.toml"
  "$RUST_DIR/checkers/checkers_godot/Cargo.toml"
  "$RUST_DIR/chess/chess_godot/Cargo.toml"
  "$RUST_DIR/crt_warp_shader/Cargo.toml"
  "$RUST_DIR/egui_apps/Cargo.toml"
  "$RUST_DIR/example_godot_extension/Cargo.toml"
  "$RUST_DIR/firebase/auth_godot/Cargo.toml"
  "$RUST_DIR/firebase/note_taker/Cargo.toml"
  "$RUST_DIR/gba_rust/Cargo.toml"
  "$RUST_DIR/loss/Cargo.toml"
  "$RUST_DIR/microphone/Cargo.toml"
  "$RUST_DIR/openrouter_chat/Cargo.toml"
  "$RUST_DIR/othello/Cargo.toml"
  "$RUST_DIR/p2p_chat/Cargo.toml"
  "$RUST_DIR/platformer/Cargo.toml"
  "$RUST_DIR/script-tools/Cargo.toml"
  "$RUST_DIR/sega_genesis_sound/Cargo.toml"
  "$RUST_DIR/secure_password_store/Cargo.toml"
  "$RUST_DIR/soundboard/Cargo.toml"
  "$RUST_DIR/speech_synthesis/Cargo.toml"
  "$RUST_DIR/spider_godot/Cargo.toml"
  "$RUST_DIR/stylophone/Cargo.toml"
  "$RUST_DIR/tetris/Cargo.toml"
  "$RUST_DIR/tetromino_sheet/Cargo.toml"
  "$RUST_DIR/tts_wrapper/Cargo.toml"
  "$RUST_DIR/tv_static_shader/Cargo.toml"
  "$RUST_DIR/webrtc_firebase/Cargo.toml"
  "$RUST_DIR/p2p_transport/Cargo.toml"
)

for manifest in "${standalone_manifests[@]}"; do
  if [[ ! -f "$manifest" ]]; then
    echo "Skipping missing manifest: $manifest" >&2
    continue
  fi
  # Label is the path relative to repo root for readability. The
  # trailing pkg field is empty for full-workspace runs.
  work_items+=("${manifest}|${manifest#$ROOT_DIR/}|")
done

# --godot-extensions: replace the sweep with just the GDExtension
# crates. Specs are "<dir under rust/>|<package>" pairs -- the same
# list .github/actions/build-gdextensions builds; an empty package
# means the crate is its own single-target workspace.
if [[ "$GODOT_EXTENSIONS" -eq 1 ]]; then
  work_items=()
  gdext_specs=(
    "checkers/checkers_godot|checkers_godot"
    "firebase/auth_godot|firebase_auth_godot"
    "klondike/klondike_godot|klondike_godot"
    "spider_godot|spider_godot"
    "chess/chess_godot|chess_godot"
    "crt_warp_shader|"
    "example_godot_extension|"
    "tv_static_shader|"
    "openrouter_chat|openrouter_chat_godot"
    "othello|othello_godot"
    "secure_password_store|secure_password_store_godot"
    "tetris|tetris_godot"
    "platformer|platformer_godot"
  )
  for spec in "${gdext_specs[@]}"; do
    dir="${spec%%|*}"
    pkg="${spec#*|}"
    manifest="$RUST_DIR/$dir/Cargo.toml"
    if [[ ! -f "$manifest" ]]; then
      echo "Skipping missing manifest: $manifest" >&2
      continue
    fi
    work_items+=("${manifest}|rust/${dir}|${pkg}")
  done
fi

if [[ "$JOBS" -le 1 ]]; then
  for item in "${work_items[@]}"; do
    IFS='|' read -r manifest label pkg <<<"$item"
    run_for_manifest "$manifest" "$label" "$pkg"
  done
else
  run_parallel
fi

echo "All Rust tests and clippy checks passed."
