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

### Board Games (`godot/board_games/assets/audio/`)

Card-drop foley from Kenney "Casino Audio" (CC0), transcoded
OGG → WAV — see `docs/assets/used/KENNEY_CASINO_AUDIO.MD` for
full provenance and `godot/board_games/assets/audio/README.md`
for the per-project manifest.

| Bundled file | Source | Author | License | Verified |
|---|---|---|---|---|
| `card-place-1.wav` … `card-place-4.wav` | [Kenney Casino Audio](https://kenney.nl/assets/casino-audio) (`Audio/card-place-*.ogg`, transcoded) | Kenney | CC0 1.0 | 2025-12-19 |

The checkers knocks (`checkers-step.wav`,
`checkers-capture.wav`, `checkers-crown.wav`) are generated
in-repo by `godot/board_games/tools/generate_checkers_sounds.gd`
— not an external asset.

## Card Assets (Klondike)

All Klondike card SVGs are CC0 public domain:

| File | Source | License |
|---|---|---|
| `10_of_Clubs.svg` | <https://upload.wikimedia.org/wikipedia/commons/5/53/10_of_Clubs.svg> | CC0 |
| ... (52 standard cards + jokers) | <https://upload.wikimedia.org/wikipedia/commons/...> | CC0 |

See `rust/klondike/docs/ASSETS_USED.MD` for the full list of individual card SVGs and card backs (Back01–Back08 adopted; Back09–Back10 available upstream).

### TriPeaks Pi proof-of-concept copies

`godot/tripeaks_godot3/assets/` and `godot/tripeaks_godot4/assets/` contain
standalone-project copies of the same CC0 card SVGs, Kenney card-placement
WAVs, and LivePBR table felt. The felt copy is reduced to 512×512 for the
Pi-oriented A/B renderer comparison; no upstream asset or license changed.
Per-project usage is itemized in `godot/tripeaks_godot4/assets/ASSETS_USED.md`.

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
| `godot/board_games/assets/textures/chess/{white,black}_{king,queen,rook,bishop,knight,pawn}.png` | same (`png/<color>_<piece>.png`, 512px, unmodified) — adopted for the board_games Chess game | CC0 |

The pack's SVG sources and spritesheet remain staged in
`local/little_chess/`; `board.png` (the pack's own board render)
was not adopted — the Chess game reuses the `checker_board_littlechess.png`
8x8 composite as its board texture.

### King crown

CC0 "Crown Icon" by FreeGameUI / Yu-Rin-Chi Game Studio — see
`docs/assets/used/FREEGAMEUI_CROWN.MD`.

| File | Source | License |
|---|---|---|
| `godot/checkers/assets/textures/crown_icon.svg` | <https://freegameui.net/assets/icons/ic_achievement_crown_01/> (`ic_achievement_crown_01.svg`) | CC0 |

## Platformer (Mega Bot)

CC0 pack "Mega Bot" by ansimuz — see
`docs/assets/used/MEGABOT_ANSIMUZ.MD` for full provenance. Per-file
usage is itemized in `godot/platformer/assets/ASSETS_USED.md`.

| File | Source | License |
|---|---|---|
| `godot/platformer/assets/player/*.png` (10 files) | <https://ansimuz.itch.io/mega-bot> (`megabot assets files.zip`) | CC0 |
| `godot/platformer/assets/enemy/enemy{1,2}.png` | same | CC0 |
| `godot/platformer/assets/explosion/explosion{1,2,3}.png` | same | CC0 |
| `godot/platformer/assets/shot.png` | same | CC0 |
| `godot/platformer/assets/bg.png` | same (black pixels repainted dark indigo) | CC0 |
| `godot/platformer/assets/megabot_tileset.png` | same — unused, kept as reference | CC0 |
| `godot/platformer/assets/tiles.png` | generated by `platformer_core`'s `gen_assets` bin — not external | — |

## GitHub App Avatars

CC0 robot illustrations from OpenClipart — see
`docs/assets/used/OPENCLIPART_CARTOON_ROBOT.MD` and
`docs/assets/used/OPENCLIPART_ANGRY_ROBOT.MD` for full provenance.
Used as avatars for the repo's automation GitHub Apps; not consumed
by any game project.

| File | Source | License |
|---|---|---|
| `assets/github-app-avatar-russjohnson-devin-bot.png` | <https://openclipart.org/detail/170101/cartoon-robot> "Cartoon Robot" by Sirrob01 (via <https://commons.wikimedia.org/wiki/File:Cartoon_Robot.svg>, center-cropped/resized to 512×512) — avatar for `russjohnson-devin-bot` | CC0 |
| `assets/github-app-avatar-russjohnson-devin-bot-reviewer.png` | <https://openclipart.org/detail/349449/angry-robot> "Angry Robot" by BA (SVG rasterized to 512×512 PNG) — avatar for `russjohnson-devin-bot-reviewer` | CC0 |

## Letterform SVGs

Serif letter outlines derived from IBM Plex Serif — see
`docs/assets/used/IBMPLEX_SERIF.MD` for full provenance.

| File | Source | License |
|---|---|---|
| `docs/github/assets/letters/letter_B.svg` | IBM Plex Serif Regular glyph outline, extracted via fontTools | SIL OFL 1.1 |
| `docs/github/assets/letters/letter_R.svg` | IBM Plex Serif Regular glyph outline, extracted via fontTools | SIL OFL 1.1 |
| `docs/github/assets/letters/letter_B.png` | Raster render of `letter_B.svg` | SIL OFL 1.1 |
| `docs/github/assets/letters/letter_R.png` | Raster render of `letter_R.svg` | SIL OFL 1.1 |

## Fonts

UI fonts adopted from the official
[google/fonts](https://github.com/google/fonts) repository — all
**SIL Open Font License 1.1**, free for commercial use with the OFL
text shipped beside each copy. Lato provenance:
`docs/assets/used/LATO_TYPOLAND.MD`; per-project manifests:
`godot/board_games/assets/fonts/README.md`,
`godot/launcher_godot3/assets/fonts/README.md`.

| File | Source | License |
|---|---|---|
| `godot/board_games/assets/fonts/Lato-{Regular,Bold}.ttf` | `ofl/lato/` in google/fonts (tyPoland / Łukasz Dziedzic) | SIL OFL 1.1 |
| `godot/launcher_godot3/assets/fonts/Lato-{Regular,Bold}.ttf` | byte-identical copies of the board_games files | SIL OFL 1.1 |
| `godot/board_games/assets/fonts/Cardo-{Regular,Bold}.ttf` | `ofl/cardo/` in google/fonts (David J. Perry) | SIL OFL 1.1 |
| `godot/board_games/assets/fonts/IM_Fell_English{,_Italic}.ttf` | `ofl/imfellenglish/` in google/fonts (Igino Marini) | SIL OFL 1.1 |
| `godot/board_games/assets/fonts/MedievalSharp.ttf` | `ofl/medievalsharp/` in google/fonts (Typetalk / James Grieshaber) | SIL OFL 1.1 |
| `godot/board_games/assets/fonts/PirataOne-Regular.ttf` | `ofl/pirataone/` in google/fonts (Nicole Fally) | SIL OFL 1.1 |

## Board Game UI Examples

Reference screenshots of existing board-game software live in
`docs/game_docs/existing_examples/` (visual inspiration for drawio
mockups only — not shipped in games). Provenance:
`docs/assets/used/BOARD_GAME_UI_EXAMPLES.MD`; per-file sources:
`docs/game_docs/existing_examples/SOURCES.MD`.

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
