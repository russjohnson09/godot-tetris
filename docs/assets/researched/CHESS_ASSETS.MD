# Chess Assets — Research

Candidate free-for-commercial-use art for a future chess front-end
(`godot/` chess project does not exist yet; this is groundwork).
Researched 2026-12-22.

## Candidates

### Purpose-built chess packs

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| 2D Chess Pack — Screaming Brain Studios | <https://screamingbrainstudios.itch.io/isometric-chess> (itch.io, free) and mirror on <https://opengameart.org/content/2d-chess-pack> | CC0 | PNG + Tiled `.tsx` | **Best overall fit.** Two kits: Top-Down (512px boards, 64x72 tile-sets, 128px piece tile-sets) and Isometric (1024px). 12 board variations (tops/bases/full boards), 8 piece tile-set variations (104 tiles each — all 12 pieces x facing directions), separate materials so pieces/boards mix-and-match. ~20 MB download. Made for exactly this use case. |
| Little Chess — gexclash | <https://gexclash.itch.io/little-chess> | CC0 | PNG (512px, transparent) + SVG + spritesheet + board tiles | Minimal flat style, 12 pieces (K/Q/R/B/N/P x2), consistent baseline, readable at 32px — suits a mobile board game. Only 116 KB. Palette documented (`#AA6222`/`#DDA15E` tiles). |
| Chess Set (Pixel Art) — GChoc | <https://gchoc.itch.io/pixel-art-chess-set> | CC0 | PNG spritesheets + animation frames | Pixel-art direction: 5 board colour variants, 4 piece colour variants, selection animation. Static + animated sheets. |
| 2D Pixel Chess Asset Pack — JoyTree Studios | <https://joytree-studios.itch.io/chess> | CC0 | PNG (16x16 tileset) | Tiny pixel tileset incl. board with coordinates + both piece sets. "You can modify but not redistribute" note on the page — verify before shipping; CC0 covers project use. |

### OpenGameArt singles

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Chess pieces and a board — Drummyfish | <https://opengameart.org/content/chess-pieces-and-a-board> | CC0 | PNG, 52x52 sprites | Board + three piece styles in one zip (~340 KB). Small/dated look; usable for a retro style. |
| Colorful Chess Pieces — Arsonide | <https://opengameart.org/content/colorful-chess-pieces> | CC0 | PNG, 128x128 | Sovereign-Chess-coloured variants of a public-domain piece set; pieces only, no board. |
| Chess board & pieces — KillGorack | <https://opengameart.org/content/chess-board-pieces> | CC0 | PNG/Blender | Photorealistic wood set; textures are author's own, HDRI from Poly Haven (CC0). 3D-oriented but PNGs usable. |
| Madware's Chess Set | <https://opengameart.org/content/madwares-chess-set> | CC0 | PNG tilesets 64–1024px + separate tiles + `.fla` | Tile-based board + pieces at many resolutions. |

### Famous set — license caveat

| Asset | Source | License | Notes |
|---|---|---|---|
| Cburnett chess pieces (Wikipedia / Lichess default) | <https://en.wikipedia.org/wiki/User:Cburnett/GFDL_images/Chess>, `lichess-org/lila/public/piece/cburnett` | **GFDL / BSD / GPL tri-license** (CC BY-SA 3.0 on some files) | The most recognisable 2D chess set, but it is **not CC0** — GPL/CC BY-SA obligations make it a poor fit for a clean commercial asset pipeline. Lichess itself ships it under GPLv2+. Skip unless attribution/share-alike is acceptable. |

### Supporting assets

- **Board textures**: Kenney/OpenGameArt wood textures, or Poly Haven (CC0) wood/photo textures if building a custom-rendered board — same approach as the checkers `card_table_felt.png` reuse.
- **Kenney Boardgame Pack** (<https://kenney.nl/assets/boardgame-pack>, CC0): generic tokens/pieces — fallback if a stylised look is wanted, but nothing chess-shaped.

## Recommendation

**Adopted (2026-12-22): Little Chess** — its two board tiles now
form the checkers board (`checker_board_littlechess.png`, see
`docs/assets/used/LITTLE_CHESS.MD`); the 12 chess pieces are staged
in `local/little_chess/` for a future chess project.

For a future chess front-end, **Screaming Brain Studios 2D Chess
Pack** (CC0, top-down kit) remains the primary candidate — it has
real boards *and* all 12 pieces in multiple styles at usable
resolutions. GChoc's pixel set covers a pixel-art direction.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
the source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
the chess project's `assets/` directory. itch.io "free" downloads
still go through the storefront checkout (email + €0) — same as
the VerzatileDev checkers pack; grab the zip manually and drop it
in Downloads.
