# Spider Solitaire

A playable Spider Solitaire game built as a small Rust workspace.
The rules state lives in a display-independent core crate
(`spider_solitaire_core`); the ggez app (`spider_solitaire_app`)
only renders that state and translates clicks/keys into core API
calls. This mirrors the layout used by `rust/klondike` (`core` +
`app`).

Rules follow `docs/SPIRAL_SOLITAIRE_RULES.MD` in this directory:
10 tableau columns (6 cards in the first 4, 5 in the remaining 6),
face-down stock deals, movable descending runs, and automatic
removal of completed 13-card suit sequences.

## Layout

```
rust/spider_solitaire/
├── core/             spider_solitaire_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit (rank 1-13, face_up, svg_filename)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   ├── src/game.rs       SpiderGame, SpiderMove, deal/run rules, undo
│   └── src/lib.rs        public exports
├── app/               spider_solitaire_app — ggez 0.10 front-end (binary: spider_solitaire)
│   ├── src/main.rs       input handling (click-select-click, keys) + new game/undo
│   ├── src/render.rs     card/pile drawing stub
│   └── src/layout.rs     window geometry and hit testing
└── docs/              SPIRAL_SOLITAIRE_RULES.MD
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/Cargo.toml -p spider_solitaire_app
cargo test --manifest-path rust/Cargo.toml -p spider_solitaire_core
```
