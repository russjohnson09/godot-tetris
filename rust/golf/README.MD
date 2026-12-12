# Golf Solitaire (core)

A display-independent core implementing **Golf** solitaire, mirroring
`rust/klondike`'s `core` + front-end layout. Only the core crate is
present so far (no ggez app); the rules state lives in `golf_core`
and can be driven by any front-end or by tests.

Rules follow Pagat — "Golf" (https://www.pagat.com/solitaire/golf.html)
and Wikipedia — "Golf (card game)"
(https://en.wikipedia.org/wiki/Golf_(card_game)):

- Four tableau piles of seven face-up cards each (28 cards); only a
  pile's top card may be moved. The remaining 24 cards form the stock,
  and one stock card starts the waste.
- Move a tableau top to the waste when its rank is exactly one higher
  or one lower than the waste top. Ranks **wrap around**: an Ace plays
  on a King and a King on an Ace (configurable via
  `GolfConfig.wrap_around`).
- Draw stock cards to the waste one at a time (playable at any time).
  Variants allow the waste to be redealt as a new stock;
  `GolfConfig.redeals_allowed` defaults to `0` (strict single pass).
- Win ("hole out") by emptying the tableau. The score is the number
  of cards remaining in the tableau (lower is better). Lose when no
  move, draw, or redeal remains. Every action is undoable.

## Layout

```
rust/golf/
├── Cargo.toml          workspace (core)
├── core/               golf_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       GolfGame, GolfConfig, one-rank/wrap moves, score, undo
└── core/tests/
    └── game_tests.rs     integration tests over hand-built positions
```

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/golf/Cargo.toml -p golf_core
```

## Core API sketch

```rust
let mut game = GolfGame::new_game(GolfConfig::default(), seed);
game.can_move_to_waste(0);
game.move_to_waste(0);
game.draw_from_stock();
game.score(); game.is_won(); game.is_lost(); game.undo();
```
