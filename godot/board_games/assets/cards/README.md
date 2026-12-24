# Shared playing-card SVG assets

This directory is the **shared, version-controlled card art set** for the
whole monorepo — both the Rust projects and the Godot projects. It lives
inside the `board_games` Godot project so Godot can load the files
directly as `res://assets/cards/<name>.svg` (the editor's importer
generates the usual `.import` sidecars).

- 52 card faces named `{Rank}_of_{Suit}.svg` (e.g. `Ace_of_Spades.svg`,
  `10_of_Hearts.svg`) plus `Back01.svg`–`Back08.svg` card backs
  (Back09–Back10 exist upstream but aren't downloaded yet).
- All files are public domain (CC0); provenance and source URLs are
  documented in `rust/klondike/docs/ASSETS_USED.MD`.
- Refresh them with `cargo run --manifest-path rust/klondike/Cargo.toml
  -p klondike_update_cards` (see `rust/klondike/README.MD`). Note that
  Wikimedia rate-limits aggressively these days (429s with long
  `Retry-After` windows, blamed on AI-driven server costs) — pace
  manual downloads and prefer the update tool for bulk fetches.

## Who uses these

**Godot:** load via `res://assets/cards/<name>.svg`. Any Godot project
that needs card art should copy the SVGs it needs into its own project
folder (Godot cannot read outside its project directory via `res://`);
this directory remains the single source of truth to copy from.

**Rust:** the ggez front ends (`rust/*/app`, `rust/golf_kids/gui`)
locate the files at runtime by trying `CARGO_MANIFEST_DIR`-relative and
CWD-relative paths — see `get_or_load_card_image` in e.g.
`rust/klondike/app/src/render.rs`. Any new Rust card game should reuse
the same candidate-path pattern rather than vendoring its own copy.
