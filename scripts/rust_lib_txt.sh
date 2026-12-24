#!/usr/bin/env bash
set -euo pipefail

# Builds all libraries under rust and places them in a txt file by project name using cargo-public-api
# There is no shared rust/Cargo.toml workspace anymore: every game/tool
# is its own workspace rooted at rust/<name>/Cargo.toml, so this script
# discovers every manifest that declares a [workspace] table and runs
# cargo-public-api once per lib crate in each.
# Example:
# cargo +stable install cargo-public-api
# rustup install nightly --profile minimal
# cargo +nightly public-api --manifest-path=./rust/chess/Cargo.toml -p chess_core > ./docs/rustlib/chess_core.txt

REPO_ROOT="$(git rev-parse --show-toplevel)"
RUST_DIR="$REPO_ROOT/rust"
DOCS_DIR="$REPO_ROOT/docs/rustlib"

mkdir -p "$DOCS_DIR"

# Ensure nightly toolchain is installed (needed for cargo-public-api)
if ! rustup toolchain list | grep -q '^nightly'; then
    echo "Installing nightly toolchain..."
    rustup install nightly --profile minimal
fi

# Ensure cargo-public-api is available for nightly
if ! cargo +nightly public-api --version >/dev/null 2>&1; then
    echo "Installing cargo-public-api for nightly..."
    cargo +nightly install --force cargo-public-api
fi

# Every workspace root under rust/ is a Cargo.toml that declares a
# [workspace] table (member crates never do).
mapfile -t ROOTS < <(
    grep -rl '^\[workspace\]' --include=Cargo.toml "$RUST_DIR" |
    grep -v '/target/' | sort
)

TOTAL_LIBS=0
for root_manifest in "${ROOTS[@]}"; do
    root_dir="$(dirname "$root_manifest")"

    # Lib crates in this workspace (manifest_path keeps out path deps
    # that live in other workspaces, e.g. golf_kids -> golf/core).
    mapfile -t LIBS < <(cargo metadata --format-version=1 --no-deps \
        --manifest-path "$root_manifest" 2>/dev/null | python3 -c "
import sys, json
data = json.load(sys.stdin)
for pkg in data['packages']:
    manifest = pkg.get('manifest_path', '')
    if manifest.startswith('$root_dir/') and '/target/' not in manifest:
        has_lib = any('lib' in t['kind'] for t in pkg.get('targets', []))
        if has_lib:
            print(pkg['name'])
")

    if [[ ${#LIBS[@]} -eq 0 ]]; then
        continue
    fi

    echo "=== $root_dir (${#LIBS[@]} lib crates) ==="
    for lib in "${LIBS[@]}"; do
        echo "Generating $DOCS_DIR/${lib}.txt ..."
        cargo +nightly public-api --manifest-path="$root_manifest" -p "$lib" \
            > "$DOCS_DIR/${lib}.txt"
        TOTAL_LIBS=$((TOTAL_LIBS + 1))
    done
done

echo "Done. $TOTAL_LIBS library crates written to $DOCS_DIR/"
ls -la "$DOCS_DIR/"
