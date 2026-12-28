# FreeGameUI Crown Icon — Used Asset

CC0 crown icon adopted as the **king overlay** for checkers pieces.

## Provenance

| | |
|---|---|
| Asset | "Crown Icon" (`ic_achievement_crown_01`, achievement category) |
| Author | Yu-Rin-Chi Game Studio / FreeGameUI (<https://freegameui.net>) |
| License | **CC0 1.0 Universal** — commercial use OK, no attribution required |
| Source URL | <https://freegameui.net/assets/icons/ic_achievement_crown_01/> |
| Direct file | `https://cdn.freegameui.net/svg/icons/achievement/ic_achievement_crown_01.svg` |
| Date verified | 2026-12-22 |

## What was adopted

| Repo file | Derived from | Notes |
|---|---|---|
| `godot/board_games_godot3/assets/textures/crown_icon.svg` | the SVG above, verbatim | White crown silhouette, 128x128 viewBox; tinted at draw time |

Mirrored into `godot/board_games_godot3/assets/textures/`.

## How it is used

`scenes/piece.gd` draws `crown_texture` centered on king pieces at
`crown_scale` (0.62) of the piece diameter, tinted `crown_color`
(gold `Color(0.95, 0.75, 0.25)`). The crown dots remain as a
fallback when no crown texture is set. See
`docs/assets/researched/KING_CROWN_SPRITES.MD` for the candidate
list this was chosen from.

## License checklist

- [x] Source URL resolves (asset page + CDN SVG)
- [x] License confirmed CC0 (site-wide CC0 statement + per-asset page)
- [x] Author recorded (Yu-Rin-Chi Game Studio / FreeGameUI)
- [x] No copyrighted material reused
- [x] Tracked in `docs/FREE_SOUNDS_AND_IMAGES.MD`
