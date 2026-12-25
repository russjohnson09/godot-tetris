# Rust Godot extensions

The `*_godot` crates under `rust/` are [godot-rust](https://godot-rust.github.io/book/intro/)
GDExtensions: each builds a `cdylib` (`.so`/`.dll`) that a Godot 4
project under `godot/` loads through a `.gdextension` file.

## How loading works

Each `.gdextension` file points straight at the crate's `target/`
output — e.g.
`rust/checkers/checkers_godot/target/debug/checkers_godot.dll`.
That means `cargo check`/`clippy`/`test` do **not** update what the
Godot editor runs: after changing an extension crate or any dependency
it links, rebuild the cdylib:

```bash
cargo build --manifest-path rust/<game>/<name>_godot/Cargo.toml
```

Match the `debug` profile the `.gdextension`'s `*.debug.*` entries
point at.

## Extension crates → Godot projects

| Crate | Godot project | `.gdextension` |
|-------|---------------|----------------|
| `rust/tetris/tetris_godot` | `godot/tetris` | `TetrisGodot.gdextension` |
| `rust/checkers/checkers_godot` | `godot/checkers`, `godot/board_games` | `CheckersGodot.gdextension` |
| `rust/chess/chess_godot` | `godot/board_games` | `ChessGodot.gdextension` |
| `rust/klondike/klondike_godot` | `godot/board_games` | `KlondikeGodot.gdextension` |
| `rust/tripeaks/tripeaks_godot` | `godot/board_games` | `TripeaksGodot.gdextension` |
| `rust/spider_godot` | `godot/board_games` | `SpiderGodot.gdextension` |
| `rust/othello/othello_godot` | `godot/othello` | `OthelloGodot.gdextension` |
| `rust/platformer/platformer_godot` | `godot/platformer` | `PlatformerGodot.gdextension` |
| `rust/openrouter_chat/openrouter_chat_godot` | `godot/openrouter_chat` | `OpenRouterChatGodot.gdextension` |
| `rust/firebase/auth_godot` | `godot/checkers`, `godot/board_games` | `FirebaseAuth.gdextension` |
| `rust/secure_password_store/secure_password_store_godot` | `godot/secure_password_store`, `godot/devin_chat` | `SecurePasswordStore.gdextension` |
| `rust/crt_warp_shader` | `godot/crt_warp_shader` | `CrtWarpShader.gdextension` |
| `rust/tv_static_shader` | `godot/tv_static_shader` | `TvStaticShader.gdextension` |
| `rust/example_godot_extension` | `godot/example_extension` | `ExampleGodotExtension.gdextension` |
| `rust/soundboard/soundboard_godot` | not currently wired into a `godot/` project (the `soundboard` crate is linked directly into `othello_godot` instead) | `rust/soundboard/SoundboardGodot.gdextension` |

## House conventions

- **`register-docs` feature.** The `godot` dependency in every
  `*_godot` crate's `Cargo.toml` must include
  `features = ["register-docs"]` (plus `experimental-threads` where
  the Android target needs it) so `///` doc comments on `#[func]`s and
  `#[class]`es are embedded in the library and show up in the editor's
  API docs/tooltips. New extensions must do this from the start.
- **Enums over the FFI boundary.** godot-rust can't register real
  Godot enum types (upstream issue godot-rust/gdext#890), so a
  `#[func]` taking an enum derives `GodotConvert, Var` with
  `#[godot(via = i64)]` and the class exposes each variant as a
  `#[constant]` built from the discriminant. GDScript calls e.g.
  `core.start_game(ChessCore.GAME_MODE_AI, ...)`. See
  `rust/chess/chess_godot/src/lib.rs` for the pattern.
- **Assume extensions are built.** GDScript may reference extension
  classes directly (`var core: ChessCore`) — no fallback paths for a
  missing extension.
- **No `:=` inference on extension calls.** `#[func]`s return
  `Variant`, which breaks `:=` type inference in GDScript; use an
  explicit type or a plain `var`.
- **Front-end stays thin.** Rules live in the display-independent
  `core` crate; the `*_godot` crate is only the engine-facing wrapper
  (nodes, signals, marshalling). See
  [Rust overview](Rust-Overview).

## Testing

Godot-side behavior is checked headlessly — a script that
`extends SceneTree`, run with `godot --headless --path godot/<project>
-s res://tests/test_<name>.gd`, exiting 0/1 for CI. Extension crates
also carry ordinary `cargo test` unit tests for their Rust-side logic.
See [Rust build & test](Rust-Build-And-Test).
