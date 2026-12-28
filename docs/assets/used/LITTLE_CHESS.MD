# Little Chess — Used Assets

CC0 chess asset pack adopted for the **checkers board** (and staged
for a future chess project).

## Provenance

| | |
|---|---|
| Pack | "Little Chess — Free Minimal 2D Chess Asset Pack" |
| Author | gexclash (<https://github.com/gexclash>, <https://gexclash.itch.io/little-chess>) |
| License | **CC0 1.0 Universal** — copy/modify/distribute/commercial use, no attribution required |
| Source file | `local/little chess.zip` (repo-local download; itch.io free checkout) |
| Extracted to | `local/little_chess/` (full pack: 12 piece PNGs 512px, `tile_light.png`/`tile_dark.png`, `board.png` starting-position board, `pieces_spritesheet_512.png`, SVG sources, `LICENSE.txt`, `README.md`) |
| Date verified | 2026-12-22 |

## What was adopted

The checkers board (`godot/board_games_godot3/scenes/board.tscn` →
`board_texture`) now uses a composite built from the pack's two
board tiles:

| Repo file | Derived from | Notes |
|---|---|---|
| `godot/board_games_godot3/assets/textures/checker_board_littlechess.png` | `png/tile_light.png` + `png/tile_dark.png` | 8x8 alternating composite, `(file+rank)` even = light tile (matches `board.gd` parity), resized 4096→2048px |
| `godot/board_games_godot3/assets/textures/tile_light.png` | `png/tile_light.png` | kept as source tile |
| `godot/board_games_godot3/assets/textures/tile_dark.png` | `png/tile_dark.png` | kept as source tile |

Mirrored into `godot/board_games_godot3/assets/textures/` (that project
instances the same checkers scenes).

`checker_board_brown.png` (VerzatileDev) remains in the repo as an
unused alternate board texture.

## Chess pieces (adopted 2026-12-24)

The 12 piece PNGs were adopted for the board_games Chess game
(`godot/board_games_godot3/chess/`):

| Repo file | Derived from | Notes |
|---|---|---|
| `godot/board_games_godot3/assets/textures/chess/{white,black}_{king,queen,rook,bishop,knight,pawn}.png` | `png/<color>_<piece>.png` | 12 files, 512x512 RGBA, unmodified copies |

`chess/board_view.gd` draws them via `draw_texture_rect` at ~92%
of the cell size; the board itself reuses the
`checker_board_littlechess.png` 8x8 composite above.

## Not yet adopted

`board.png`, the spritesheet, and SVG sources stay in
`local/little_chess/`. See `docs/assets/researched/CHESS_ASSETS.MD`
for the full candidate list this pack was chosen from.

## License checklist

- [x] Source URL resolves (itch.io page + local zip)
- [x] License confirmed CC0 (`LICENSE.txt` in the zip)
- [x] Author recorded (gexclash)
- [x] No copyrighted material reused — pack is the author's own work
- [x] Tracked in `docs/FREE_SOUNDS_AND_IMAGES.MD`
