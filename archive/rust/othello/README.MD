# Othello (Reversi) in Rust

A graphical Othello game implemented in Rust using the `ggez` game engine, featuring custom piece/board sprites, animated sequential piece flipping, sound effects, and helper controls.

## Screenshot

![Othello after a few opening moves](screenshots/othello.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

## Prerequisites

- [Rust](https://www.rust-lang.org/) (edition 2024 / stable toolchain)

## Building & Startup

Execute all cargo commands from the repository root:

1. **Generate Assets (Sprites & Sounds):**
   If assets are not already present in `rust/othello/assets/`, generate them via:
   ```sh
   cargo run --manifest-path rust/othello/Cargo.toml --bin generate_assets
   cargo run --manifest-path rust/othello/Cargo.toml --bin generate_sounds
   ```

2. **Run Tests:**
   ```sh
   cargo test --manifest-path rust/othello/Cargo.toml
   ```

3. **Start the Game:**
   ```sh
   cargo run --manifest-path rust/othello/Cargo.toml
   ```

## Godot Extension (`othello_godot`)

The `othello_godot/` member is a `cdylib` GDExtension used by the
`godot_othello` Godot project (`godot_othello/OthelloGodot.gdextension`).

From the repository root, building the workspace produces both the game
and the extension — the workspace root lists both packages in
`default-members` (see `rust/othello/Cargo.toml`), so no extra flags are needed:

```sh
cargo build --manifest-path rust/othello/Cargo.toml            # debug extension
cargo build --manifest-path rust/othello/Cargo.toml --release  # release extension
```

Artifacts land in the workspace `target/` directory at the paths the
`.gdextension` file references:

| Platform | Debug | Release |
|---|---|---|
| Windows | `rust/othello/target/debug/othello_godot.dll` | `rust/othello/target/release/othello_godot.dll` |
| Linux | `rust/othello/target/debug/libothello_godot.so` | `rust/othello/target/release/libothello_godot.so` |

To build only the extension, use:
```sh
cargo build --manifest-path rust/othello/Cargo.toml -p othello_godot
```

> Note: without `default-members`, Cargo treats a root-package workspace as
> defaulting to the root package (`othello_game`) only, so plain
> `cargo build` silently skipped `othello_godot` and never produced the
> `.dll`/`.so` — see
> https://doc.rust-lang.org/cargo/reference/workspaces.html

## Controls

- **Left Mouse Click:** Place a piece on any valid grid cell.
- **`R` key:** Play a valid random move.
- **`Esc` or `Space` key:** Reset the game.
