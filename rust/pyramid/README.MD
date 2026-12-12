# Pyramid Solitaire (core)

A display-independent core implementing **Pyramid** solitaire, mirroring
`rust/klondike`'s `core` + front-end layout. Only the core crate is
present so far (no ggez app); the rules state lives in `pyramid_core`
and can be driven by any front-end or by tests.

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
├── Cargo.toml          workspace (core)
├── core/               pyramid_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       PyramidGame, PyramidConfig, Location, PyramidMove, exposure/pair rules, undo
└── core/tests/
    └── game_tests.rs     integration tests over hand-built positions
```

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/pyramid/Cargo.toml -p pyramid_core
```

## Core API sketch

```rust
let mut game = PyramidGame::new_game(PyramidConfig::default(), seed);
game.is_available(Location::Pyramid { row: 6, col: 0 });
game.remove_king(Location::Pyramid { row: 6, col: 3 });
game.remove_pair(a, b);
game.draw_from_stock(); // false when exhausted (and no redeal left)
game.is_won(); game.is_lost(); game.undo();
```
