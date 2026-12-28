# Mega Bot — Used Assets

CC0 pixel-art pack adopted for the **platformer** project
(`godot/platformer/` — removed with the Godot 4 cleanup; the sprites
are no longer in the repo).

## Provenance

| | |
|---|---|
| Pack | "Mega Bot" — Mega Man-style 8-bit game kit by ansimuz |
| Author | Luis Zuno / ansimuz (<https://ansimuz.itch.io/mega-bot>) |
| License | **CC0** — public domain, commercial use OK, credit not required |
| Sources | <https://ansimuz.itch.io/mega-bot> (`megabot assets files.zip`, 2.3 MB) and <https://opengameart.org/content/mega-bot-assets-pack> (`megabot assets files.zip`, 24.6 KB sprite subset) |
| License text | `ASSET_LICENSE.txt` in the (removed) `godot/platformer/assets/` — verbatim from the pack |
| Date verified | 2026-02 (downloaded during platformer scaffolding) |

The pack also ships a Godot demo project, Windows/macOS builds, four
music tracks, and additional environment packs — none of those are
used here.

## What was adopted

All files lived under `godot/platformer/assets/` (project removed).
Per-file usage was itemized in `godot/platformer/assets/ASSETS_USED.md`.

| Repo file(s) | Used by | Notes |
|---|---|---|
| `player/*.png` (10 files) | `scripts/player.gd` | idle, jump, 4-frame run cycle, shoot, 4 charge-shot frames |
| `enemy/enemy1.png`, `enemy2.png` | `scripts/enemy.gd` | two walker variants (kind 1 / kind 2) |
| `enemy/enemy3.png`, `enemy4.png` | `scripts/enemy.gd` | **not from the pack** — generated, see below (kind 3 flyer / kind 4 hopper) |
| `explosion/explosion1-3.png` | `scripts/explosion.gd` | 3-frame death animation |
| `shot.png` | `scripts/bullet.gd` | player bullet sprite |
| `bg.png` | `scripts/bg.gd` | purple city backdrop, tiled horizontally as a parallax layer |
| `megabot_tileset.png` | — | kept for reference; **unused** (see below) |
| `tiles.png` | `scripts/level.gd` | **not from the pack** — generated, see below |

## Modifications

- `bg.png`: pure-black pixels were repainted dark indigo
  (`#100824`) so the night-sky gaps match the level palette instead
  of reading as empty void. City artwork is untouched.

## Why `tiles.png` is generated

The pack's `megabot_tileset.png` uses an ambiguous autotile layout
(16px cells mixing terrain, pipes, and decorations) that could not be
decoded reliably without the author's Godot demo. Rather than guess,
`rust/platformer/platformer_core/src/bin/gen_assets.rs` generates a
small clean tileset (5 tiles: 2 dirt variants, 2 grass variants, 1
stone platform) in the pack's palette. Re-run it with:

```
cargo run --manifest-path rust/platformer/Cargo.toml \
    -p platformer_core --bin gen_assets
```

## Why `enemy3.png` / `enemy4.png` are generated

The pack ships only the two walker bots (`enemy1`, `enemy2`). The
newer enemy kinds — kind 3 (flyer drone) and kind 4 (hopper) — are
painted pixel-by-pixel by the same `gen_assets` bin in the pack's
bot palette (navy outline, blue body, yellow visor, orange
thruster), so they read as members of the same faction. Re-run the
command above to regenerate all three generated files.

## Not adopted

The pack's tilesets, pipes, base interiors, extra environment packs
(MegaBot Areas Pack 1/2), Godot demo project, and music tracks remain
unused. `megabot_tileset.png` is retained in `assets/` as a reference
for future level themes.

## License checklist

- [x] Source URLs resolve (itch.io page + OpenGameArt page)
- [x] License confirmed CC0 (pack license text saved to `ASSET_LICENSE.txt`)
- [x] Author recorded (ansimuz / Luis Zuno)
- [x] No copyrighted material reused — pack is the author's own work
- [x] Tracked in `docs/FREE_SOUNDS_AND_IMAGES.MD` and `docs/assets/used/`
