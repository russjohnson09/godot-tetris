# godot_othello

A Godot 4 project that runs a fully playable game of Othello (Reversi)
implemented entirely in Rust. The game logic lives in the shared
`othello_game` crate (`rust/othello`) and is exposed to Godot through the
`othello_godot` GDExtension (`rust/othello/othello_godot`), which provides a
single custom node, `OthelloCore` (a `Node2D`). That node draws the board,
handles keyboard/mouse input, runs the AI, and plays sounds — the Godot
project itself contains no game code.

## Project layout

- `project.godot` — Godot project settings (main scene: `res://main.tscn`)
- `main.tscn` — Scene whose root is the `OthelloCore` node from the extension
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
crate.
