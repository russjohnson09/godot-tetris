# Checkers board & pieces — VerzatileDev "Checkers (CC0)"

Asset pack used for `godot/board_games_godot3` checkers board and
game-piece art,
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

## Files used (extracted to `godot/board_games_godot3/assets/textures/`)

The zip contains a `CheckerPieces_PNG_By_VerzatileDev.png`
spritesheet (8 piece sprites) and four `Individual Boards/*.png`
board textures (Black / Brown / Gray / Green variants, each a single
8x8 board filling the canvas). An `Individual/` folder holds the same
8 piece sprites pre-cut.

| Bundled sprite | Used as | Notes |
|---|---|---|
| `Individual/Checkers_g35.png` (white/cream ornate disc, 330x330) | `checker_piece_light.png` | "red" player role — the pack's sides are light vs dark; red maps to the light sprite |
| `Individual/Checkers_g36.png` (charcoal ornate disc, 330x330) | `checker_piece_dark.png` | "black" player role — identical ornate template to g35 in the dark colourway, the pack's matched opposing side |
| `Individual Boards/CheckerBoard_Brown_PNG_By_VerzatileDev.png` (8x8 board, ~3339x3401) | `checker_board_brown.png` | Cropped to content and resized to 1024x1043; matches the previous warm wood colour scheme |

Processing: sprites resized to 256x256, board to 1024px wide —
all well above the ~48px on-screen piece size and 512px board, so
no quality loss at runtime.

### Unused alternates (still in the zip, not committed)

- Pieces: `Checkers_g29.png` (yellow), `g30` (blue), `g31` (red),
  `g32` (slate), `g33` (white), `g34` (black) — other colour
  options at the smaller 251x258 size; g35/g36 (used) are the
  larger 330x330 ornate pair.
- Boards: Black, Gray, Green variants — swap by pointing
  `board_texture` in `scenes/board.tscn` at a different file.

## Integration

- `scenes/piece.tscn` — `light_texture`/`dark_texture` exports on
  `piece.gd` select the sprite per role (game roles "red"/"black"
  map to light/dark); kings still get the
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
