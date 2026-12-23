# Assets Used

All artwork comes from ansimuz's "Mega Bot" pack (CC0) except
`tiles.png`, which is generated. Full provenance:
`docs/assets/used/MEGABOT_ANSIMUZ.MD`; license text:
`ASSET_LICENSE.txt`.

## Player (`player/`)

| File | Used by | Notes |
|---|---|---|
| `idle.png` | `scripts/player.gd` (`TEX_IDLE`) | standing frame |
| `jump.png` | `scripts/player.gd` (`TEX_JUMP`) | airborne frame |
| `run1.png`–`run4.png` | `scripts/player.gd` (`TEX_RUN`) | 4-frame run cycle, ~9 fps |
| `shoot.png` | `scripts/player.gd` (`TEX_SHOOT`) | fired-shot pose |
| `player-shoot1.png`–`player-shoot2/3/4.png` | `scripts/player.gd` (`TEX_CHARGE`) | charge levels 0–3 while holding shoot |

## Enemies (`enemy/`)

| File | Used by | Notes |
|---|---|---|
| `enemy1.png` | `scripts/enemy.gd` (`TEX[0]`) | kind 1: slower, 2 HP |
| `enemy2.png` | `scripts/enemy.gd` (`TEX[1]`) | kind 2: faster, 1 HP |
| `enemy3.png` | `scripts/enemy.gd` (`TEX[2]`) | kind 3: flyer drone, 1 HP — **generated** by `gen_assets.rs` |
| `enemy4.png` | `scripts/enemy.gd` (`TEX[3]`) | kind 4: hopper, 2 HP — **generated** by `gen_assets.rs` |

## Effects

| File | Used by | Notes |
|---|---|---|
| `explosion/explosion1.png`–`explosion3.png` | `scripts/explosion.gd` | 3-frame enemy death animation |
| `shot.png` | `scripts/bullet.gd` (`TEX_SHOT`) | player bullet; scaled up per charge level |

## Environment

| File | Used by | Notes |
|---|---|---|
| `bg.png` | `scripts/bg.gd` | 64×112 purple city strip, tiled across level width on a `Parallax2D` (0.6× scroll). Black sky pixels repainted dark indigo. |
| `tiles.png` | `scripts/level.gd` | **Generated** by `rust/platformer/platformer_core/src/bin/gen_assets.rs` — 5 tiles (dirt A/B, grass A/B, stone) in the pack's palette. The pack's own `megabot_tileset.png` autotile layout was too ambiguous to decode, so it is kept only as reference (unused). |

The moving platform (`scripts/moving_platform.gd`) draws its metal
slab procedurally in `_draw()`, like `goal.gd` — no image asset.

## Other

| File | Notes |
|---|---|---|
| `ASSET_LICENSE.txt` | Verbatim CC0 license text from the pack |
| `megabot_tileset.png` | Pack tileset, unused (see above) |
