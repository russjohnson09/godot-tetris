# General CC0 Game Assets — Research

A curated list of free‑for‑commercial‑use (CC0 / public domain) asset collections that may be useful for any of the Rust or Godot projects in this monorepo. All listed items may be copied, modified, distributed, and used commercially without attribution.

## Kenney Asset Packs (All CC0)

| Pack | Source | Format | Likely Useful Projects |
|---|---|---|---|
| **Boardgame Pack** | <https://kenney.nl/assets/boardgame-pack> | PNG + SVG + spritesheets | `golf`, `golf_kids`, `tripeaks`, `spider_solitaire`, `mancala`, `scrabble`, `canasta`, `tower_of_hanoi`, `wine_glasses`, `peggle`, `chinese_checkers` — tokens, cards, dice, borders, panels, buttons |
| **Board Game Icons** | <https://kenney-assets.itch.io/board-game-icons> | PNG + SVG | `math_quiz` (already researched), `tetri*s*, `othello`, `golf`, `peggle` — number/operator icons, button backgrounds |
| **UI Pack** | <https://kenney.nl/assets/ui-pack> | PNG + Atlas + spritesheet | `math_quiz` (already researched), `golf`, `tripeaks`, `spider_solitaire`, `wine_glasses`, `peggle` — buttons, sliders, panels, HUD elements |
| **Puzzle Pack** | <https://kenney.nl/assets/puzzle-pack> | PNG + SVG | `tetris`, `tripeaks`, `spider_solitaire` — tetrominoes, puzzle pieces, board tiles |
| **Physics Assets** | <https://kenney.nl/assets/physics-assets> | PNG + WAV | `peggle`, `wine_glasses`, `racing` — pegs, ball sprites, sound effects |
| **Game Icons** | <https://kenney-assets.itch.io/game-icons> | PNG + SVG | General UI: play/pause, restart, menu, settings |
| **Particle Pack** | <https://kenney.nl/assets/particle-pack> | PNG + PSD | `peggle`, `wine_glasses` — sparks, smoke, fire effects |
| **Casino Audio** | <https://kenney.nl/assets/casino-audio> | WAV | `math_quiz` (already researched via Freesound precedent), `peggle`, `wine_glasses` — card place, chip sounds, jingles |
| **Cartoon Android** | <https://kenney.nl/assets/cartoon-android> | PNG + SVG | `golf_kids` — kid-friendly characters |
| **Christmas Pack** | <https://kenney.nl/assets/christmas-pack> | PNG + SVG | Seasonal overlays (optional) |

## OpenGameArt CC0 Collections (Curated)

| Collection | Source | Format | Notes |
|---|---|---|---|
| **2D Platformer Assets** | <https://opengameart.org/content/2d-platformer-tileset> | PNG + Tiled | Tilemaps for platformers; usable as board backgrounds |
| **Checker / Chess Pieces** | <https://opengameart.org/content/simple-checker-pieces> | `.blend` (3D PNGs) | 3D-rendered pieces; adaptable to 2D via orthographic renders |
| **Colorful Chess Pieces** | <https://opengameart.org/content/colorful-chess-pieces> | PNG | Sovereign‑Chess‑coloured variants; usable as checkers/othello pieces |
| **Wooden Board Textures** | <https://opengameart.org/content/seamless-wood-textures> | PNG | Board backgrounds for chess, checkers, Mancala, Scrabble |
| **Pixel Art Game Assets** | <https://opengameart.org/content/pixel-art-assets-pack> | PNG | 16×16 / 32×32 pixel art; good for `golf`, `peggle`, `wine_glasses` |
| **Playing Card SVGs (OpenClipart)** | <https://www.openclipart.org/detail/117451/playing-cards> | SVG | 52-card CC0 set; fallback to the shared repo `assets/cards/` set |
| **Background Textures (OpenClipart)** | <https://www.openclipart.org/browse/category/backgrounds> | PNG | General purpose backgrounds |

## Wikimedia Commons CC0 / Public Domain

| Resource | Source | Format | Notes |
|---|---|---|---|
| **54 Card SVGs (standard deck)** | <https://upload.wikimedia.org/wikipedia/commons/5/53/10_of_Clubs.svg> | SVG | Already adopted in `rust/klondike` / `godot/board_games` |
| **Chess Diagrams / Icons** | <https://commons.wikimedia.org/wiki/Category:Chess_variations> | SVG / PNG | Public domain diagrams; can adapt piece designs |
| **Mancala Boards / Stones** | <https://commons.wikimedia.org/wiki/Category:Mancala> | PNG / SVG | Traditional board illustrations |
| **Tetromino Shapes** | <https://commons.wikimedia.org/wiki/Category:Tetris> | PNG / SVG | Tetris piece silhouettes |

## Poly Haven (CC0 PBR Textures & HDRIs)

| Pack | Format | Use Cases |
|---|---|---|
| **Wood / Stone / Fabric PBR** | Albedo, Normal, Roughness maps | Board backgrounds, piece textures, UI panels (high‑res, seamless) |
| **HDR Environment Maps** | HDRi | Reflection‑rich backgrounds for `peggle`, `wine_glasses`, 3D‑oriented front‑ends |

## FreeGameUI (CC0 Icons & Overlays)

| Asset | Source | Format | Notes |
|---|---|---|---|
| **Crown Icon** | <https://freegameui.net/assets/icons/ic_achievement_crown_01/> | SVG + PNG | Recolorable vector; already adopted in `godot/checkers` |
| **Achievement Medals** | <https://freegameui.net> | PNG / SVG | Generic medals, ribbons for score milestones |
| **UI Button Set** | <https://freegameui.net> | PNG / SVG | Butmenus, toggles, sliders |

## Audio: Freesound CC0 1.0

| Pack | Source | Format | Precedent in repo |
|---|---|---|---|
| **Engine / Rev / Skid / Horn loops** | See `rust/racing/app/assets/sounds/SOURCES.MD` | MP3 / WAV | Racing project rodio‑driven playback |
| **Click / Ding / Buzz feedback** | <https://freesound.org> | WAV | Usable by any ggez / Godot app via rodio or `AudioStreamPlayer` |
| **Ambient / UI sounds** | <https://freesound.org> | MP3 / WAV | Game‑over, win jingles, menu clicks |

## License Checklist (per `docs/FREE_SOUNDS_AND_IMAGES.MD` §5)

When adopting any asset from this list:

1. **Confirm source URL resolves** to the original file on the host site.
2. **Verify license** (CC0 / public domain / CC0‑1.0 — no attribution required).
3. **Record author name and date verified** in the project's adoption record.
4. **Ensure no copyrighted material** is reused without permission (avoid AI‑generated packs without verification).
5. **If redistribution** is intended, double‑check the license: most Kenney and OpenClipart CC0 assets permit it; itch.io "free" downloads may include a checkout wall but the assets themselves are CC0.

## Recommendation

These collections provide a ready‑made visual and audio toolkit for adding polish to any Rust ggez or Godot 4 project without introducing non‑CC0 dependencies. The most immediately useful starting points are:

- **Kenney Boardgame Pack** — generic game furniture usable across `golf`, `tripeaks`, `spider_solitaire`, `mancala`, `scrabble`, `canasta`, `tower_of_hanoi`, `wine_glasses`, `peggle`, `chinese_checkers`.
- **Kenney UI Pack** — clean UI buttons/panels for `math_quiz`, `golf`, `tripeaks`, `spider_solitaire`, `wine_glasses`, `peggle`.
- **Freesound CC0 loops** — sound‑effect feedback matching the existing racing audio precedent.
- **Wikimedia card SVGs** — if a new card‑based project needs a shared SVG set, the repo already carries the canonical 52‑card + 4‑back set.
- **LivePBR `card_table_felt.png`** — CC0 board felt already in‑repo, reusable as a background for Mancala, TriPeaks, Spider, or any tabletop‑style game.

When an asset is actually adopted, create a `docs/assets/used/<name>.MD` record and update `docs/FREE_SOUNDS_AND_IMAGES.MD` with the source URL, author, and verification date, following the format of existing used‑asset files (e.g., `CHECKERS_VERZATILEDEV.MD`, `LITTLE_CHESS.MD`, `FREEGAMEUI_CROWN.MD`).
