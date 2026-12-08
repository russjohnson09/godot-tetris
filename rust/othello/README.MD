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

## Controls

- **Left Mouse Click:** Place a piece on any valid grid cell.
- **`R` key:** Play a valid random move.
- **`Esc` or `Space` key:** Reset the game.
