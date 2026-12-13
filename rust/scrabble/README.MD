# Scrabble

A playable two-player Scrabble game — the classic 15x15 word game —
built as a small Rust workspace. The rules state lives in a
display-independent core crate (`scrabble_core`); the ggez app
(`scrabble_app`) only renders that state and translates
clicks/keys into core API calls. This mirrors the layout used by
`rust/checkers` and `rust/mancala` (`core` + `app`).

## Layout

```
rust/scrabble/
├── Cargo.toml          workspace (core + app)
├── core/               scrabble_core — pure game logic, no dependencies
│   ├── src/game.rs       ScrabbleGame, Play, blank tiles, validation/scoring, exchanges, passes, endgame, undo
│   ├── src/board.rs      premium squares, 100-tile distribution, letter values, seeded RNG
│   ├── src/dictionary.rs built-in lexicon over words.txt (see "Word list" below)
│   ├── src/words.txt     embedded word list
│   ├── src/ai.rs         best_play — greedy highest-scoring-play AI
│   └── tests/game_tests.rs  integration tests over hand-built positions
└── app/                scrabble_app — ggez 0.10 front-end (binary: scrabble)
    ├── src/main.rs       input state machine (menu/playing/summary), tentative-tile placement, AI turns
    ├── src/layout.rs     board/rack geometry and hit testing
    ├── src/render.rs     premium board, tiles, racks, menu and summary screens
    └── src/sound.rs      synthesized step/capture knocks (as in checkers)
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/scrabble/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/scrabble/Cargo.toml -p scrabble_app
cargo test --manifest-path rust/scrabble/Cargo.toml -p scrabble_core
```

No assets are required: the board is drawn with ggez meshes and
the built-in font, and sounds are synthesized in memory.

A screenshot can be regenerated (headless needs Xvfb/ALSA null
device, as for the other ggez games) with
`GGEZ_SCREENSHOT=$PWD/rust/scrabble/screenshots/scrabble.png` —
the app then starts a game, plays an AI opening move, renders one
off-screen frame and quits; `build-scripts/capture-ggez-screenshots.sh`
includes Scrabble in the full run.

## How to play

| Action | Input |
|--------|-------|
| Start the game | `Enter` (in the menu) |
| Toggle Player 1 Human/AI | `1` (in the menu) |
| Toggle Player 2 Human/AI | `2` (in the menu) |
| Place a tile | Click a rack tile, then click board cells in word order |
| Choose a blank's letter | Type a letter after placing a blank (`?`) |
| Play the word | `Enter` (score previews in the status line) |
| Remove last placed tile | `Backspace` |
| Clear all placed tiles | `C` |
| Pass | `P` |
| Exchange tiles | `X` (mark rack tiles by clicking, `X` again to exchange; needs ≥7 tiles in the bag) |
| New game (same settings) | `Space`, or `R` on the summary screen |
| Undo last turn | `U` |
| Back to menu | `Esc` / `M` on the summary screen |
| Quit | `Esc` / `Q` in the menu |

Rules implemented in the core: standard 100-tile distribution and
letter values; premium squares (double/triple letter and word,
centre star double word) applying only to newly placed tiles;
cross-word validation; the first play must cover the centre;
later plays must touch the existing words; 50-point bingo for
using all seven rack tiles; exchanges (only with at least 7 tiles
left in the bag, as in official play) and passes count as
scoreless turns; the game ends when a player goes out with the bag
empty (their opponent's remaining rack value transfers to them) or
after six consecutive scoreless turns (each player subtracts their
own rack value).

## Word list

`core/src/words.txt` is derived from the "google-10000-english"
list of the 10,000 most common English words
(<https://github.com/first20hours/google-10000-english>, itself
derived from Peter Norvig's compilation of the Google Trillion
Word Corpus): upper-cased, restricted to alphabetic words of
length 2–15 (plus A and I), de-duplicated and sorted.

This is a casual-game lexicon of common words, **not** an official
tournament lexicon (NASPA Word List / Collins Scrabble Words):
some words it contains are not tournament-legal and many obscure
tournament words are absent. To use a different lexicon, replace
`words.txt` with any sorted one-word-per-line uppercase list.

## Core API sketch

```rust
use scrabble_core::{Play, ScrabbleGame, best_play};

let mut game = ScrabbleGame::new_with_seed(2026);
let play = Play::horizontal(7, 7, "HELLO");
let score = game.score_play(&play)?;   // preview without changing state
game.play(&play)?;                     // apply the turn
game.pass_turn()?;
game.exchange(&['Q'])?;

if let Some((ai_play, _)) = best_play(&game, game.current_player) {
    game.play(&ai_play)?;
}
let won = game.winner();               // Some(0) / Some(1) / None
```

In a `Play` word, upper-case letters consume matching rack tiles,
lower-case letters consume blanks (standing for that letter,
scoring 0), and letters on already-occupied cells must match the
board. Illegal plays fail with a `MoveError` and leave the game
untouched; every successful turn snapshots the state, so `undo()`
restores it exactly.

## AI

`scrabble_core::best_play` is a one-ply greedy player: it tries
every lexicon word in every placement the rack can supply and
takes the highest immediate score (including bingos). It does not
plan exchanges or opponent replies, so it is easy to beat — and
handy for watching a game play itself or for demos/screenshots.
