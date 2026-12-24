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
drawn in **drawio** (`.drawio` files, edited in the drawio desktop app
or app.diagrams.net) rather than described in prose or generated as
images. Mockups are vector and self-contained, so they stay editable
and need no render pipeline.

Mockup files currently live alongside the GDD they belong to
(e.g. `gdd/klondike/board_setup.drawio`), but they change more often
than the design text and will probably move to a dedicated `mockups/`
folder at some point — check for one before adding new files.
