# Othello (Reversi) in Rust

A graphical Othello game implemented in Rust using the `ggez` game engine, featuring custom piece/board sprites, animated sequential piece flipping, sound effects, and helper controls.

## Prerequisites

- [Rust](https://www.rust-lang.org/) (edition 2024 / stable toolchain)

## Building & Startup

1. **Clone or navigate to the project directory:**
   ```sh
   cd rust/othello
   ```

2. **Generate Assets (Sprites & Sounds):**
   If assets are not already present in `./assets/`, generate them via:
   ```sh
   cargo run --bin generate_assets
   cargo run --bin generate_sounds
   ```

3. **Run Tests:**
   ```sh
   cargo test
   ```

4. **Start the Game:**
   ```sh
   cargo run
   ```

## Godot Extension (`othello_godot`)

The `othello_godot/` member is a `cdylib` GDExtension used by the
`godot_othello` Godot project (`godot_othello/OthelloGodot.gdextension`).

From this directory (`rust/othello`), a plain build produces both the game
and the extension — the workspace root lists both packages in
`default-members` (see `Cargo.toml`), so no extra flags are needed:

```sh
cargo build            # debug extension
cargo build --release  # release extension
```

Artifacts land in the workspace `target/` directory at the paths the
`.gdextension` file references:

| Platform | Debug | Release |
|---|---|---|
| Windows | `target/debug/othello_godot.dll` | `target/release/othello_godot.dll` |
| Linux | `target/debug/libothello_godot.so` | `target/release/libothello_godot.so` |

To build only the extension, use `cargo build -p othello_godot`
(equivalently `cargo build --manifest-path othello_godot/Cargo.toml`).

> Note: without `default-members`, Cargo treats a root-package workspace as
> defaulting to the root package (`othello_game`) only, so plain
> `cargo build` silently skipped `othello_godot` and never produced the
> `.dll`/`.so` — see
> https://doc.rust-lang.org/cargo/reference/workspaces.html

## Controls

- **Left Mouse Click:** Place a piece on any valid grid cell.
- **`R` key:** Play a valid random move.
- **`Esc` or `Space` key:** Reset the game.
