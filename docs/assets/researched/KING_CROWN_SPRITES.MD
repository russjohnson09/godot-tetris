# King Crown Sprites — Research

Candidate free-for-commercial-use **crown overlay** sprites for
checkers kings (`godot/board_games_godot3/scenes/piece.gd`
currently draws
procedural crown dots on top of the piece texture). Researched
2026-12-22.

## Design constraint

The checkers pieces are **top-down discs**. A crown reads correctly
top-down as a ring/band with points; most crown art is drawn
front/side view, which will look like a crown floating *above* the
piece rather than sitting *on* it. Best candidates are either
explicitly top-down/icon crowns or vector art that can be
re-rendered/recolored to suit.

## Candidates

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| **Crown — Pixor** | <https://pixor.art/library/pickups/crown/> | CC0 | PNG sprite sheet (32px, 8 directions), GLB, `.blend`, SVG-ish sources | Purpose-built game crown, centered on origin, recolorable via named materials in the `.blend`. 8-direction sheet lets us pick a top-down-ish angle. Pixel-art style — may clash with the ornate VerzatileDev piece sprites; could be re-rendered larger from the `.blend`. |
| **Chess king — Pixor** | <https://pixor.art/library/toys/chess-king/> | CC0 | Same structure as above (32px 8-side sheet, GLB, `.blend`) | A full chess-king piece, not just a crown — the crown could be cropped/isolated, or used whole as a king marker. Same style caveat. |
| **Crowns — Kutejnikov** | <https://opengameart.org/content/crowns> | CC0 | PNG, 512x186, 2 versions | "Crown with jewels" from a released game; painterly style closer to the ornate piece sprites than pixel art. Front-view crown — needs a top-down treatment or small placement at the piece's top edge. |
| **Crown — Flowly** | <https://opengameart.org/content/crown> | CC0 | PNG (`fame.png`, ~1 KB) | Minimal single crown, front view. Very small file; would need upscaling. |
| **Crown Icon — FreeGameUI** | <https://freegameui.net/assets/icons/ic_achievement_crown_01/> | CC0 | **SVG + PNG**, recolorable in their editor | Vector source scales to any size and recolors cleanly — the most flexible option for matching the cream/charcoal piece palette. Front-view icon style. |
| **Gold crown — Bonsaiheldin 16x16 icons** | <https://opengameart.org/content/gold-treasure-icons-16x16> | CC0 | PNG, 16x16 pixel | Pixel crown inside a treasure-icon set; tiny, would need upscaling — weakest fit. |
| **Kenney 1-Bit crown** | <https://simplepixelart.com/art/crown-or-hat-3-1-bit-pixel-art> (source: Kenney 1-Bit Pack) | CC0 | PNG 8/16/24/32/64px + SVG + PDF | 1-bit silhouette crown; stark style, probably too minimal. |
| **Crown Jewel Tiara — FreeGameSprites** | <https://freegamesprites.com/en/assets/crown-jewel-tiara> | CC0 | PNG 256x256 | Jewel tiara, moody style — thematic mismatch for classic checkers. |
| **Candyland crown icon — daybun** | <https://daybun.com/assets/candyland.icon_crown/> | CC0 | PNG 24x24 | Cute pastel crown — but **AI-generated** (comfyui/krea2 provenance noted); also style mismatch. Listed for completeness. |

## Rejected / poor fit

- **Polyy.AI "2D Chess Sets Pack 1"** (<https://polyyai.itch.io/2d-chess-sets-pack-1>, CC0) — has proper king pieces with crown detailing, but they are 3D-rendered at ~25° elevation in four themes (Bauhaus/Art Deco/Sci-fi/Egyptian) and the pack is AI-generated. Wrong perspective and style for the top-down ornate checkers look.
- **Cburnett chess pieces** — see `CHESS_ASSETS.MD`: not CC0 (GFDL/BSD/GPL).

## Recommendation

**Adopted (2026-12-22): FreeGameUI Crown Icon (SVG)** — see
`docs/assets/used/FREEGAMEUI_CROWN.MD`. Wired into
`scenes/piece.gd` as `crown_texture` (gold tint, crown dots kept as
fallback).

## Next step

Download the chosen file(s) (itch.io/OpenGameArt may need a manual
fetch; FreeGameUI and Pixor appear directly downloadable), drop in
`local/`, and record adoption under `docs/assets/used/` per the
license checklist in `docs/FREE_SOUNDS_AND_IMAGES.MD`.
