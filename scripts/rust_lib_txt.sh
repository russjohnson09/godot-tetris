#!/usr/bin/env bash
set -euo pipefail

# Builds all libraries under rust and places them in a txt file by project name using cargo-public-api 
# Example:
# cargo +stable install cargo-public-api
# rustup install nightly --profile minimal
# cargo public-api --manifest-path=./rust/Cargo.toml -p chess_core > ./docs/rustlib/chess_core.txt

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

# Get all workspace members with a lib target from the main workspace
# Use cargo metadata to find packages with lib target
cd "$RUST_DIR"
mapfile -t LIBS < <(cargo metadata --format-version=1 --no-deps 2>/dev/null | python3 -c "
import sys, json
data = json.load(sys.stdin)
for pkg in data['packages']:
    manifest = pkg.get('manifest_path', '')
    # Only packages in this workspace (not external deps)
    if manifest.startswith('$RUST_DIR/') and '/target/' not in manifest:
        has_lib = any('lib' in t['kind'] for t in pkg.get('targets', []))
        if has_lib:
            print(pkg['name'])
")

echo "Found ${#LIBS[@]} library crates in workspace: ${LIBS[*]}"

# Generate public API txt for each
for lib in "${LIBS[@]}"; do
    echo "Generating $DOCS_DIR/${lib}.txt ..."
    cargo +nightly public-api --manifest-path="$RUST_DIR/Cargo.toml" -p "$lib" > "$DOCS_DIR/${lib}.txt"
done

echo "Done. Files written to $DOCS_DIR/"
ls -la "$DOCS_DIR/"
