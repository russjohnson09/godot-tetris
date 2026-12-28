# Card-Game Support Assets — Research

Candidate free-for-commercial-use **CC0** art and audio for the
solitaire/card front-ends: `rust/klondike`, `rust/golf`,
`rust/tripeaks`, `rust/spider_solitaire`, `rust/pyramid`,
`rust/canasta`, and `godot/board_games`. Researched 2026-12-23.

Current state: all card faces already share the adopted CC0
**54-card Wikimedia SVG set** (`godot/board_games_godot3/assets/cards/`,
rasterized at runtime with `resvg`; see
`rust/klondike/docs/ASSETS_USED.MD` and
`docs/FREE_SOUNDS_AND_IMAGES.MD`). The remaining gaps this doc
covers are: **remaining card backs** (Back09/Back10 pending download;
more variety via Sylly/BdRGames if wanted), **table/background
surfaces**, and **card audio** (deal / shuffle / place / win).

## Candidates — card backs & decks (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Cards Set — Sylly | <https://opengameart.org/content/cards-set> | CC0 | PNG + vector | Full deck with **six different back designs** — the simplest way to offer a selectable card-back option across all the solitaire games. |
| Playing Cards — Byron Knoll | <https://opengameart.org/content/playing-cards-vector-png> | CC0 | SVG vector + PNG | The classic vector deck (52 + jokers + backs); a full alternate face set if a non-Wikimedia look is ever wanted. |
| Kenney Boardgame Pack — cards | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG + spritesheets | 68 card PNGs including multiple backs and a joker; chunkier Kenney style suits `golf_kids`-adjacent aesthetics. |
| OpenClipart playing cards | <https://www.openclipart.org/detail/117451/playing-cards> | CC0 | SVG | 52-card set already indexed in `GENERAL_GAME_ASSETS.MD` as the fallback to the in-repo set. |
| Wikimedia OpenClipart card backs (Back01–Back10) | <https://commons.wikimedia.org/wiki/Category:OpenClipart_playing_card_backs> | CC0 | SVG | **Partially adopted 2026-12-24** — Back01–Back08 now live in `godot/board_games_godot3/assets/cards/` and are selectable under Klondike Settings → Card back. Back09/Back10 URLs confirmed CC0 but fetches were cut short by Wikimedia's aggressive rate limiting (see `rust/klondike/docs/ASSETS_USED.MD`). |
| SVG playing card backs — Wikimedia category | <https://commons.wikimedia.org/wiki/Category:SVG_playing_card_backs> | Mixed (per-file) | SVG | ~30 backs (`Card back NN.svg`, Atlas deck, blue/red subcategories). Only the `BackNN.svg` series shares our adopted OpenClipart set; other files need individual license checks before use. |
| Playing cards back vector svg — BdRGames | <https://opengameart.org/content/playing-cards-back-vector-svg> | CC0 | SVG + generator script | Uploaded 2025-08; vector backs plus a Python script that generates variants — good if procedurally generated backs are ever wanted. Eyeball quality before adopting. |
| OpenDecks — public domain/CC0 deck | <https://github.com/hhonbo/OpenDecks-Public-Domain-and-CC0-Playing-Cards> | CC0 / public domain | SVG + PNG | Full 54-card deck with 2 card backs (blue, red); ornate court-style faces. Backs are a different art style from the Wikimedia set. |
| Jumbo Index Playing Cards — saulspatz | <https://opengameart.org/content/jumbo-index-playing-cards> | CC0 | SVG / PNG / GIF | 4 deck variants with jumbo indexes (better for Spider's long piles) and 2 backs each. Different face style — a full-deck alternative, not just backs. |

## Candidates — table / background surfaces (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| LivePBR `card_table_felt.png` | `godot/board_games_godot3/assets/textures/card_table_felt.png` | CC0 (already in repo) | PNG | Already adopted — reusable as the shared table surface for every solitaire game; no new license work needed. |
| Poly Haven fabric/leather PBR | <https://polyhaven.com> | CC0 | Albedo/normal/roughness | Higher-res felt/leather/wood surfaces if a second table skin is wanted. |
| Wooden Board Textures — OGA | <https://opengameart.org/content/seamless-wood-textures> | CC0 | PNG | Seamless wood for table borders or a card-table frame. |

## Candidates — card audio (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Playing Card Sounds — BMacZero | <https://opengameart.org/content/playing-card-sounds> | CC0 | WAV | Small focused set: `shuffle.wav`, `shuffleandbridge.wav`, `contact1/2.wav` (place/tap), `cut.wav`. Covers the main solitaire events (deal, place, shuffle) with real-card recordings. Optional credit: Brian MacIntosh. |
| Card Game sounds — HaelDB | <https://opengameart.org/content/card-game-sounds> | CC0 | WAV (`Cardsounds.zip`) | 11 UI-flavored card sounds made for Cockatrice: game start, draw, error, hover/click, notification, play, shuffle, tap/untap, dice roll. Good fit for menu + in-game feedback. |
| Kenney Casino Audio (54 SFX) | <https://opengameart.org/content/54-casino-sound-effects-cards-dice-chips> | CC0 | WAV / OGG | Card place/slide, chip collisions, dice — the widest set; overlaps the Boardgame Pack's bonus OGGs. |
| Freesound CC0 1.0 | <https://freesound.org> | CC0 (per-sound) | WAV / MP3 | For one-off sounds (e.g., a win jingle); follow the `rust/racing` `app/assets/sounds/SOURCES.MD` recording precedent. |

## Recommendation

**Partially adopted 2026-12-24** — Back01–Back08 of the Wikimedia
OpenClipart set are in the repo and selectable in Klondike's
Settings; Back09/Back10 remain to be downloaded. Most valuable
remaining next steps, in order:

1. **BMacZero Playing Card Sounds** (CC0) — smallest, most
   targeted set for deal/place/shuffle feedback across all six
   card games.
2. **Sylly Cards Set** (CC0) — six card-back PNGs for a wider
   "choose your card back" selection if the OpenClipart backs
   aren't enough variety (Klondike's Settings picker already
   exists; just extend `CARD_BACKS`).
3. Reuse the in-repo `card_table_felt.png` anywhere a table
   surface is missing (golf, tripeaks, pyramid, canasta) before
   fetching new textures.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed; create a
`docs/assets/used/<PACK>.MD` record and update the project's
`ASSETS_USED.md`/`SOURCES.MD` manifest. Shared files should live in
`godot/board_games_godot3/assets/` alongside the existing card set rather
than being duplicated per project.
