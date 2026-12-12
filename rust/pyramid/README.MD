# Pyramid Solitaire (core + GUI)

A display-independent core implementing **Pyramid** solitaire, mirroring
`rust/klondike`'s `core` + front-end layout. The rules state lives in
`pyramid_core` and is driven by the ggez GUI in `pyramid_app`
(`rust/pyramid/app/`); either can be used independently.

## Screenshot

![Pyramid Solitaire fresh deal](screenshots/pyramid.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

Rules follow Pagat — "Pyramid" (https://www.pagat.com/solitaire/pyramid.html)
and Wikipedia — "Pyramid (solitaire)"
(https://en.wikipedia.org/wiki/Pyramid_(solitaire)):

- 28 cards form a pyramid in rows of 1–7 cards; 24 cards remain as the
  stock. Row 0 is the apex.
- A pyramid card is **available** when neither overlapping card in the
  row below is present (bottom-row cards are always available if
  present), and the waste top is available.
- Remove a **King alone** (13), or a **pair of available cards whose
  ranks sum to 13** (Ace = 1 … King = 13). A pyramid card may pair
  with the waste top or with another exposed pyramid card.
- Turn stock cards to the waste one at a time; only the waste top is
  playable.
- When the stock runs out, the waste may be turned over as a new
  stock up to `PyramidConfig.redeals_allowed` times (default `0`, the
  strict single-pass game; some versions allow one redeal).
- Win by removing every pyramid card; lose when no removal, draw, or
  redeal remains. Every action is undoable.

## Layout

```
rust/pyramid/
├── Cargo.toml          workspace (core, app)
├── core/               pyramid_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       PyramidGame, PyramidConfig, Location, PyramidMove, exposure/pair rules, undo
│   └── tests/
│       └── game_tests.rs integration tests over hand-built positions
└── app/                pyramid_app — ggez GUI (bin `pyramid`)
    └── src/
        ├── main.rs       click/key handling, selection rules, screenshot capture
        ├── layout.rs     card geometry, hit tests (unit-tested)
        └── render.rs     drawing: pyramid, stock/waste, status, win/loss panel
```

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/pyramid/Cargo.toml -p pyramid_core
cargo test --manifest-path rust/pyramid/Cargo.toml -p pyramid_app
```

## Run the GUI

```bash
cargo run --manifest-path rust/pyramid/Cargo.toml -p pyramid_app
```

Click an exposed King to remove it, or click two exposed cards whose
ranks sum to 13 to remove the pair (clicking the selected card again
cancels it). Click the stock to turn a card to the waste (or to redeal
the waste when the stock is empty and redeals remain). Keys: `Space`/`D`
draw, `U` undo, `N` new game, `Esc`/`Q` quit. Setting
`GGEZ_SCREENSHOT=/path/to/out.png` renders one frame off-screen, saves
it as a PNG, and quits, like the other ggez games in this repo.

## Core API sketch

```rust
let mut game = PyramidGame::new_game(PyramidConfig::default(), seed);
game.is_available(Location::Pyramid { row: 6, col: 0 });
game.remove_king(Location::Pyramid { row: 6, col: 3 });
game.remove_pair(a, b);
game.draw_from_stock(); // false when exhausted (and no redeal left)
game.is_won(); game.is_lost(); game.undo();
```
