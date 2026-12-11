# Mancala (Kalah)

A playable Mancala game — the standard Western **Kalah(6,4)** variant —
built as a small Rust workspace. The rules state lives in a
display-independent core crate (`mancala_core`); the ggez app
(`mancala_app`) only renders that state and translates clicks/keys into
core API calls. This mirrors the layout used by `rust/klondike`
(`core` + `app`) and `rust/openrouter_chat`.

## Screenshot

![Mancala opening position](screenshots/mancala.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

Rules follow the Kalah description at
<https://en.wikipedia.org/wiki/Mancala> (Kalah is the North American
variant of the mancala family):

- Six pits and one store per player; four seeds per pit at the start
  (48 seeds total). South (bottom) moves first.
- A move picks up every seed from one of your own non-empty pits and
  sows them one per pit **counterclockwise**, skipping the opponent's
  store (your own store counts as a normal pit while sowing).
- If the last seed lands in your own store, you move again (**free
  turn**).
- If the last seed lands in an **empty pit on your own side**, you
  capture that seed plus every seed in the opposite pit into your
  store. This fires even when the opposite pit is empty, banking just
  the last seed.
- When either side's six pits are all empty the game ends at once: the
  other player sweeps every remaining seed on their side into their
  store. Most seeds in the store wins; equal stores is a draw.

## Layout

```
rust/mancala/
├── Cargo.toml          workspace (core + app)
├── core/               mancala_core — pure game logic, no dependencies
│   ├── src/game.rs       MancalaGame, Player, GameState, MoveError/Outcome, stepwise sowing (incl. next_sowing_pit, the hand's next target), capture/endgame rules, undo
│   ├── src/ai.rs         best_move — greedy one-ply AI (see below)
│   └── tests/game_tests.rs   26 integration tests over hand-built positions
└── app/                mancala_app — ggez 0.10 front-end (binary: mancala)
    ├── src/main.rs       app state machine (menu/playing/summary), input, AI pacing, hand-driven sowing
    ├── src/layout.rs     board geometry and hit testing (incl. index_center for pits and stores)
    ├── src/hand.rs       moving-hand glide between pits/stores (smoothstep easing, unit-tested)
    ├── src/sound.rs      synthesized seed-drop clack (in-memory WAV via ggez audio)
    └── src/render.rs     board/pits/stores/seeds, the sowing hand, menu and summary screens
```

Pit indexing: South owns pits `0..6` with store `6`; North owns pits
`7..13` with store `13`; the pit opposite pit `i` is `12 - i`. Sowing
increases the index (counterclockwise), wrapping from `13` back to `0`
and skipping the opponent's store.

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/mancala/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/mancala/Cargo.toml -p mancala_app
cargo test --manifest-path rust/mancala/Cargo.toml -p mancala_core
```

No assets or fonts are required: the board is drawn with ggez meshes
and the built-in font — pits show their seeds as cream dots with the
exact count on top. Sound needs no audio files either: each seed drop
plays a short synthesized clack (decaying resonant partials plus a
noise click, generated in memory as WAV bytes in `src/sound.rs` and
played through ggez's built-in audio), slightly pitch-shifted per
drop so a long sow does not sound mechanical.

Headless smoke test on a machine without a display/audio device
(software Vulkan + dummy ALSA + virtual framebuffer):

```bash
ALSA_CONFIG_PATH=<asoundrc-with-null-pcm> \
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
xvfb-run -a cargo run --manifest-path rust/mancala/Cargo.toml -p mancala_app
```

## How to play

| Action | Input |
|--------|-------|
| Start the game | `Enter` (in the menu) |
| Toggle South Human/AI | `1` (in the menu) |
| Toggle North Human/AI | `2` (in the menu) |
| Sow a pit | Click one of your glowing pits |
| New game (same settings) | `Space`, or `R` on the summary screen |
| Undo last move | `U` |
| Back to menu | `Esc` / `Q`, or `M` on the summary screen |
| Quit | `Esc` / `Q` in the menu |

The current player's playable pits glow gold; hovering one adds a white
ring. A pale blue ring marks where the last sown seed landed, and a
message line reports captures ("South captured 6 seeds!") and free
turns. While a move is being sowed, the mover's hand — sleeved in the
player's colour on their own side, fingers pointing away from them
across the board, cupping the seeds still held — glides from the
source pit to each following pit/store (see `src/hand.rs` and
`layout::index_center`). A seed drops, with its clack, only when the
hand arrives over that pit: one drop per 1/2 second (see
`SOW_INTERVAL` in `src/main.rs`, which is also the hand's glide time
per leg). After the last seed, the hand rests over the final pit for
one more interval while the capture/turn resolves, then disappears.
The AI moves after a short pause so AI-vs-AI games are easy to
follow.

## Core API sketch

```rust
use mancala_core::{MancalaGame, Player, best_move};

let mut game = MancalaGame::new();          // standard Kalah(6,4) deal
let outcome = game.make_move(2)?;           // sow South pit 2 …
                                            // … lands in the store: free turn
assert!(outcome.extra_turn);
game.make_move(5)?;                         // spend the free turn
let (south_store, north_store) = game.scores();
let won = game.winner();                    // Some(player) / None (draw or playing)
game.undo();                                // exact prior position restored

// Replay a custom position (tests, puzzles, front-ends):
let game = MancalaGame::from_pits(pits, Player::South);

// Let the greedy AI choose a move:
let pit = best_move(&game, game.current_player);
```

Illegal moves (`make_move` on a store, an opponent pit, an empty pit,
or after the game has ended) fail with a [`MoveError`] and leave the
game untouched; every successful move snapshots the state first, so
`undo()` restores the exact prior position.

## AI

`mancala_core::best_move` is a deliberately simple one-ply greedy
player — a baseline for watching a game play itself and for tests, not
a solver (the same spirit as the AI in `rust/othello`). It clones the
game for every legal move, applies it, and scores the result from the
mover's point of view: store difference dominates, with small bonuses
for keeping the turn and for capturing. Returns `None` when the player
has no legal move.
