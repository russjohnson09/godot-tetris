# Checkers Firebase Stay Logged In

This document records the security details for the Firebase sign-in integration shared by the Godot projects (`rust/firebase/auth_godot/src/lib.rs`, surfaced to GDScript as the `FirebaseAuth` node; the checkers-side signalling calls live in `rust/checkers/checkers_godot/src/lib.rs` and `rust/checkers/network/src/lib.rs`).

## Purpose

Ensures the games maintain their login state across sessions on Firebase when running against the Godot editor. It documents the JNI layer, credential flow, and how the extension keeps the session alive during play.

## Key Sections

- **rust/firebase/auth_godot/src/lib.rs** — `FirebaseAuth` node: sign-in/sign-up/anonymous calls, anonymous → email/password account linking (`link_account`/`is_anonymous`, backed by `chat_firebase`'s `accounts:update` call), secure-store persistence of the refresh token, background ID-token renewal.
- **rust/firebase/auth_godot/src/android_context_init.rs** — JNI `ndk-context` init so the Android Keystore-backed secure store works in a stock Godot export.
- **rust/checkers/network/src/lib.rs** — Firestore signalling / hosted-game list calls that consume the ID token the auth node hands out via `prepare_for_signalling`.

See `rust/firebase/auth_godot/src/lib.rs` for full implementation.
For the secure-store mechanics and the Windows/DPAPI risk analysis,
see `docs/technical/security/SESSION_TOKEN_STORAGE.MD`.
