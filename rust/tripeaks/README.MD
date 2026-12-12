# TriPeaks Solitaire (core)

A display-independent core implementing **TriPeaks** solitaire,
mirroring `rust/klondike`'s `core` + front-end layout. Only the core
crate is present so far (no ggez app); the rules state lives in
`tripeaks_core` and can be driven by any front-end or by tests.

Rules follow Pagat — "Tri-Peaks"
(https://www.pagat.com/solitaire/tripeaks.html) and Wikipedia —
"TriPeaks" (https://en.wikipedia.org/wiki/TriPeaks):

- Eighteen cards are dealt face-down in three overlapping peaks
  (six cards each: top, two middle, three lower), ten cards face-up
  in the base row in front of the peaks, and the remaining 24 form
  the stock. One stock card starts the waste.
- A base card is playable whenever present. A peak card becomes
  face-up and playable when every card covering it has been removed:
  a peak top is covered by its two middle cards, a middle card by
  the two lower cards it overlaps, and a lower card by the two base
  cards it overlaps (adjacent base cards also cover the seam lower
  card between neighbouring peaks).
- Move an available tableau card to the waste when its rank is
  exactly one higher or one lower than the waste top; Ace/King
  wrap-around is configurable (`TriPeaksConfig.wrap_around`,
  default enabled).
- Draw stock cards to the waste one at a time. Variants allow the
  waste to be redealt as a new stock; `redeals_allowed` defaults to
  `0` (strict single pass).
- Win by removing every tableau card; lose when no move, draw, or
  redeal remains. Every action is undoable.

## Layout

```
rust/tripeaks/
├── Cargo.toml          workspace (core)
├── core/               tripeaks_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       TriPeaksGame, TriPeaksConfig, Location, exposure rules, undo
└── core/tests/
    └── game_tests.rs     integration tests over hand-built positions
```

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_core
```

## Core API sketch

```rust
let mut game = TriPeaksGame::new_game(TriPeaksConfig::default(), seed);
game.is_available(Location::Base(0));
game.can_move_to_waste(Location::Base(0));
game.move_to_waste(Location::Base(0));
game.draw_from_stock();
game.is_won(); game.is_lost(); game.undo();
```
