# Technical Notes — Platformer

High-level implementation notes for the platformer described in
`docs/game_docs/gdd/PLATFORMER.MD`.

## Stack

- The Godot 4 project (`godot/platformer/`) was removed when the
  repo migrated all Godot work to Godot 3 — only the Rust core
  remains.
- **Rust workspace** at `rust/platformer/`:
  - `platformer_core` — display-independent rules/level crate: ASCII
    level definition, grid/cell encoding, spawn/goal/enemy/platform
    extraction, and `validate()` (markers present, nothing solid
    under spawns, enemies not inside terrain, platform travel bands
    clear).

## Level format

Levels are ASCII maps parsed by `platformer_core`. `validate()` runs
before load so malformed levels fail fast in Rust, not at runtime in
a scene tree.

## Testing

- `cargo test --manifest-path rust/platformer/Cargo.toml -p platformer_core`
  for the rules crate.
