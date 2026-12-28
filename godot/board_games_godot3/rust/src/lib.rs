//! `board_games_godot3` GDNative library: every Godot-facing logic
//! node for `godot/board_games_godot3` in one `.so`/`.dll` — the six
//! game cores (`KlondikeCore`, `SpiderCore`, `GolfCore`,
//! `TriPeaksCore`, `ChessCore`, `CheckersCore`) plus the shared
//! `FirebaseAuth` sign-in node.
//!
//! Each module is the same node that used to live in its own
//! `godot/<name>_godot3/rust` crate; class names are unchanged, so the
//! project's `.tscn` `NativeScript` resources only needed their
//! `*.gdnlib` path repointed to `res://board_games_godot3.gdnlib` —
//! no GDScript changes.
//!
//! Checkers online play is stubbed unconditionally: every
//! `checkers_network::` path in `checkers` resolves to the
//! `checkers_network_wasm` stub (same API surface, "unavailable"
//! errors), so host/join/list do nothing — the GDScript call sites
//! stay unchanged.

mod checkers;
mod chess;
mod firebase_auth;
mod golf;
mod klondike;
mod spider;
mod tripeaks;

use gdnative::prelude::*;

fn init(handle: InitHandle) {
    handle.add_class::<klondike::KlondikeCore>();
    handle.add_class::<spider::SpiderCore>();
    handle.add_class::<golf::GolfCore>();
    handle.add_class::<tripeaks::TriPeaksCore>();
    handle.add_class::<chess::ChessCore>();
    handle.add_class::<checkers::CheckersCore>();
    handle.add_class::<firebase_auth::FirebaseAuth>();
}

godot_init!(init);
