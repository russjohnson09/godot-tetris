# Checkers Assets — Research

Candidate free-for-commercial-use art for the checkers board and
game pieces. Researched 2026-12-22.

Current state: `godot/board_games_godot3` draws the checkers board
and pieces
**procedurally** — there are no texture assets in the project
(`scenes/board.tscn`, `scenes/piece.tscn`). Anything adopted here
is a visual upgrade, not a replacement.

## Candidates

### Purpose-built checkers packs

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Checkers (CC0) — VerzatileDev | <https://verzatiledev.itch.io/checkers> | CC0 | PNG spritesheets + individual sprites | Made with Godot/Inkscape; multiple board and piece styles. Best overall fit. |
| Board Games: Pawns & Checkers — moxica | <https://moxica.itch.io/boardgames> | Free for commercial use, custom terms | PNG | 82 sprites: two draughts sets (12 + 24 pieces), Go stones/board, pawns, tokens, pie charts. License permits use/modification in projects but **not redistribution or resale of the assets** — fine for a shipped game, not CC0-pure. |
| PIXEL PERFECT: Ultimate Game Component Kit — Rad Potato | <https://rad-potato.itch.io/pixel-perfect-ultimate-game-component-kit> | CC0 | PNG | 1000+ sprites incl. chess/checker pieces and boards in light/dark themes; 16x16 and 32x32 pixel art. Large download; pixel-art style only. |

### OpenGameArt

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Simple Checker Pieces — optimuspryne | <https://opengameart.org/content/simple-checker-pieces> | CC0 | `.blend` (3D) | Only relevant for a 3D route. |
| Chess/Checkers Board — optimuspryne | <https://opengameart.org/content/chesscheckers-board> | CC0 | PNG preview + textures | Board-edge (bamboo) and tile (marble) textures; 3D-category listing. |
| Seamless Chess or Checkers Squares — Tim_Supermonkey | <https://opengameart.org/content/seamless-chess-or-checkers-squares-0> | CC0 | PNG | Board-square textures; "seamless" claim disputed in comments — the wood variant is the usable one. |
| Checker - Chess Set — shampooan | <https://opengameart.org/content/checker-chess-set> | **CC-BY 4.0** | PNG/7z | Clean board + red/black discs, but requires attribution — deprioritized. |

### Kenney (all CC0, SVG sources included)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG + spritesheets | 399 generic pieces (19 shapes x 7 colors x 3 styles), plus cards/dice and CC0 sound effects. Pieces are not checker-shaped but the clean vector style scales to any resolution. Most battle-tested CC0 game-art source. |
| Board Game Icons | <https://kenney-assets.itch.io/board-game-icons> | CC0 | PNG + SVG | 250+ icons; more UI/icon-oriented than pieces. |

## Assets already in this repo

- `godot/board_games_godot3/assets/textures/card_table_felt.png` — **CC0**
  (see `godot/board_games_godot3/assets/textures/README.md` and
  `docs/FREE_SOUNDS_AND_IMAGES.MD`). Already LFS-tracked; can be
  reused directly or as a board-region crop for checkers,
  consistent with the other games' look.

## Recommendation

For the current 2D top-down style: **VerzatileDev's Checkers pack**
(CC0, Godot-made, several styles to choose from) for pieces, with
either that pack's boards or the existing `card_table_felt.png`
texture for the board. For a pixel-art direction, Rad Potato's kit.
Kenney's Boardgame Pack is the fallback if a generic-token look is
acceptable.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
the source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`godot/board_games_godot3/assets/`.
