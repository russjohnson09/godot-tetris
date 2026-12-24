#!/usr/bin/env bash
# Script that creates / updates the rustdoc json file under ./rust/rustdocs/chess_core.json
# This is built using
# cargo +nightly rustdoc --manifest-path=./rust/chess/Cargo.toml -p chess_core --lib -- -Z unstable-options --output-format json
# But has been reformatted to be more human readable using a command in ./rust/script-tools (new lines w/ indentation)

set -euo pipefail

REPO_ROOT="$(git rev-parse --show-toplevel)"
RUSTPATH="$REPO_ROOT/rust"

# Generate the raw rustdoc JSON (written by rustdoc to target/doc/chess_core.json).
cargo +nightly rustdoc --manifest-path="$RUSTPATH/chess/Cargo.toml" \
    -p chess_core --lib -- -Z unstable-options > /dev/null 2>&1

# Reformat with the script-tools 'pretty-json' command and save to rust/rustdocs/chess_core.json.
mkdir -p "$RUSTPATH/rustdocs"
cargo run -q --manifest-path="$RUSTPATH/script-tools/Cargo.toml" --bin script-tools -- pretty-json \
    < "$RUSTPATH/chess/target/doc/chess_core.json" \
    > "$RUSTPATH/rustdocs/chess_core.json"

echo "Created/updated $RUSTPATH/rustdocs/chess_core.json"
