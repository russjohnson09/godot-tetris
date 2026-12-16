# godot_othello

A Godot 4 project that runs a fully playable game of Othello (Reversi)
implemented entirely in Rust. The game logic lives in the shared
`othello_game` crate (`rust/othello`) and is exposed to Godot through the
`othello_godot` GDExtension (`rust/othello/othello_godot`), which provides a
single custom node, `OthelloCore` (a `Node2D`). That node draws the board,
handles keyboard/mouse input, runs the AI, and plays sounds — the Godot
project itself contains no game code. Its black/white piece sprites are
configurable in the editor (see "Configurable piece sprites" below).

## Godot extensions used

This project uses exactly **one** GDExtension:

| Extension file | Rust crate | Entry point | Objects it creates |
|---|---|---|---|
| `OthelloGodot.gdextension` (`entry_symbol = "gdext_rust_init"`, `compatibility_minimum = 4.1`, `reloadable = true`) | `othello_godot` (`rust/othello/othello_godot`, built on the `godot` godot-rust crate 0.2 — https://godot-rust.github.io/book/intro/) | `OthelloGodot` (`#[gdextension] impl ExtensionLibrary`) in `rust/othello/othello_godot/src/lib.rs` | `OthelloCore` (a `Node2D`) — the only object created by any extension in this project |

Supporting (non-extension) Rust crates linked into that library:

- `othello_game` (`rust/othello`) — board rules and AI; plain Rust, not a
  GDExtension, so it registers no Godot types.
- `soundboard` (`rust/soundboard`) — linked directly into `othello_godot`
  for the startup jingle, **on desktop only**: its rodio/cpal stack links
  `libaaudio` (Android API 26+) on Android, so the `othello_godot`
  `soundboard` dependency and its uses are
  `cfg(not(target_os = "android"))`-gated and the Android extension is
  silent (it also keeps the Android `.so` at ~6 MB instead of ~14 MB).
  The separate `soundboard_godot` GDExtension is **not** used or
  referenced by this project (see the note under "Building the Rust
  extension" below).

`OthelloGodot.gdextension` declares Windows, Linux and Android
(`android.debug/release.arm64`) debug/release libraries under
`rust/othello/target/...` — paths are `res://../../rust/...` because the
project lives in `godot/othello/` (an earlier `res://../rust/...` pointed
at the non-existent `godot/rust/...`, so Godot could not load the library
and `OthelloCore` fell back to an invisible placeholder). The Android
entries are where `cargo ndk` writes the arm64 library for the APK export
preset in `export_presets.cfg`.

### Exported variables on `OthelloCore`

`OthelloCore` is the only object created by the extension, and every
field below is an `#[export]`, so it is settable from the editor inspector
and from GDScript (`core.black_piece_texture = …`); the setters queue a
redraw so changes show immediately:

| Exported variable | Type | Default | Purpose |
|---|---|---|---|
| `black_piece_texture` | `Texture2D` (nullable) | `assets/black_piece.png` in `main.tscn`; empty for a bare node | Sprite drawn for black pieces. Empty ⇒ drawn-circle fallback using `black_piece_color`/`white_piece_color`. |
| `white_piece_texture` | `Texture2D` (nullable) | `assets/white_piece.png` in `main.tscn`; empty for a bare node | Sprite drawn for white pieces. Empty ⇒ drawn-circle fallback. |
| `piece_scale` | `f64`, range 0.1–2.0 | `0.8` | Piece size as a fraction of the cell size (sprite size, and the fallback circle's radius scale). Out-of-range/`NaN` values are clamped to `0.1..=2.0`/`0.8`. |
| `black_piece_color` | `Color` | black | Fill of the fallback circle when `black_piece_texture` is empty (its border is `white_piece_color`). |
| `white_piece_color` | `Color` | white | Fill of the fallback circle when `white_piece_texture` is empty (its border is `black_piece_color`). |
| `exit_on_game_completion` | `bool` | `false` (or the `OTHELLO_EXIT_ON_GAME_COMPLETION=true` environment variable) | Quit immediately on the first completed game (used by headless smoke tests). |

## Configurable piece sprites

The black/white sprites are ordinary Godot resources:

1. Select the `OthelloCore` root node of `main.tscn` in the editor.
2. In the inspector, set **Black Piece Texture** / **White Piece
   Texture** to any `Texture2D` (e.g. a PNG in `assets/`). The sprite is
   drawn centred in its cell, scaled to `piece_scale` × the cell size
   (the 64×64 defaults in `assets/black_piece.png` /
   `assets/white_piece.png` are copies of the generated sprites in
   `rust/othello/assets/`, regenerated there by
   `rust/othello/src/asset_gen.rs` / `cargo run --bin generate_assets`).
3. Leave a slot empty to fall back to the drawn circle, whose fill
   colours are the **Black/White Piece Color** exports.

From GDScript the same properties are plain assignments, e.g.
`$OthelloCore.black_piece_texture = load("res://assets/black_piece.png")`.

## Project layout

- `project.godot` — Godot project settings (main scene: `res://main.tscn`)
- `main.tscn` — Scene whose root is the `OthelloCore` node from the extension,
  with `black_piece_texture`/`white_piece_texture` pre-assigned
- `assets/black_piece.png` / `assets/white_piece.png` — default piece sprites
  (copies of the generated sprites in `rust/othello/assets/`)
- `OthelloGodot.gdextension` — Registers the `othello_godot` extension;
  points at the built library under `rust/othello/target/...`

## Building the Rust extension (required first!)

The `OthelloCore` node only exists once the GDExtension library has been
compiled. If the library is missing, Godot replaces the node with an invisible
placeholder, so **nothing is drawn and there is no interaction** — that is the
symptom of an unbuilt extension, not a broken scene.

From the repository root:

```bash
# Builds both the game and the Godot extension library
# (rust/othello/target/debug/libothello_godot.so on Linux,
#  othello_godot.dll on Windows)
cargo build --manifest-path rust/othello/Cargo.toml
```

For a release build use `--release` instead; the `.gdextension` file already
lists the matching debug/release paths for Windows and Linux.

> Note: `OthelloCore` plays its sounds through the `soundboard` crate linked
> directly into the extension, so the separate `soundboard_godot` GDExtension
> is **not** needed (and intentionally not referenced) by this project.

## Running the game

1. Build the extension (above).
2. Open the `godot_othello` folder as a project in Godot 4.x (Project
   Manager → Import), or run it from the command line:

   ```bash
   # Linux (adjust the binary path for your install)
   /path/to/Godot_v4.x-stable_linux.x86_64 --path godot_othello
   ```

   ```powershell
   # Windows
   & "C:\Godot_v4.7.2-stable_win64\Godot_v4.7.2-stable_win64.exe" --path godot_othello
   ```

3. Press **Play** (F5) in the editor, or just launch as above.

The project must be **imported** once (opening it in the editor does this
automatically) so Godot registers the extension from `.godot/`; running a
fresh, never-imported copy headlessly will again show the placeholder node.

## How to play

- **Start menu:** press `1` to toggle Black between Human/AI, `2` to toggle
  White, then `Enter` to start.
- **During the game:** click a highlighted cell to place a piece. Press `R`
  for a random move, `Space` to reset the board, or `Esc`/`Q` to return to
  the menu.
- **Game over:** press `R` to restart with the same settings, or `M` to
  return to the menu.

An opening melody plays on startup/reset through the linked `soundboard`
crate (desktop only; silent on Android — see above).

## Android APK

`export_presets.cfg` holds the Android preset (`com.example.godotothello`
→ `build/Othello.apk`, arm64-v8a only, no network permission — the game
is local-only). The APK is built by the `build-apks` matrix job in
`workflows/opencode-implement.yml` (copy that file to
`.github/workflows/` to activate it): host extension build → Xvfb import
→ `cargo ndk -t arm64-v8a build -p othello_godot` from `rust/othello/`
(its workspace root, where cargo-ndk writes
`target/aarch64-linux-android/debug/libothello_godot.so`, the path
`OthelloGodot.gdextension` declares) → Godot `--export-debug`. To build
it by hand, follow the same steps from the repository root with a Godot
4.8 editor + Android export templates installed, then
`godot --export-debug Android build/Othello.apk` from this directory.
Bump `version/code` in `export_presets.cfg` before shipping an update to
an installed APK (Android refuses same/lower version codes).
