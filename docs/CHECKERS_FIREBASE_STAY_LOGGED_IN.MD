# Checkers Firebase Stay Logged In

This document records the security details for the Firebase sign-in integration in the Godot 3 board-games project (`godot/board_games_godot3/rust/src/firebase_auth.rs`, surfaced to GDScript as the `FirebaseAuth` node; the checkers-side signalling calls live in `godot/board_games_godot3/rust/src/checkers.rs` and `rust/checkers/network/src/lib.rs`).

## Purpose

Ensures the games maintain their login state across sessions on Firebase when running against the Godot editor. It documents the JNI layer, credential flow, and how the extension keeps the session alive during play.

## Key Sections

- **godot/board_games_godot3/rust/src/firebase_auth.rs** — `FirebaseAuth` node: sign-in/sign-up/anonymous calls, anonymous → email/password account linking (`link_account`/`is_anonymous`, backed by `chat_firebase`'s `accounts:update` call), secure-store persistence of the refresh token, background ID-token renewal.
- **godot/board_games_godot3/rust/src/firebase_auth/android_context_init.rs** — JNI `ndk-context` init so the Android Keystore-backed secure store works in a stock Godot export.
- **rust/checkers/network/src/lib.rs** — Firestore signalling / hosted-game list calls that consume the ID token the auth node hands out via `prepare_for_signalling`.

See `godot/board_games_godot3/rust/src/firebase_auth.rs` for full implementation.
For the secure-store mechanics and the Windows/DPAPI risk analysis,
see `docs/technical/security/SESSION_TOKEN_STORAGE.MD`.
