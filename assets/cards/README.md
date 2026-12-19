# Shared playing-card SVG assets

This directory is the **shared, version-controlled card art set** for the
whole monorepo — both the Rust projects and the Godot projects.

- 52 card faces named `{Rank}_of_{Suit}.svg` (e.g. `Ace_of_Spades.svg`,
  `10_of_Hearts.svg`) plus `Back01.svg`–`Back04.svg` card backs.
- All files are public domain (CC0); provenance and source URLs are
  documented in `rust/klondike/docs/ASSETS_USED.MD`.
- Refresh them with `cargo run --manifest-path rust/klondike/Cargo.toml
  -p klondike_update_cards` (see `rust/klondike/README.MD`).

## Who uses these

Rust front ends (`rust/*/app`, `rust/golf_kids/gui`) locate the files at
runtime by trying `CARGO_MANIFEST_DIR`-relative and CWD-relative paths —
see `get_or_load_card_image` in e.g. `rust/klondike/app/src/render.rs`.
Any new Rust card game should reuse the same candidate-path pattern
rather than vendoring its own copy.

Godot projects cannot read outside their project directory via `res://`,
so a Godot project that needs card art should copy the needed SVGs into
its own project folder (Godot's importer then generates the `.import`
files); this directory remains the single source of truth to copy from.
