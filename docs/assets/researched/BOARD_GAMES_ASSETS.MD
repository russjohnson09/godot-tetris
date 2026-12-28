# Board & Table Games Assets — Research

Candidate free-for-commercial-use **CC0** art for the remaining
board/table game projects with no dedicated research file:
`rust/mancala`, `rust/chinese_checkers`, `rust/scrabble`,
`rust/peggle`, `rust/wine_glasses`, and `rust/tower_of_hanoi`.
Researched 2026-12-23.

These apps are all procedurally drawn ggez front-ends (shapes and
text, no external art), so adoption is optional polish — same
situation as `MARBLES_ASSETS.MD`. Per-game picks first, then shared
packs.

## Per-game picks (CC0)

| Game | Asset | Source | License | Format | Notes |
|---|---|---|---|---|---|
| `scrabble` | Kenney Letter Tiles | <https://opengameart.org/content/letter-tiles> | CC0 | PNG 256px ×215 + sheets + vector | Every letter in 8 styles (flat → textured) — drop-in tile faces; best single pick for scrabble. |
| `scrabble` | 2D Word Game Pack — Screaming Brain Studios | <https://opengameart.org/content/2d-word-game-pack> | CC0 | PNG sheets + Tiled `.tsx` | 7,584 tiles: letter/point overlays **and full game-board tile-sheets** (top-down + isometric, flat + thick) — covers the board too, not just tiles. |
| `scrabble` | Scrabble-like Tiles — TokyoGeisha | <https://opengameart.org/content/scrabble-like-tiles> | CC0 | PNG | Small (~80 KB) simple letter-tile set; lighter alternative to the two above. |
| `mancala` | Rad Potato Ultimate Game Component Kit | <https://rad-potato.itch.io/pixel-perfect-ultimate-game-component-kit> | CC0 | PNG | Kit includes a **mancala board** plus seeds/stones-adjacent tokens and bingo balls usable as captured-stone counters. |
| `mancala` / `chinese_checkers` | Marbles — SpiderDave | <https://opengameart.org/content/marbles> | CC0 | PNG sheets | Procedurally generated glass-marble sprites — ideal for mancala stones and chinese-checker marbles; recolor per player. |
| `chinese_checkers` | Kenney Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG | Pawn/peg pieces in 7 colors match the 6-army + empty-peg structure of a chinese checkers board. |
| `peggle` | 2D pinball sprites — rounddroid | <https://opengameart.org/content/2d-pinball-sprites> | CC0 | PNG | Ball, bumper, slingshot, flipper, wall — small set that maps directly onto peggle's ball/pegs/bumpers. |
| `peggle` | Beach Side Pinball Assets — ChiliGames | <https://opengameart.org/content/beach-side-pinball-assets> | CC0 | PNG | Themed bumper/board set if a fuller pinball look is wanted. |
| `peggle` / `wine_glasses` | Kenney Physics Assets | <https://kenney.nl/assets/physics-assets> | CC0 | PNG + WAV | Pegs, balls, blocks **plus physics-impact sound effects** — covers both games' ball/glass-collision feedback. |
| `tower_of_hanoi` | Kenney Boardgame Pack discs | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG | Stacked flat discs/pawns approximate the disks; Poly Haven wood PBR can texture the pegs/base. |

## Shared packs useful across all six (CC0)

| Asset | Source | License | Notes |
|---|---|---|---|
| Kenney Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | 399 generic pieces + dice + chips + 12 bonus board-game OGG sound effects — fallback art/audio for every game here. |
| Rad Potato Ultimate Game Component Kit | <https://rad-potato.itch.io/pixel-perfect-ultimate-game-component-kit> | CC0 | 1000+ pixel sprites: boards (incl. mancala), checkers, reversi, dice, chips, markers, move highlights. |
| Kenney UI Pack | <https://kenney.nl/assets/ui-pack> | CC0 | Buttons/panels/sliders for menus and HUDs. |
| LivePBR `card_table_felt.png` | `godot/board_games_godot3/assets/textures/card_table_felt.png` | CC0 (in repo) | Table-surface background for mancala / chinese checkers. |
| Poly Haven PBR | <https://polyhaven.com> | CC0 | Wood/stone/marble textures — board bases for tower of hanoi, mancala, chinese checkers. |

## Recommendation

**No adoption yet** — all six are asset-free by design. Priority
order if a polish pass happens:

1. `scrabble` → **Kenney Letter Tiles** (tiles only) or
   **Screaming Brain 2D Word Game Pack** (tiles + board — the
   complete option).
2. `mancala` / `chinese_checkers` → **SpiderDave Marbles** (CC0
   stones/marbles) over a felt or wood background.
3. `peggle` / `wine_glasses` → **Kenney Physics Assets** for
   ball/peg sprites *and* matching impact sounds.
4. `tower_of_hanoi` → Kenney discs + Poly Haven wood, or keep
   procedural (the clean 3-peg look already reads well).

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`rust/<game>/assets/`; create a `docs/assets/used/<PACK>.MD` record
and a project `ASSETS_USED.md`/`SOURCES.MD` manifest.
