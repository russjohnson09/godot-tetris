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