# Marbles (After Dark screensaver) — Research

Candidate free-for-commercial-use **CC0** image assets for the Rust
`marbles` project (`rust/marbles`). Researched 2026-12-23.

The `marbles_app` front-end draws marbles **procedurally** — colourful
marble spheres, smiley/shocked faces, pins, walls — with no external
artwork (see `rust/marbles/README.MD`: "draws marbles procedurally (no
original artwork)"). Any adoption here is optional visual variety, not
a replacement.

## Candidates — marble / pin textures (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Kenney Board Game Icons | <https://kenney-assets.itch.io/board-game-icons> | CC0 | PNG + SVG | 250+ icons incl. round tokens/dots usable as marble face variants (smiley/shocked) and pin-head icons. SVG sources scale to any resolution. |
| Kenney Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG + spritesheets | 490 assets; round tokens/discs in 7 colors x 3 styles could be recolored into marble looks. Card/dice assets less relevant. |
| Kenney 1-Bit Pack (crown/hat shapes) | <https://simplepixelart.com/art/crown-or-hat-3-1-bit-pixel-art> | CC0 | PNG 8/16/24/32/64px + SVG + PDF | 1-bit silhouettes — too stark for the After Dark marble style; listed only as a fallback pin shape. |

## Candidates — board / background textures (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| LivePBR card_table_felt.png | `godot/board_games_godot3/assets/textures/card_table_felt.png` | CC0 | PNG | Already CC0 in repo; see `godot/board_games_godot3/assets/textures/README.md`. Could serve as a neutral board/felt background for marbles if textures were added. |
| Kenney UI Pack | <https://kenney.nl/assets/ui-pack> | CC0 | PNG + Atlas | Panels/borders usable as score/HUD frames. |

## Recommendation

**No adoption yet.** Marbles intentionally remains asset-free/procedural.
If textures are desired later, **Kenney Board Game Icons** (CC0) for
marble-face variants and **card_table_felt.png** (already CC0, in-repo)
for a board background are the best fits. Round Kenney tokens from the
Boardgame Pack could be reworked into marble spheres with simple
shading.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record source
URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`rust/marbles/assets/`.
