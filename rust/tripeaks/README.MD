# TriPeaks Solitaire (core + GUI)

A display-independent core implementing **TriPeaks** solitaire,
mirroring `rust/klondike`'s `core` + front-end layout. The rules
state lives in `tripeaks_core` (`rust/tripeaks/core/`) and is driven
by the ggez GUI in `tripeaks_app` (`rust/tripeaks/app/`) or the
macroquad GUI in `tripeaks_macroquad`
(`rust/tripeaks/macroquad_app/`); each can be used independently.

## Screenshot

![TriPeaks Solitaire fresh deal](screenshots/tripeaks.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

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
├── Cargo.toml          workspace (core, app, macroquad_app)
├── core/               tripeaks_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit (incl. shared Klondike SVG file names)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   └── src/game.rs       TriPeaksGame, TriPeaksConfig, Location, exposure rules, undo
│   └── tests/
│       └── game_tests.rs integration tests over hand-built positions
├── app/                tripeaks_app — ggez GUI (bin `tripeaks`)
│   └── src/
│       ├── main.rs       click/key handling, screenshot capture
│       ├── layout.rs     card geometry, hit tests (unit-tested)
│       └── render.rs     drawing: peaks, base row, stock/waste, status, win/loss panel
└── macroquad_app/      tripeaks_macroquad — macroquad GUI (bin `tripeaks-macroquad`)
    └── src/
        ├── main.rs       event loop, camera fit, mouse/touch/keys, screenshot capture
        ├── layout.rs     card geometry, hit tests (same as the ggez app)
        └── render.rs     macroquad drawing, SVG card textures + drawn fallback
```

Card faces use the same SVG art as Klondike, Pyramid, and Golf
(`rust/klondike/assets/cards/`), with a drawn text face as fallback
when an SVG cannot be loaded. Still-covered peak cards are drawn
face-down.

## Build and test

Execute cargo commands from the repository root:

```bash
cargo test --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_core
cargo test --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_app
cargo test --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_macroquad
```

## Run the GUI

```bash
cargo run --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_app
```

Click an available tableau card whose rank is one higher or lower
than the waste top (playable cards are outlined in gold; covered
peak cards stay face-down) to move it onto the waste. Click the
stock to turn a card to the waste (or to redeal the waste when the
stock is empty and redeals remain). Keys: `Space`/`D` draw, `U`
undo, `N` new game, `Esc`/`Q` quit. Setting
`GGEZ_SCREENSHOT=/path/to/out.png` renders one frame off-screen, saves
it as a PNG, and quits, like the other ggez games in this repo.

## Run the macroquad GUI (Raspberry Pi 3B)

`tripeaks-macroquad` targets the Raspberry Pi 3B: macroquad's
miniquad backend speaks OpenGL ES 2.0, which the Pi 3's VideoCore IV
GPU supports (Godot 4's GLES3 requirement rules it out — see
`docs/technical/deploy_targets/raspberry_pi/RASPBERRY_PI_3.MD`).

```bash
cargo run --manifest-path rust/tripeaks/Cargo.toml -p tripeaks_macroquad
```

The virtual 900×660 layout is letterboxed to any framebuffer, so it
fits small Pi panels and resizable desktop windows alike. Mouse,
touch, and the same key bindings as the ggez app are supported.
Environment knobs: `TRIPEAKS_SEED=<u64>` for a deterministic deal,
`TRIPEAKS_WINDOW_SIZE=WxH` (e.g. `480x320`), `TRIPEAKS_FULLSCREEN=1`,
and `MACROQUAD_SCREENSHOT=/path/to/out.png` to capture the
framebuffer and quit — the analogue of `GGEZ_SCREENSHOT`.

## Core API sketch

```rust
let mut game = TriPeaksGame::new_game(TriPeaksConfig::default(), seed);
game.is_available(Location::Base(0));
game.can_move_to_waste(Location::Base(0));
game.move_to_waste(Location::Base(0));
game.draw_from_stock();
game.is_won(); game.is_lost(); game.undo();
```
