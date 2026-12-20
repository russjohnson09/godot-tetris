#!/usr/bin/env bash
# create_note_anon.sh — Minimal script: sign in anonymously, create one note.
# Usage: ./create_note_anon.sh [NOTE_TITLE] [NOTE_CONTENT]
set -euo pipefail

TITLE="${1:-my first note}"
CONTENT="${2:-Hello world!}"

cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker -- \
  anon-create --note "$TITLE" --content "$CONTENT"
