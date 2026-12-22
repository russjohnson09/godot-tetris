# Free Sounds & Images

This document records the free-to-use (public domain / CC0) audio and image assets used across the repository. All listed items may be copied, modified, distributed, and used commercially without attribution.

## Format

File names follow the `<project>/assets/<type>/*.{png,wav,mp3}` convention; provenance is recorded per item as:

| File | Source URL | Author | License | Date Verified |

## Sound Sources (CC0)

### Racing (`rust/racing/app/assets/sounds/`)

| Bundled file | Freesound sound | Author | License | Verified |
|---|---|---|---|---|
| `engine_loop.mp3` | [369054 car_idle_ext_loop.wav](https://freesound.org/people/AndrewAlexander/sounds/369054/) | AndrewAlexander | CC0 1.0 | 2026-12-14 |
| `rev.mp3` | [472610 Ignition Starting and Engine Rev on a Vintage Race Car](https://freesound.org/people/timothyd4y/sounds/472610/) | timothyd4y | CC0 1.0 | 2026-12-14 |
| `skid.mp3` | [637161 auto car or van stop brake skid gravel short](https://freesound.org/people/kyles/sounds/637161/) | kyles | CC0 1.0 | 2026-12-14 |
| `horn.mp3` | [371853 J1_Car_Horn.mp3](https://freesound.org/people/Iamgiorgio/sounds/371853/) | Iamgiorgio | CC0 1.0 | 2026-12-14 |

The engine loop plays continuously while racing, pitch-shifted via rodio's `Player::set_speed` from idle (0 px/s) rising linearly to 2.50× at top speed (300 px/s), reverse clamped at 0.75×. It pauses when the race finishes and resumes on restart.

### Audio generation details

- **Finish jingles** — synthesized by the `Melody` rodio `Source` in `app/src/audio.rs`: happy ascending arpeggio (C–E–G–C) on win, sad descending phrase (A–F–D–A) on loss.
- **Rev / Skid**: C key and auto-triggers on hard braking ≥150 px/s.

## Card Assets (Klondike)

All Klondike card SVGs are CC0 public domain:

| File | Source | License |
|---|---|---|
| `10_of_Clubs.svg` | <https://upload.wikimedia.org/wikipedia/commons/5/53/10_of_Clubs.svg> | CC0 |
| ... (52 standard cards + jokers) | <https://upload.wikimedia.org/wikipedia/commons/...> | CC0 |

See `rust/klondike/docs/ASSETS_USED.MD` for the full list of individual card SVGs and alternative back faces (Back01–Back10).

## Checkers Board & Pieces

CC0 pack "Checkers (CC0)" by VerzatileDev — see
`docs/assets/used/CHECKERS_VERZATILEDEV.MD` for full provenance.

| File | Source | License |
|---|---|---|
| `godot/checkers/assets/textures/checker_board_brown.png` | <https://verzatiledev.itch.io/checkers> (`CheckerBoard_Brown_PNG_By_VerzatileDev.png`, cropped/resized) — unused alternate board | CC0 |
| `godot/checkers/assets/textures/checker_piece_light.png` | same (`Individual/Checkers_g35.png`, resized) | CC0 |
| `godot/checkers/assets/textures/checker_piece_dark.png` | same (`Individual/Checkers_g36.png`, resized) | CC0 |

### Little Chess board tiles

CC0 pack "Little Chess" by gexclash — see
`docs/assets/used/LITTLE_CHESS.MD` for full provenance. The
checkers board (`checker_board_littlechess.png`) is an 8x8
composite of these two 512px tiles, downscaled to 2048px.

| File | Source | License |
|---|---|---|
| `godot/checkers/assets/textures/checker_board_littlechess.png` | `little chess.zip` → `png/tile_{light,dark}.png` (composited 8x8, resized) | CC0 |
| `godot/checkers/assets/textures/tile_light.png` | same (`png/tile_light.png`) | CC0 |
| `godot/checkers/assets/textures/tile_dark.png` | same (`png/tile_dark.png`) | CC0 |

The pack's 12 chess piece PNGs/SVGs/spritesheet remain staged in
`local/little_chess/` for a future chess project.

### King crown

CC0 "Crown Icon" by FreeGameUI / Yu-Rin-Chi Game Studio — see
`docs/assets/used/FREEGAMEUI_CROWN.MD`.

| File | Source | License |
|---|---|---|
| `godot/checkers/assets/textures/crown_icon.svg` | <https://freegameui.net/assets/icons/ic_achievement_crown_01/> (`ic_achievement_crown_01.svg`) | CC0 |

## Public Domain Resources

Public domain assets referenced across the repo include:
- Chess set icon (`chess_set.jpg`, CC BY-SA 3.0 — Wikimedia Commons)
- Various CC0 images referenced in game READMEs (e.g., `marbles/README.MD`, `scrabble/README.MD`)
- OpenClipart playcard sets (OpenClipart category)

## Attribution Checklist (§5)

When adding new assets, verify each entry against this checklist before use:

1. Confirm source URL resolves to the original file.
2. Verify license (CC0 / public domain / MIT etc.).
3. Record author name and date verified.
4. Ensure no copyrighted material is reused without permission.

## Related Files

- `scripts/opencode-common.sh` → references `docs/OPENROUTER_SESSION_COST.MD`
- `rust/openrouter_chat/SECURITY_SUMMARY.MD` (precedent security summary)
- `build-scripts/README.MD` → mentions `../docs/REDUCE_DUPLICATE_DEPS.MD`
