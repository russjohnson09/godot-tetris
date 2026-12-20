# OPENCODE_IMPLEMENT.MD — note_taker GUI fix

## Summary

Fixed bugs that prevented `cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui` from compiling/running.

## Root cause

The `gui/src/main.rs` was written against a `FirestoreClient` API that does not exist in `src/lib.rs`:

- `FirestoreClient::new(config, id_token)` (two-arg constructor) — library uses one-arg `new(config)`.
- `FirestoreClient::sign_in_anonymously()`, `sign_in_with_email()`, `sign_up_with_email()`, `refresh_session()` — not implemented.
- `FirestoreClient::with_user_id()` — removed from library.
- Missing `log: Vec<String>` field on `NoteGuiApp` (calls used `self.log` as if it were a field).
- Unused `Instant` import and unused `from_session` associated function.
- Borrow checker error: `self.session.as_ref().unwrap()` held across a closure that also mutates `*self`.

## Changes

### `rust/firebase/note_taker/src/lib.rs`
- Added `IDENTITY_TOOLKIT_BASE`, `SECURE_TOKEN_URL` constants for Firebase Auth endpoints.
- Added `AuthSession` struct and `parse_auth_response()` helper (mirrors `rust/chat_firebase`).
- Added `Auth`/`AuthSession` methods to `FirestoreClient`: `new(config)` (one-arg), `sign_in_with_email()`, `sign_up_with_email()`, `sign_in_anonymously()`, `refresh_session()`, `with_user_id()`, `with_session()`, `user_id()`.
- Added `clean_required()` helper.
- Changed note operations (`create_note`, `get_note`, `list_notes`, `update_note`) to use the `authed()` bearer-auth wrapper so signed-in requests carry `Authorization: Bearer <id_token>`.

### `rust/firebase/note_taker/gui/src/main.rs`
- Removed unused `Instant` import.
- Added missing `log: Vec<String>` field to `NoteGuiApp`.
- Removed unused `from_session` associated function.
- Rewrote sign-in thread closures to clone `email`/`password`/`note_id` before moving into the `move` closure so the post-spawn log message can still use them.
- Borrow fix: `let active = self.session.clone();` inside the signed-in panel so the closure only captures `active`, not `*self`.
- `create_note` now uses `let mut client = ...`.

### `rust/firebase/note_taker/README.MD`
- Fixed library example: `FirestoreClient::new(config)` (one-arg) instead of `new(config, None)`.
- Removed reference to nonexistent `gui/README.MD`; points to the "GUI" section in this README instead.

## Verification
- `cargo build --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui` — clean
- `cargo clippy --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker` — clean
- `cargo clippy --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui` — clean
- `cargo test --manifest-path rust/firebase/note_taker/Cargo.toml --workspace` — 9 tests pass (5 lib + 4 gui)
- `cargo run --manifest-path rust/firebase/note_taker/Cargo.toml -p note_taker_gui -- --check` — exits 0, prints resolved config
- GUI window launches (`cargo run -p note_taker_gui`) — runs in an environment with a display.

## Notes
- The GUI needs an X11/Wayland/Windows display server to open its egui window; on headless CI use `--check` (config-only, no network) instead.
- System libraries for Linux GUI builds are listed in the README ("Building and running").
