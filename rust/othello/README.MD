# Rust Othello Game

An Othello (Reversi) implementation in Rust using the `ggez` game engine and `rodio` for sound effects.

## Prerequisites

- [Rust](https://www.rust-lang.org/) (edition 2021 or later)
- Cargo package manager

## Building and Startup

To build and run the game, execute:

```bash
cargo run --bin generate_assets
cargo run --bin generate_sounds
cargo run --bin othello_game
```

## Create demo
```
cargo run --bin generate_video
```

## Controls

- **Left Mouse Click**: Place a piece on a valid board cell.
- **`R` key**: Play a random valid move for the current player.
- **`Esc` or `Space` key**: Reset the game.
