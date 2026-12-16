# The Wine Glasses

A small logic puzzle in Rust. Four wine glasses start upside down on
the table. Each turn you select exactly **three** glasses, which flip
over (right-side up becomes upside down and vice versa). The goal is to
get all four glasses right-side up.

## How to play

| Action | Input |
|--------|-------|
| Select/deselect a glass | Click it, or press `1`–`4` |
| Flip | Automatic when the third glass is selected |
| Undo last flip | `U` |
| Show/hide hint | `H` |
| New game | `N` |
| Quit | `Esc` / `Q` |

Clicking a selected glass again deselects it (before the third pick
lands). Gold outlines mark your current picks.

## The trick

Flipping three glasses out of four is the same as *leaving one glass
untouched*. Every glass must be flipped an odd number of times to end
right-side up, which turns out to require an **even** number of turns —
and never fewer than four. The optimal solution leaves a different
glass untouched on each of four consecutive turns (press `H` in-game
for this hint). Trying the same triple twice just undoes itself!

## Layout

```
rust/wine_glasses/
├── core/                     wine_glasses_core — pure game logic, no dependencies
│   ├── src/game.rs           WineGlassGame, GameState, FlippedEvent, toggle/undo logic
│   └── tests/game_tests.rs   15 integration tests (incl. exhaustive 2-move impossibility)
└── app/                      wine_glasses_app — ggez 0.10 front-end (binary: wine_glasses)
    ├── src/main.rs           app state, input handling, screenshot capture
    ├── src/layout.rs         table/glass geometry and hit testing
    └── src/render.rs         glasses (foot/stem/bowl polygons), table, text
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml -p wine_glasses_app
cargo run --manifest-path rust/Cargo.toml -p wine_glasses_app
cargo test --manifest-path rust/Cargo.toml -p wine_glasses_core
```

## Core API sketch

```rust
use wine_glasses_core::{FlippedEvent, WineGlassGame};

let mut game = WineGlassGame::new();       // all four glasses down
game.toggle(0);                            // select glass 1
game.toggle(1);                            // select glass 2
match game.toggle(2) {                     // third pick flips all three
    FlippedEvent::Flipped([0, 1, 2]) => { /* glasses 1-3 are now up */ }
    _ => unreachable!(),
}
assert_eq!(game.upright_count(), 3);
game.undo();                               // back to all down
```
