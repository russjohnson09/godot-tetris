# AGENTS.md — game_docs

This folder holds paired documentation for each Godot game in the repo:
one **game design document** (GDD) and one **technical notes** doc per
game/project. Keep both current when game behavior or architecture
changes — stale docs are worse than none.

## Layout

```
docs/game_docs/
  gdd/     <GAME>.MD   — business/user-facing design doc
  tech/    <GAME>.MD   — high-level implementation notes
```

One file per game or project, named after the project directory
(`godot/platformer` → `PLATFORMER.MD`, `godot/board_games` →
`BOARD_GAMES.MD`). When a new game is added under `godot/`, add a
matching pair.

## GDD guidelines (`gdd/`)

The GDD sells the game to a reader — it describes *what* the game is
and *who* it's for, never *how* it's built.

- **Do include:** elevator pitch, vision, target audience, core design
  pillars, gameplay loop, controls, enemies/features described by
  player-facing behavior, art direction, success criteria, and
  out-of-scope items.
- **Do not include:** engine or framework names, programming languages,
  crates, file paths, architecture diagrams, backend details, or
  library choices. Functionality may be described in user terms
  ("play online against a friend," "host or join a game") but never by
  its implementation (no WebRTC, Firebase, GDExtension, etc.).
- **Length:** roughly one page. High-level only — no tuning values,
  exact mechanics tables, or implementation specifics.
- **Tone:** marketing/design register, not engineering.

## Tech doc guidelines (`tech/`)

The tech doc explains *how* the GDD is implemented — but stays high-level.

- **Do include:** engine and language, project directory, the Rust
  crates/GDExtension nodes that own rules and presentation, the
  core/front-end split, scene/script responsibilities at a naming level,
  asset provenance pointers, testing commands, and how to run the game.
- **Do not include:** line-level implementation detail, API signatures,
  or anything that duplicates the GDD's player-facing descriptions.
- **Length:** roughly one page.
- Start with a pointer to the matching GDD
  (`docs/game_docs/gdd/<GAME>.MD`) so the pair stays navigable.

## Cross-references

Each tech doc links to its GDD. Do **not** add links from the GDD back
to the tech doc — keep the GDD clean of implementation pointers.
