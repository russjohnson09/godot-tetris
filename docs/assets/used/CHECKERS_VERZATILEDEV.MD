# Checkers board & pieces — VerzatileDev "Checkers (CC0)"

Asset pack used for `godot/checkers` board and game-piece art,
selected 2026-12-22 and integrated the same day.

| Field | Value |
|---|---|
| Asset | Checkers (CC0) |
| Author | VerzatileDev (<https://verzatiledev.itch.io>) |
| Source | <https://verzatiledev.itch.io/checkers> |
| License | **CC0 1.0 Universal** — public domain; commercial use, modification, and redistribution all permitted, no attribution required (appreciated) |
| Format | PNG spritesheets + individual sprites (an SVG variant `Checkers_SVG_By_VerzatileDev.zip` also exists in earlier devlogs) |
| File | `Checkers_By_VerzatileDev.zip` (~1.5 MB) |
| Date verified | 2026-12-22 |

## Files used (extracted to `godot/checkers/assets/textures/`)

The zip contains a `CheckerPieces_PNG_By_VerzatileDev.png`
spritesheet (8 piece sprites) and four `Individual Boards/*.png`
board textures (Black / Brown / Gray / Green variants, each a single
8x8 board filling the canvas). An `Individual/` folder holds the same
8 piece sprites pre-cut.

| Bundled sprite | Used as | Notes |
|---|---|---|
| `Individual/Checkers_g31.png` (red disc, 251x258) | `checker_piece_red.png` | "red" player role |
| `Individual/Checkers_g32.png` (slate/blue-gray disc, 251x258) | `checker_piece_black.png` | "black" player role — same style and dimensions as g31; reads as the dark piece |
| `Individual Boards/CheckerBoard_Brown_PNG_By_VerzatileDev.png` (8x8 board, ~3339x3401) | `checker_board_brown.png` | Cropped to content and resized to 1024x1043; matches the previous warm wood colour scheme |

Processing: sprites resized to 256x256, board to 1024px wide —
all well above the ~48px on-screen piece size and 512px board, so
no quality loss at runtime.

### Unused alternates (still in the zip, not committed)

- Pieces: `Checkers_g29.png` (yellow), `g30` (blue), `g33` (white),
  `g34` (black), `g35` (cream), `g36` (charcoal) — other colour
  styles; g35/g36 are larger (330x330) ornate variants.
- Boards: Black, Gray, Green variants — swap by pointing
  `board_texture` in `scenes/board.tscn` at a different file.

## Integration

- `scenes/piece.tscn` — `red_texture`/`black_texture` exports on
  `piece.gd` select the sprite per role; kings still get the
  procedural crown dots drawn on top (the pack has no king
  variant).
- `scenes/board.tscn` — `board_texture` export on `board.gd` draws
  the board texture in `_draw()`; selection/last-move/hover
  highlights render on top unchanged. Procedural square colours
  remain as fallback when `board_texture` is null.
- Gameplay logic untouched — presentation only.

## License checklist

- [x] Source URL resolves to the original listing.
- [x] License confirmed CC0 on the asset page and devlog
      ("Now CC0 license", 2026-03-23).
- [x] Author recorded.
- [x] Exact bundled files used recorded above.
