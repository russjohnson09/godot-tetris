# Klondike Solitaire

A playable Klondike Solitaire game built as a small Rust workspace.
The rules state lives in a display-independent core crate
(`klondike_core`); the ggez app (`klondike_app`) only renders that
state and translates clicks/keys into core API calls. This mirrors
the layout used by `rust/openrouter_chat` (`core` + `app`).

Rules follow `docs/KLONDIKE_SOLITAIRE_RULES.MD` at the repository root:
seven tableau piles, four Ace→King foundations, stock/waste with
draw-1 or draw-3, optional pass limits, optional foundation retreat,
and win/loss detection.

## Layout

```
rust/klondike/
├── Cargo.toml        workspace (core + app)
├── core/             klondike_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit (rank 1–13, face_up flag)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   ├── src/game.rs       KlondikeGame, GameConfig, Source, move rules, undo
│   └── tests/game_tests.rs   20 integration tests over hand-built positions
└── app/              klondike_app — ggez 0.10 front-end (binary: klondike)
    ├── src/main.rs       input handling (click-select-click, double-click, keys)
    ├── src/layout.rs     board geometry and hit testing
    └── src/render.rs     card/pile/status drawing on a ggez Canvas
```

## Build and run

```bash
cargo build            # whole workspace (core + app)
cargo run -p klondike_app
cargo test -p klondike_core
```

No assets or fonts are required: cards are drawn as rounded rectangles
with text labels (e.g. `AS`, `10H`, `KD`) using ggez's built-in font.

Headless smoke test on a machine without a display/audio device
(software Vulkan + dummy ALSA + virtual framebuffer):

```bash
ALSA_CONFIG_PATH=<asoundrc-with-null-pcm> \
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
xvfb-run -a cargo run -p klondike_app
```

## How to play

| Action | Input |
|--------|-------|
| Draw from stock / redeal | Click the stock pile, or `Space` / `S` |
| Select a card or run | Click a face-up tableau card, the waste top, or (with retreat on) a foundation top |
| Move the selection | Click the destination tableau pile or foundation |
| Send to foundation/tableau | Double-click the selection |
| Auto-finish to foundations | `A` |
| Undo | `U` |
| New game (same draw count) | `R` |
| New game, draw 1 / draw 3 | `1` / `3` |
| Toggle foundation retreat | `T` |
| Clear selection | `Esc` |
| Quit | `Q` |

Clicking a tableau card selects the whole valid face-up run starting
at that card, so sequences can be moved as a unit. Clicking a second
card re-selects from there if the drop fails. The status line at the
bottom shows foundation count, stock/waste sizes, move count, draw
mode, passes used, and the retreat setting.

## Core API sketch

```rust
use klondike_core::{GameConfig, KlondikeGame, Source};

let mut game = KlondikeGame::new_game(GameConfig::default(), 42); // seeded deal
game.draw_from_stock();                                            // draw 1 / 3, or redeal
game.move_to_foundation(Source::Waste);
game.move_to_tableau(Source::Tableau { pile: 0, start: 2 }, 1);
game.auto_to_foundations();
game.undo();
let won = game.is_won();
let lost = game.is_lost();
```

`GameConfig` defaults to the modern casual standard from the rules
doc: draw 1, unlimited passes (`pass_limit: None`), no foundation
retreat. Set `draw_count: 3`, `pass_limit: Some(n)` (maximum redeals),
or `allow_foundation_retreat: true` for stricter/relaxed variants.
Deals are reproducible from a seed, and `KlondikeGame::new_from_deck`
/ `KlondikeGame::empty` allow constructing explicit positions (used
by the tests).

Pile conventions: in every pile vector the last element is the top
card; tableau face-down cards form a prefix and flip automatically
when exposed after a move. Every successful action snapshots the
state first, so `undo()` restores the exact prior position.
