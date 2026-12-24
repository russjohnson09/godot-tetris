# game_docs

Paired documentation for each Godot game in this repo. Every game gets
two documents:

- **`gdd/<GAME>.MD`** — the game design document. Describes what the
  game is and who it's for: pitch, vision, audience, design pillars,
  gameplay loop, controls, features, art direction, success criteria,
  and what's out of scope. It is deliberately free of implementation
  detail — no engine, language, or backend mentions — so it can be read
  by designers, stakeholders, or anyone evaluating the game.

- **`tech/<GAME>.MD`** — the technical notes. Explains how the game is
  implemented at a high level: engine, project layout, the Rust
  crates/GDExtension nodes that own rules and presentation, testing,
  and how to run it. Roughly one page; links up to the matching GDD.

Each pair is named after the project directory under `godot/`
(`godot/platformer` → `PLATFORMER.MD`, `godot/board_games` →
`BOARD_GAMES.MD`). When a new game is added, add a matching pair.

Keep both documents current when game behavior or architecture changes
— stale docs are worse than none.

## Visual mockups (drawio)

Early design mockups — board layouts, screen flows, UI sketches — are
drawn in **drawio** (`.drawio` files) rather than described in prose or
generated as images. Mockups are vector and self-contained, so they
stay editable and need no render pipeline.

### Using drawio here

- **Editing**: open `.drawio` files in VS Code with the *Draw.io
  Integration* extension, in the drawio desktop app
  (<https://github.com/jgraph/drawio-desktop/releases>), or by dragging
  the file onto <https://app.diagrams.net>. All three read the same
  plain-XML format.
- **Keep files lightweight**: use shapes and text placeholders for cards
  and assets. **Do not embed images** — no data-URI pictures, sprites,
  or screenshots inside `.drawio` files. Embedding images (e.g. the card
  SVGs under `godot/board_games/assets/cards/`) balloons the file —
  `board_setup.drawio` was ~8 KB with rectangles vs ~1 MB with SVGs.
  For visual reference on what a real board looks like, see
  `existing_examples/` instead of pasting images into the mockup.
- **Layers**: use drawio layers to separate concerns (e.g. board vs.
  annotations); each layer can be shown/hidden/locked independently in
  the layers panel. drawio has no pinned-comment feature — keep design
  rationale as prose in the GDD instead.
- **Raster previews**: if a PNG is ever needed (e.g. for inline display
  somewhere that can't render `.drawio`), export from the VS Code
  extension or `drawio --export --format png file.drawio`.

### Where mockups live

Mockup files currently live in `mockups/` for games that don't have
their own GDD directory (e.g. `mockups/spider.drawio`,
`mockups/chess.drawio`, `mockups/checkers.drawio`,
`mockups/golf.drawio`, `mockups/tripeaks.drawio` for the board_games
titles), or alongside the GDD they belong to when one exists
(`gdd/klondike/board_setup.drawio`). New mockups for a game with a GDD
dir go in that game's folder; otherwise use `mockups/`.

`existing_examples/` holds freely-licensed screenshots/diagrams of
existing board-game software (Aisleriot, XBoard, Capers, layout
diagrams) for visual reference only — see `existing_examples/SOURCES.MD`
for provenance. They are never embedded in mockups.
