# Web release blockers — godot-tetris checkers

Status: **blocked upstream** (godot-rust wasm support). Groundwork is in
place; web export cannot succeed until godot-rust ships working wasm32
support (or draft PR godot-rust/gdext#1741 lands).

## Symptom

Exporting `godot/checkers` to Web fails / warns:

```
[GDExtension]: No "wasm32" library found for GD Extension:
"res://CheckersGodot.gdextension".
```

`CheckersGodot.gdextension` and `FirebaseAuth.gdextension` have no
`web.*.wasm32` entries because the Rust extensions cannot be compiled
to wasm32 with any released godot-rust version.

## Upstream blockers (verified Dec 2026)

Every released `godot` crate fails `cargo check/build` for both
`wasm32-unknown-unknown` and `wasm32-unknown-emscripten`:

| godot version | Failure |
|---|---|
| 0.2.4 (previous pin) | No wasm support at all. |
| 0.5.6 (latest crates.io) | `godot-core` `rust_variant.rs` const assert: `RustVariant` (align 8) vs `OpaqueVariant` (`Opaque<N>` is `repr(C, align(4))` on all 32-bit targets in `godot-ffi/src/opaque.rs`). Unconditional — cannot be cfg'd out. Fails on both wasm targets. `master` still has both bugs. |
| 0.4.5 | `godot-ffi` generated `gdextension_interface.rs` asserts hardcode 64-bit pointer sizes/offsets (`size_of::<T>() - N` underflows on wasm32). `api-custom-json` does not help — the mismatch is pointer width, not Godot version. |

The only known fix is **draft PR godot-rust/gdext#1741**
(`RestedWicked:feat/full-wasm-support`, unmerged, self-described as
experimental). It explicitly fixes "alignment for opaque godot
builtins & FFI layout bugs" and adds an opt-in `wasm32-unknown-unknown`
side-module target that does not need emsdk. Depending on a personal
draft PR was declined for now.

## Groundwork already committed (`4b425ca`)

- `checkers_godot` and `firebase_auth_godot` migrated `godot` 0.2 →
  **0.4.5** (last release line without the broken `RustVariant`
  layout check). Small API migration (`VarDictionary`,
  `GString::from(&str)`, `get_tree()` → `Option`); native
  `cargo build` verified clean.
- `rust/checkers/checkers_godot/wasm_stubs/checkers_network/` — stub
  crate with the same API surface as `checkers_network`: pure
  wire-protocol helpers (`format_move`/`parse_move`,
  rematch messages, game-name generation) work identically;
  `host_with_game_name`/`join`/`fetch_hosted_games` return
  "unavailable on web" errors. Wired via a
  `cfg(target_family = "wasm")` dependency + `use ... as
  checkers_network` alias, so `lib.rs` is target-agnostic.
- `web` cargo feature in `checkers_godot`
  (`godot/experimental-wasm` + `experimental-wasm-nothreads`),
  `.cargo/config.toml` wasm32 `+atomics` rustflag (required for
  correct i64 alignment / `OpaqueVariant` layout), and a
  no-`std::thread` path for the hosted-games fetch
  (`std::thread::spawn` panics on wasm).

## Still needed to unblock (once godot-rust wasm works)

1. Bump `godot` to a wasm-capable release (or the PR branch) in
   `checkers_godot` **and** `firebase_auth_godot`; re-verify the API
   migration (master/0.6-dev may differ from 0.4.5).
2. Same stub treatment for `auth_godot`'s deps
   (`chat_firebase`, `secure_password_store_core` — reqwest/rustls/
   keyring do not compile for wasm). Not yet done.
3. `web.debug.wasm32` / `web.release.wasm32` entries in
   `CheckersGodot.gdextension` and `FirebaseAuth.gdextension`
   (nothreads vs `.threads.` variants must match the export
   preset's thread-support setting).
4. A Web export preset in `godot/checkers/export_presets.cfg`
   (none exists today — only Android and Linux presets).
5. Toolchain per godot-rust book: for the emscripten path, nightly
   rustc + `rust-src` + `-Zbuild-std` + emsdk 3.1.74; the PR's
   `wasm32-unknown-unknown` path avoids emsdk.
6. Headless export verification
   (`godot --headless --export-release Web ...`).

## Phase 2/3 scope (online play on web — not started)

Even with a compiling extension, online play needs a real web
network stack; none of the native deps work on wasm:

- `chat_firebase`/`webrtc_firebase` (reqwest + rustls REST) → port
  Firebase Auth + Firestore signaling to `fetch` (web-sys or Godot
  `HTTPRequest`; both are CORS-capable for Google's APIs).
- `checkers_network`'s `webrtc`/`rtc`/tokio stack → rewrite on
  browser `RTCPeerConnection`/`RTCDataChannel` (web-sys) or Godot's
  own `WebRTCPeerConnection`/`WebRTCDataChannel` GDScript classes.
  The wire protocol is plain strings over one data channel plus
  Firestore REST polling — small surface, fully interoperable with
  the native clients.
- `std::thread`/tokio runtimes → single-threaded async on wasm.
- `firebase_auth_godot` secure-token store (OS keychain) → web
  fallback (`user://` or localStorage).
- `main.tscn` instances `FirebaseAuth` directly; a missing class on
  web must degrade gracefully (online popup already null-checks
  `auth`).

## References

- godot-rust book, Export to Web:
  https://godot-rust.github.io/book/toolchain/export-web.html
  (page is stale — still describes the emscripten/nightly flow;
  crates.io `godot` 0.5.x docs describe `wasm32-unknown-unknown`)
- Draft PR: https://github.com/godot-rust/gdext/pull/1741
- Multi-extension wasm bug: https://github.com/godot-rust/gdext/issues/968
