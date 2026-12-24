# Tetris Assets — Research

Candidate free-for-commercial-use **CC0** art and audio for the Tetris
front-ends: `rust/tetris` (ggez app + `tetris_godot` GDExtension) and
`godot/tetris`. Researched 2026-12-23.

Both front-ends draw tetrominoes **procedurally** — `rust/tetris/app`
renders colored ggez rects and `godot/tetris/tetris/tetris.gd` calls
`draw_rect` per cell (flat cyan for the falling piece, dim gray for the
settled stack). There are no sprites, no per-piece colors, and no sound
effects, so everything below is optional visual/audio polish.

## Candidates — tetromino sprites & backgrounds (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Tetris Assets — Pumpkinsmasher17 | <https://pumpkinsmasher17.itch.io/tetris-assets> | CC0 | PNG, pre-sliced sheets + individual files | Purpose-built pack (~62 KB): tetromino blocks in the classic 7-color scheme, ghost-piece variants, and grid tiles. itch.io free download goes through a €0 checkout — same pattern as the adopted VerzatileDev checkers pack. |
| Tetris game assets — UnLucky Studio (Sujit Yadav) | <https://unluckystudio.com/free-game-artassets-15-tetris-game-assets/> | CC0 | PNG + bundled font | Background plus tetromino pieces in a dark palette; ships the Teletoon Lowercase font (verify the font's own license before adopting it — the pack page claims CC0 for the whole bundle). |
| NES-style tetromino game art — devurandom | <https://opengameart.org/content/nes-style-tetromino-game-art> | CC0 | PNG tileset + palettes | Full NES-restriction screens (title, level select, game, stage-clear) built with NES Screen Tool — a retro-styled board and block tileset in one 28 KB zip. |
| Arcade Pack — Buch | <https://opengameart.org/content/arcade-pack> | CC0 | PNG sheet (16×16) | Overdithered 16×16 arcade pieces in Arne's 16-color palette, explicitly aimed at tetris/breakout/match-3 clones. Attribution not required. |
| Kenney Puzzle Pack / puzzle game art | <https://kenney.nl/assets/puzzle-pack>, <https://opengameart.org/content/puzzle-game-art> | CC0 | PNG + SVG vector sources | Gems, stars, paddles, cursors — usable for block skins, HUD decorations, and a piece-preview frame. |
| Tetris Clone "Masonry" assets — Nambiar | <https://lpc.opengameart.org/content/tetris-clone-masonry> | CC0 | PNG | Javascript tetris-clone art (blocks, backgrounds). **Caveat:** the author removed one screen image that was not their own work — re-verify the zip contents before adopting anything beyond the block tiles. |
| Wikimedia Commons tetromino shapes | <https://commons.wikimedia.org/wiki/Category:Tetris> | CC0 / PD (per-file) | PNG / SVG | Simple piece silhouettes; check the license tag on each individual file before use. |

## Candidates — sound effects (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Arcade & Indie Game SFX — Riclmbr | <https://riclmbr.itch.io/arcade-indie-game-sound-effects-pack-100-platformer-shooter-combat-puzzle-po> | CC0 | WAV + OGG + MP3 | 100 arcade sounds with a **dedicated puzzle set: block drops, line clears, and a rising 5-step combo chain** — near-perfect coverage of tetris events (move, rotate, lock, clear 1–4, level up, game over). "No generative AI" declared on the page. |
| line-clear — pixelfx | <https://pixelfx.io/sfx/line-clear/> | CC0 | WAV (44.1 kHz mono) | Single-purpose line-clear one-shot in 4 takes; the site publishes synthesis parameters and ships Godot `AudioStreamRandomizer` snippets. Good fallback if a full pack is unwanted. |
| 512 Sound Effects (8-bit) — SubspaceAudio | <https://opengameart.org/content/512-sound-effects-8-bit-style> | CC0 | WAV | Large organized retro collection; the `Jump`/`Coin`/`Select` families map onto rotate / line-clear / menu events. Part of the larger "1000 Retro Sound Effects" itch.io pack. |
| Arcade Sound Effects Pack — Chequered Ink | <https://ci.itch.io/arcade-sound-effects-pack> | CC0 | WAV | 100 retro arcade SFX, ~4 MB total. |
| 50 CC0 retro / synth SFX — rubberduck | <https://opengameart.org/content/50-cc0-retro-synth-sfx> | CC0 | WAV + LMMS sources | Synth one-shots authored in LMMS (ZynAddSubFX); LMMS project files included so parameters can be tweaked. |
| Freesound CC0 1.0 | <https://freesound.org> | CC0 (per-sound) | WAV / MP3 | Precedent in repo: `rust/racing` adopts Freesound CC0 loops and records them in `app/assets/sounds/SOURCES.MD`. |

## Recommendation

**No adoption yet** — the game is intentionally minimal, but if a
visual pass happens:

1. **Pumpkinsmasher17 Tetris Assets** is the most direct drop-in:
   per-block sprites in the standard palette plus ghost-piece
   variants, which the current `draw_rect` loop could swap for
   `Sprite2D`/textured quads per cell.
2. **Riclmbr Arcade & Indie SFX** for the full event set (block
   drop, line clear ×1–4 via the combo chain, level up, game over);
   a single `line-clear.wav` from pixelfx is the lighter option.
3. Keep the procedural rects as a fallback so the game still runs
   without asset files, matching how the card games fall back to a
   drawn white face when SVG loading fails.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
the source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`rust/tetris/assets/` or `godot/tetris/assets/`, create a
`docs/assets/used/<PACK>.MD` provenance record, and add the files
to the project's `ASSETS_USED.md` manifest. itch.io "free"
downloads still pass through a €0 storefront checkout.
