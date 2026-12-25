# Golf Solitaire (core + GUI)

A display-independent core implementing **Golf** solitaire, mirroring
`rust/klondike`'s `core` + front-end layout. The rules state lives in
`golf_core` (`rust/golf/core/`) and is driven by the ggez GUI in
`golf_app` (`rust/golf/app/`); either can be used independently.

## Screenshot

![Golf Solitaire fresh deal](screenshots/golf.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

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
├── Cargo.toml          workspace (core, app)
├── core/               golf_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit (incl. shared Klondike SVG file names)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       GolfGame, GolfConfig, one-rank/wrap moves, score, undo
│   └── tests/
│       └── game_tests.rs integration tests over hand-built positions
├── app/                golf_app — ggez GUI (bin `golf`)
│   └── src/
│       ├── main.rs       click/key handling, screenshot capture
│       ├── layout.rs     card geometry, hit tests (unit-tested)
│       └── render.rs     drawing: tableau stacks, stock/waste, status, win/loss panel
└── golf_godot/         golf_godot — Godot 4 GDExtension (`GolfCore` node,
                        excluded from this workspace; its own workspace root)
                        driving golf_core for godot/board_games/golf/
```

Card faces use the same SVG art as Klondike and Pyramid
(`rust/klondike/assets/cards/`), with a drawn text face as fallback
when an SVG cannot be loaded.

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/Cargo.toml -p golf_core
cargo test --manifest-path rust/Cargo.toml -p golf_app
```

## Run the GUI

```bash
cargo run --manifest-path rust/Cargo.toml -p golf_app
```

Click a tableau pile whose top card is one rank from the waste top
(playable pile tops are outlined in gold) to move it onto the waste.
Click the stock to turn a card to the waste (or to redeal the waste
when the stock is empty and redeals remain). Keys: `Space`/`D` draw,
`U` undo, `N` new game, `Esc`/`Q` quit. Setting
`GGEZ_SCREENSHOT=/path/to/out.png` renders one frame off-screen, saves
it as a PNG, and quits, like the other ggez games in this repo.

## Kid-friendly variant

`GolfConfig::kid_friendly()` deals a 40-card deck with no face cards
(Ace–Ten; `max_rank: 10`), wraps Ace↔Ten, and allows one waste
redeal. Its terminal front-end with instructions spoken through the
`tts_wrapper` library lives in
[`rust/golf_kids/`](../golf_kids/README.MD).

## Core API sketch

```rust
let mut game = GolfGame::new_game(GolfConfig::default(), seed);
game.can_move_to_waste(0);
game.move_to_waste(0);
game.draw_from_stock();
game.score(); game.is_won(); game.is_lost(); game.undo();
```
