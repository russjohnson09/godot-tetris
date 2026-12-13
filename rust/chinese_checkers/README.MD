# Chinese Checkers

A playable Chinese checkers game on the classic 121-hole star
board — built as a small Rust workspace. The rules state lives in
a display-independent core crate (`chinese_checkers_core`); the
ggez app (`chinese_checkers_app`) only renders that state and
translates clicks/keys into core API calls. This mirrors the
layout used by `rust/checkers`, `rust/mancala`, `rust/chess` and
`rust/scrabble` (`core` + `app`).

## Layout

```
rust/chinese_checkers/
├── Cargo.toml          workspace (core + app)
├── core/               chinese_checkers_core — pure game logic, no dependencies
│   ├── src/board.rs      Cube coordinates, the 121-hole star predicate, six 10-hole corners, lattice distance
│   ├── src/game.rs       ChineseCheckersGame: steps, chain jumps, 2/3/4/6-player setups, win/repetition, undo
│   ├── src/ai.rs         best_turn — greedy progress-to-target AI
│   └── tests/game_tests.rs  13 integration tests over hand-built positions
└── app/                chinese_checkers_app — ggez 0.10 front-end (binary: chinese_checkers)
    ├── src/main.rs       menu (player count, per-player Human/AI), click-to-step/jump input, paced AI turns
    ├── src/layout.rs     cube-to-screen mapping and nearest-hole hit testing
    ├── src/sound.rs      synthesized step/capture knocks (as in checkers)
    └── src/render.rs     star board with neighbour lines, home/target tints, piece colours, menu and summary
```

Board geometry uses cube coordinates `(x, y, z)` with
`x + y + z == 0`. A hole is valid when all three coordinates are
`<= 4` or all are `>= -4` (the union of the star's two big
triangles) — 121 holes. Each of the six points is the set of holes
with one coordinate `>= 5` or `< = -5` in absolute value (10 holes).

## Rules implemented

- 2, 3, 4 or 6 players (`corners_for_count`), each starting with
  10 pieces in a home point; player 0 starts at the bottom point.
  Three-player games use every other point; four-player games use
  two opposite pairs.
- A piece **steps** to an adjacent empty hole, or **jumps** over
  an adjacent piece (either colour) into the empty hole directly
  beyond it. Jumps may chain within one turn and may change
  direction, but a piece may not be jumped over twice in one turn
  and may not revisit a hole it occupied this turn. A chain may be
  stopped after any jump.
- No captures: jumped-over pieces stay put.
- A player **wins** by occupying all 10 holes of the point
  opposite their home point. Threefold repetition of a
  completed-turn position is declared a draw (the core's stated
  termination house rule; official play is usually by agreement).
- Passing is allowed only when the side to move has no legal
  step at all (completely hemmed in).

Background: <https://en.wikipedia.org/wiki/Chinese_checkers>

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/chinese_checkers/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/chinese_checkers/Cargo.toml -p chinese_checkers_app
cargo test --manifest-path rust/chinese_checkers/Cargo.toml -p chinese_checkers_core
```

No assets or fonts are required: the star is drawn with ggez
meshes and the built-in font, and sounds are synthesized in
memory. A screenshot can be regenerated with
`GGEZ_SCREENSHOT=$PWD/rust/chinese_checkers/screenshots/chinese_checkers.png`
(the app plays an AI turn for each of the first two players
first); `build-scripts/capture-ggez-screenshots.sh` includes
Chinese Checkers in the full run.

## How to play

| Action | Input |
|--------|-------|
| Change player count (2/3/4/6) | `C` (in the menu) |
| Toggle a player Human/AI | `1`–`6` (in the menu, per player) |
| Start the game | `Enter` (in the menu) |
| Move a piece | Click one of your pieces, then a highlighted hole (dot = step, gold ring = jump) |
| Continue/stop a jump chain | Click another jump landing to continue; click the jumping piece itself, or press `Enter`, to stop |
| New game (same settings) | `Space`, or `R` on the summary screen |
| Undo last step | `U` |
| Back to menu | `Esc` / `Q`, or `M` on the summary screen |
| Quit | `Esc` / `Q` in the menu |

Each player has a colour (player 1 red at the bottom, player 2
blue at the top, and so on around the star). Home points are
tinted stronger than target points in the owner's colour; the
status line counts pieces still at home and pieces seated in
each player's target point (`P1: x/10`). AI turns are played one
hop at a time (0.4 s per hop) so jump chains are easy to follow.

## Core API sketch

```rust
use chinese_checkers_core::{ChineseCheckersGame, Cube, Turn, best_turn};

let mut game = ChineseCheckersGame::new();            // 2 players, bottom vs top
// Or: ChineseCheckersGame::new_with_player_count(4)

game.make_step(Cube::new(4, 4, -8), Cube::new(3, 4, -7))?;  // one step
let outcome = game.make_step(/* ... */)?;                  // a jump
if outcome.can_jump_again {
    game.end_turn()?;   // or jump again with the same piece
}

let turns = game.legal_turns();          // complete turns (incl. chain prefixes)
game.make_turn(&turns[0])?;              // play a whole turn atomically
if let Some(turn) = best_turn(&game, game.current_player) {
    game.make_turn(&turn)?;              // AI turn
}
let won = game.winner();                 // Some(player) when a point is filled
```

Illegal steps (wrong player, moving another piece mid-chain,
jumping an empty hole, landing on an occupied or revisited hole,
jumping the same piece twice in a turn) fail with a `MoveError`
and leave the game untouched.

## AI

`chinese_checkers_core::best_turn` evaluates every complete legal
turn on a clone of the game and keeps the best-scoring result for
the mover: pieces seated in the target point dominate, then
proximity to the target point (minimum lattice distance), with a
small bonus for having left home at all; opponents' progress is
subtracted. It takes the winning move whenever one exists, but it
does not plan defences or blocks — the same deliberately simple
spirit as the AI in `rust/checkers`, `rust/chess` and
`rust/scrabble`.
