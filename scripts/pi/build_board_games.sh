#!/usr/bin/env bash
# Build godot/board_games for Linux arm64 on a Raspberry Pi.
#
# The tracked project includes a Linux ARM64 export preset and Linux arm64
# GDExtension entries. This script builds the Rust GDExtensions for the
# aarch64 host, imports the project, exports it, and writes the zip to
# godot/board_games/build/.
#
# Usage:
#   ./scripts/pi/build_board_games.sh [--release] [--extensions-only] [--skip-extensions]
#
# Environment:
#   CARGO_JOBS=1   Cargo parallelism for each crate. The default of 1 is
#                  intentionally conservative for a 1 GB Raspberry Pi 3.

set -euo pipefail

GODOT_VERSION="4.8"
PROFILE="debug"
EXPORT_PRESET="Linux ARM64"
EXTENSIONS_ONLY=false
SKIP_EXTENSIONS=false
CARGO_JOBS="${CARGO_JOBS:-1}"

usage() {
    cat <<'EOF'
Usage:
  ./scripts/pi/build_board_games.sh [--release] [--extensions-only] [--skip-extensions]

Options:
  --release          Build release-profile Rust libraries and use Godot's release export
  --debug            Build debug-profile Rust libraries and use Godot's debug export (default)
  --extensions-only  Build and verify the Rust GDExtensions, then stop before export
  --skip-extensions  Do not rebuild Rust GDExtensions; only verify the expected libraries exist

Environment:
  CARGO_JOBS=1       Cargo parallelism for each crate. The default of 1 is
                     intentionally conservative for a 1 GB Raspberry Pi 3.
EOF
}

while (($#)); do
    case "$1" in
        --release)
            PROFILE="release"
            ;;
        --debug)
            PROFILE="debug"
            ;;
        --extensions-only)
            EXTENSIONS_ONLY=true
            ;;
        --skip-extensions)
            SKIP_EXTENSIONS=true
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "error: unknown argument '$1'" >&2
            usage >&2
            exit 2
            ;;
    esac
    shift
done

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
PROJECT_DIR="$ROOT_DIR/godot/board_games"
OUTPUT_BASENAME="BoardGamesLinuxARM64-${PROFILE}.zip"

CRATES=(
    "rust/checkers/checkers_godot:checkers_godot"
    "rust/chess/chess_godot:chess_godot"
    "rust/firebase/auth_godot:firebase_auth_godot"
    "rust/klondike/klondike_godot:klondike_godot"
    "rust/spider_godot:spider_godot"
    "rust/tripeaks/tripeaks_godot:tripeaks_godot"
    "rust/golf/golf_godot:golf_godot"
)

log_section() {
    printf '\n=== %s ===\n' "$1"
}

fail() {
    echo "error: $*" >&2
    exit 1
}

require_command() {
    local command_name="$1"
    local install_hint="${2:-}"
    if ! command -v "$command_name" >/dev/null 2>&1; then
        if [[ -n "$install_hint" ]]; then
            fail "missing required command '$command_name'. $install_hint"
        fi
        fail "missing required command '$command_name'"
    fi
}

project_has_lfs_pointers() {
    python3 - "$PROJECT_DIR" <<'PY'
from pathlib import Path
import sys

project_dir = Path(sys.argv[1])
for path in project_dir.rglob("*"):
    if not path.is_file() or ".godot" in path.parts or "build" in path.parts:
        continue
    try:
        if path.read_bytes().startswith(b"version https://git-lfs.github.com/spec/v1"):
            sys.exit(0)
    except OSError:
        pass
sys.exit(1)
PY
}

ensure_lfs_assets() {
    if ! project_has_lfs_pointers; then
        echo "Git LFS assets: present"
        return
    fi

    require_command git-lfs "Install Git LFS or run ~/.local/bin/git-lfs if it is not on PATH."
    echo "Git LFS assets: downloading missing board_games files"
    git -C "$ROOT_DIR" lfs pull --include="godot/board_games/**"

    if project_has_lfs_pointers; then
        fail "some board_games assets are still Git LFS pointer files after git lfs pull"
    fi
}

build_extension_libraries() {
    local cargo_profile_args=()
    if [[ "$PROFILE" == "release" ]]; then
        cargo_profile_args+=(--release)
    fi

    log_section "Building Rust GDExtensions ($PROFILE, cargo jobs: $CARGO_JOBS)"
    local spec dir pkg
    for spec in "${CRATES[@]}"; do
        dir="${spec%%:*}"
        pkg="${spec#*:}"
        echo "--- $pkg"
        cargo build \
            --manifest-path "$ROOT_DIR/$dir/Cargo.toml" \
            -p "$pkg" \
            --jobs "$CARGO_JOBS" \
            "${cargo_profile_args[@]}"
    done
}

verify_extension_libraries() {
    log_section "Verifying Rust GDExtension libraries"
    local spec dir pkg library file_description
    for spec in "${CRATES[@]}"; do
        dir="${spec%%:*}"
        pkg="${spec#*:}"
        library="$ROOT_DIR/$dir/target/$PROFILE/lib$pkg.so"
        [[ -f "$library" ]] || fail "missing $library"
        file_description="$(file -b "$library")"
        if ! grep -qi aarch64 <<<"$file_description"; then
            fail "$library is not an aarch64 shared object: $file_description"
        fi
        echo "ok - $library"
    done
}

ensure_export_templates() {
    local templates_dir="$HOME/.local/share/godot/export_templates/${GODOT_VERSION}.stable"
    local debug_template="$templates_dir/linux_debug.arm64"
    local release_template="$templates_dir/linux_release.arm64"
    local version_file="$templates_dir/version.txt"

    if [[ -f "$debug_template" && -f "$release_template" && -f "$version_file" ]]; then
        echo "Godot export templates: present"
        return
    fi

    require_command curl
    require_command unzip
    require_command sha512sum

    log_section "Downloading Godot $GODOT_VERSION export templates"
    echo "Linux arm64 templates are missing. Downloading the complete template archive once (about 1.3 GB compressed)."

    local tmp_dir
    tmp_dir="$(mktemp -d)"
    local base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"
    local archive_name="Godot_v${GODOT_VERSION}-stable_export_templates.tpz"

    curl -fL --retry 3 -o "$tmp_dir/templates.tpz" "$base_url/$archive_name"
    curl -fL --retry 3 -o "$tmp_dir/SHA512-SUMS.txt" "$base_url/SHA512-SUMS.txt"

    local expected actual
    expected="$(awk -v name="$archive_name" '$2 == name { print $1 }' "$tmp_dir/SHA512-SUMS.txt")"
    actual="$(sha512sum "$tmp_dir/templates.tpz" | awk '{ print $1 }')"
    [[ -n "$expected" ]] || fail "could not find $archive_name in SHA512-SUMS.txt"
    [[ "$actual" == "$expected" ]] || fail "export template checksum mismatch"

    mkdir -p "$templates_dir"
    unzip -q -j "$tmp_dir/templates.tpz" \
        '*linux_debug.arm64' \
        '*linux_release.arm64' \
        '*version.txt' \
        -d "$templates_dir"

    rm -rf "$tmp_dir"

    [[ -f "$debug_template" ]] || fail "template extraction did not produce $debug_template"
    [[ -f "$release_template" ]] || fail "template extraction did not produce $release_template"
    [[ -f "$version_file" ]] || fail "template extraction did not produce $version_file"
    echo "Godot export templates: installed in $templates_dir"
}

import_project() {
    log_section "Importing Godot project"
    echo "This can take several minutes and use most of the Pi's memory on the first run."
    xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy --path "$PROJECT_DIR" --import
}

export_project() {
    local export_flag="--export-debug"
    if [[ "$PROFILE" == "release" ]]; then
        export_flag="--export-release"
    fi

    log_section "Exporting Linux arm64 $PROFILE build"
    mkdir -p "$PROJECT_DIR/build"
    (
        cd "$PROJECT_DIR"
        xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy "$export_flag" "$EXPORT_PRESET" "build/$OUTPUT_BASENAME"
    )

    [[ -s "$PROJECT_DIR/build/$OUTPUT_BASENAME" ]] || fail "export did not produce $PROJECT_DIR/build/$OUTPUT_BASENAME"
    ls -lh "$PROJECT_DIR/build/$OUTPUT_BASENAME"
    file "$PROJECT_DIR/build/$OUTPUT_BASENAME"
}

main() {
    if [[ "$(uname -m)" != "aarch64" ]]; then
        fail "this script currently supports only 64-bit ARM Linux (aarch64); uname -m reports $(uname -m)"
    fi

    if [[ -f "$HOME/.cargo/env" ]]; then
        # shellcheck disable=SC1091
        source "$HOME/.cargo/env"
    fi

    require_command python3
    require_command git
    require_command file
    if [[ "$SKIP_EXTENSIONS" != true ]]; then
        require_command cargo "Install Rust first, for example with rustup: https://rustup.rs/"
    fi
    require_command godot "Install Godot $GODOT_VERSION Linux arm64 first; on this machine it is expected at ~/.local/bin/godot."
    require_command xvfb-run "Install xvfb first; the board_games editor import is unreliable without a virtual display."

    log_section "Build configuration"
    echo "Project: $PROJECT_DIR"
    echo "Preset:  $EXPORT_PRESET"
    echo "Profile: $PROFILE"
    echo "Output:  $PROJECT_DIR/build/$OUTPUT_BASENAME"
    echo "Memory:"
    free -h | sed -n '1,3p'
    echo "Disk:"
    df -h "$ROOT_DIR" "$HOME" | awk 'NR == 1 || NR == 2'

    ensure_lfs_assets

    if [[ "$SKIP_EXTENSIONS" == true ]]; then
        echo "Skipping Rust extension builds by request."
    else
        build_extension_libraries
    fi
    verify_extension_libraries

    if [[ "$EXTENSIONS_ONLY" == true ]]; then
        log_section "Done"
        echo "Rust GDExtensions built successfully; export skipped by --extensions-only."
        exit 0
    fi

    ensure_export_templates
    import_project
    export_project

    log_section "Done"
    echo "Built $PROJECT_DIR/build/$OUTPUT_BASENAME"
}

main
