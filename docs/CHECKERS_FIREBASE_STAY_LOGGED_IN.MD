# Checkers Firebase Stay Logged In

This document records the security details for the Checkers Godot project's Firebase integration (`rust/checkers/checkers_godot/src/lib.rs:1754`, `rust/checkers/checkers_godot/src/lib.rs:79`).

## Purpose

Ensures Checkers maintains its login state across sessions on Firebase when running against the Godot editor. It documents the JNI layer, credential flow, and how the extension keeps the session alive during play.

## Key Sections

- **lib.rs:79** — `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD`
- **network/src/lib.rs:104** — `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD`

See `rust/checkers/checkers_godot/src/lib.rs` for full implementation.
