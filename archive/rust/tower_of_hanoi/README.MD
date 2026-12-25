# Tower of Hanoi

A playable Tower of Hanoi puzzle game in Rust. The rules state lives in a
display-independent core crate (`tower_of_hanoi_core`); the ggez app
(`tower_of_hanoi_app`) only renders that state and translates clicks/keys
into core API calls. This mirrors the layout used by `rust/mancala`
(`core` + `app`).

## How to play

The Tower of Hanoi is a classic puzzle dating from 1883. You have three
pegs and a stack of disks of different sizes on the leftmost peg. The
goal is to move the entire stack to the rightmost peg following these
rules:

- Only one disk can be moved at a time.
- Each move consists of taking the upper disk from one of the stacks
  and placing it on top of another stack.
- No larger disk may be placed on top of a smaller disk.

The minimum number of moves required is 2^n - 1 for n disks (e.g., 3
disks = 7 moves, 4 disks = 15 moves, 5 disks = 31 moves).

| Action | Input |
|--------|-------|
| Select a peg / move disk | Click a peg, then click destination peg |
| Use keyboard | `1`, `2`, `3` to select pegs |
| Undo last move | `U` |
| New game | `N` |
| Increase disks | `+` or `=` |
| Decrease disks | `-` |
| Quit | `Esc` / `Q` |

Click a peg to pick up its top disk (the peg highlights). Click a
destination peg to place the disk there. Click the same peg again to
cancel the selection.

## Layout

```
rust/tower_of_hanoi/
├── core/                     tower_of_hanoi_core — pure game logic, no dependencies
│   ├── src/game.rs           HanoiGame, GameState, MoveError, move/undo/selection logic
│   └── tests/game_tests.rs   19 integration tests over hand-built positions
└── app/                      tower_of_hanoi_app — ggez 0.10 front-end (binary: tower_of_hanoi)
    ├── src/main.rs           app state, input handling, screenshot capture
    ├── src/layout.rs         board geometry and hit testing
    └── src/render.rs         pegs, disks, title/status/help text
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml -p tower_of_hanoi_app
cargo run --manifest-path rust/Cargo.toml -p tower_of_hanoi_app
cargo test --manifest-path rust/Cargo.toml -p tower_of_hanoi_core
```

## Core API sketch

```rust
use tower_of_hanoi_core::{HanoiGame, GameState};

let mut game = HanoiGame::new(4);          // 4-disk puzzle
assert_eq!(game.optimal_moves(), 15);      // 2^4 - 1

game.make_move(0, 2)?;                     // smallest disk to peg 3
game.make_move(0, 1)?;                     // next disk to peg 2
game.undo();                               // take it back

let solved = game.is_solved();             // false
let moves = game.moves_made;               // 1
```

Illegal moves (placing larger on smaller, moving from empty peg,
same-peg moves) return a `MoveError` and leave the game untouched.

## Background

<https://en.wikipedia.org/wiki/Tower_of_Hanoi>
