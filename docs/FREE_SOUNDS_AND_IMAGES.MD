# Free-to-Use Sounds and Images for the Existing Projects

Links-only catalogue of free-to-use (public domain, CC0, CC-BY,
CC-BY-SA, and site free licences) **images and sounds**, ordered by
usefulness for the games and experiments already in this repo.

- **Links-only, with one adopted exception.** This catalogue was
  written without downloading anything; since then exactly one
  entry has been adopted into a project — the Freesound 369054
  engine loop bundled in `rust/racing` (§2.1). Everything else
  remains a link to follow later.
- Licences are per-file / per-pack even inside one site — always
  re-check the licence on the asset's own page before using it, and
  record what you adopt (see [Adoption checklist](#5-adoption-checklist)).
- For the full Creative Commons licence comparison (what is usable
  commercially, attribution/share-alike/NC caveats) see the companion
  doc [PUBLIC_DOMAIN_RESOURCES.MD](PUBLIC_DOMAIN_RESOURCES.MD).
- Link liveness was spot-checked on 2026-12-12. A few sites (Kenney,
  Pixabay, Pexels) return HTTP 403 to simple bot `curl` probes while
  loading fine in a browser / via fetch — a 403 from a script does not
  mean the link is dead.

## 0. Priority summary — where the payoff is

Most of this repo's ggez apps deliberately avoid image assets today:
pieces are coloured discs, cards are SVGs, and sounds are synthesized
in memory (`sound.rs` in the checkers-derived apps). That is a
strength (nothing to vendor, nothing to license), so images/sounds
should only displace the procedural art where they clearly win:

| Priority | Project(s) | Gap today | First place to look |
|----------|-----------|-----------|---------------------|
| P0 | `rust/chess` | Pieces are lettered discs (`P/N/B/R/Q/K`) — the weakest-looking board in the repo | Wikimedia SVG chess sets (§1.1), Kenney Board Game Pack (§1.2) |
| P0 | `rust/checkers`, `rust/chinese_checkers` | Discs/marbles are serviceable but flat; crowning in checkers is text-only | Wikimedia draughts photos for reference, Kenney/OGA token sprites (§1.2) |
| P1 | `rust/klondike`, `rust/pyramid`, `rust/golf`, `rust/tripeaks` | Card fronts are done (shared SVGs); backs and table felt are plain colours | Kenney Playing Cards Pack, Wikimedia playing-card backs (§1.3) |
| P1 | `rust/scrabble`, `rust/mancala` | Tiles/seeds are flat shapes on flat colours; a wood texture would sell both boards | Photo textures: Pixabay/Pexels/Wikimedia (§1.4, §1.5) |
| P1 | All board apps | Step/capture knocks are synthesized; recorded wood/stone/card foley would sound richer | Kenney Interface/Impact/Casino audio (§2) |
| P2 | `rust/othello`, `godot_othello/` | Already has custom board/piece sprites — only disc-flip foley and wood grain are missing | Kenney Impact Sounds, texture libraries (§1.6) |
| P2 | All apps (menus) | No icons; menu text is plain | Kenney Board Game Icons, UI packs (§1.7) |
| P3 | `rust/tetris`, `godot-tetris/` | Procedural blocks are ideal — sprites would risk misalignment | Leave procedural; only background photos for menus (§1.8) |

## 1. Images, by project

### 1.1 Chess — `rust/chess` (replaces letter discs)

What is needed: 12 transparent-background piece images (pawn, knight,
bishop, rook, queen, king × white/black), ideally SVG or large PNG so
they scale to the 64px cells without blur.

- **Wikimedia Commons — SVG chess pieces** (the Wikipedia/Lichess-style
  sets live here; licences vary per set — the well-known *cburnett*
  set is GFDL/BSD-licensed, others are CC-BY/CC-BY-SA/PD — check the
  file page):
  - https://commons.wikimedia.org/wiki/Category:SVG_chess_pieces
  - https://commons.wikimedia.org/wiki/Category:Standard_chess_tiles
  - https://commons.wikimedia.org/wiki/Category:Chess_pieces
- **Wikimedia Commons media search** (filter by licence on the file
  page): https://commons.wikimedia.org/w/index.php?search=chess+pieces+svg&title=Special:MediaSearch&type=image
- **Kenney — Board Game Pack** (CC0, 490 assets tagged
  boardgame/dice/cards; includes board-game pieces/tokens — confirm
  the exact chess-like pieces in the preview before planning around
  them): https://kenney.nl/assets/boardgame-pack
- **OpenGameArt** — search *chess pieces* / *chess set*, filter to
  CC0/CC-BY: https://opengameart.org (use “2D Art” + licence filter;
  there are CC0 chess sprite sets, but each upload is licensed
  individually)
- **Fallback without sprites — Unicode chess glyphs in a font:**
  ♔♕♖♗♘♙ / ♚♛♜♝♞♟ via *Noto Sans Symbols 2* (SIL OFL, free for
  commercial use): https://fonts.google.com/noto/specimen/Noto+Sans+Symbols+2
  This avoids 12 image files entirely and tints with text colour,
  at the cost of font-dependent glyph shapes.
- Photos of real Staunton sets (README hero images, not in-game
  sprites): https://commons.wikimedia.org/wiki/Category:Chess_sets

### 1.2 Checkers & Chinese Checkers — `rust/checkers`, `rust/chinese_checkers`

What is needed: two-colour men + a crowned variant (checkers), and
six easily-tinted marbles/tokens (Chinese checkers, 2–6 players).
Tintability matters more than realism here — a grayscale sprite that
ggez can tint per-player beats six pre-coloured images.

- **Wikimedia Commons — draughts**: photos for reference/inspiration
  (not transparent sprites):
  https://commons.wikimedia.org/wiki/Category:Draughts
- **Kenney — Board Games series** (all CC0): tokens, discs and tiles
  in the Board Game Pack, plus icons:
  - https://kenney.nl/assets/series:Board%20Games
  - https://kenney.nl/assets/boardgame-pack
  - https://kenney.nl/assets/board-game-icons
- **OpenGameArt** — search *checkers*, *draughts*, *game tokens*,
  *marble* with CC0/CC-BY filters: https://opengameart.org
- **itch.io free CC0 assets** — tag page, then search *board game* /
  *tokens*: https://itch.io/game-assets/free/tag-cc0
- Chinese checkers boards/marbles (photos, for a possible photo-texture
  board background):
  https://commons.wikimedia.org/w/index.php?search=chinese+checkers+board&title=Special:MediaSearch&type=image

### 1.3 Card games — `rust/klondike`, `rust/pyramid`, `rust/golf`, `rust/tripeaks`

Card **fronts** are already solved (52 shared SVGs in
`rust/klondike/assets/cards/`, with alternative backs/fronts already
surveyed in `rust/klondike/docs/ASSETS_USED.MD`). Remaining wins:
extra deck backs, a felt/table background, and shuffle/flip sounds
(§2).

- **Kenney — Playing Cards Pack** (CC0):
  https://kenney.nl/assets/playing-cards-pack
- **Wikimedia Commons — playing cards & backs** (PD/CC per file;
  historic decks are mostly public domain):
  - https://commons.wikimedia.org/wiki/Category:Playing_cards
  - Search (backs/patterns): https://commons.wikimedia.org/w/index.php?search=playing+card+back+design&title=Special:MediaSearch&type=image
- **OpenGameArt** — search *playing cards* / *card deck*, CC0/CC-BY
  only: https://opengameart.org
- Felt/wood table backgrounds (photos): Pixabay and Pexels (free
  licence, see §3):
  - https://pixabay.com/images/search/felt%20texture/
  - https://www.pexels.com/search/felt%20texture/
  - Wikimedia: https://commons.wikimedia.org/w/index.php?search=felt+texture&title=Special:MediaSearch&type=image

### 1.4 Scrabble — `rust/scrabble`

What is needed (in order): a light wood texture for the board/tiles,
a darker wood for the rack, and recorded tile-click foley (§2). A
26-letter image set is **not** recommended — the current font-drawn
letters are crisper at any window size and avoid a licensing
question per glyph.

- Wood textures (photos, seamless-ish crops work best):
  - Pixabay: https://pixabay.com/images/search/wood%20texture/
  - Pexels: https://www.pexels.com/search/wood%20texture/
  - Wikimedia: https://commons.wikimedia.org/w/index.php?search=wood+texture&title=Special:MediaSearch&type=image
- Scrabble boards/tiles for reference photos:
  https://commons.wikimedia.org/wiki/Category:Scrabble

### 1.5 Mancala — `rust/mancala`

What is needed: wooden board texture (as §1.4), pebble/seed sprites
or photos, and optionally a hand sprite to replace the drawn sowing
hand. Real recorded seed-drop foley would also improve on the
synthesized clack (§2).

- **Wikimedia Commons — mancala** (boards and stones, mostly photos):
  https://commons.wikimedia.org/wiki/Category:Mancala
- **Kenney — Board Game Pack** (CC0 tokens/stones):
  https://kenney.nl/assets/boardgame-pack
- Pebble/stone cut-outs: search *pebbles isolated* on Pixabay/Pexels
  (photos, §3) or *stones* sprites on OpenGameArt filtered to CC0:
  https://pixabay.com/images/search/pebbles/
- Wood textures: as in §1.4.

### 1.6 Othello — `rust/othello`, `godot_othello/`

Already sprite-based (`rust/othello/assets/`), so this is polish
only: wood-grain board texture (§1.4 sources) and a recorded
disc-flip sound (§2). No new piece art needed.

### 1.7 Shared UI: icons, buttons, fonts (all apps)

- **Kenney — Board Game Icons** (CC0) — dice, pawns, crowns, arrows
  for menus/HUDs: https://kenney.nl/assets/board-game-icons
- **Kenney — Board Game Info** (CC0) — board-game UI frames/labels:
  https://kenney.nl/assets/board-game-info
- **Kenney UI category** (CC0 button/panel packs):
  https://kenney.nl/assets/tag:interface
- **OpenGameArt** — *UI* / *icons* with CC0/CC-BY filter:
  https://opengameart.org
- **Fonts** (SIL OFL — free commercially, embeddable): Google Fonts
  https://fonts.google.com — useful display faces for title screens
  without touching gameplay rendering. (The apps currently use the
  ggez built-in font; chess glyphs would need a symbol font, §1.1.)

### 1.8 Tetris — `rust/tetris`, `godot-tetris/`, `rust/tetromino_sheet/`

Lowest priority: procedural blocks align perfectly with the grid and
the existing sprite sheet in `rust/tetromino_sheet/`. The only
sensible image additions are menu/background photos (Pixabay/Pexels,
§3) — and even those compete with the CRT/TV-static shader projects
(`rust/crt_warp_shader`, `rust/tv_static_shader`), which are the more
interesting direction for backgrounds.

## 2. Sounds, by need

Current state: the board apps use two synthesized knocks
(step/capture) from `sound.rs` (copied from checkers into chess,
Chinese checkers, and scrabble); mancala synthesizes a seed clack;
klondike already had its win jingle reworked. Recorded foley is the
main upgrade path — no app *needs* it to function.

| Need | Projects | First place to look |
|------|----------|---------------------|
| UI click / hover / error / toggle | all ggez apps | Kenney **Interface Sounds** (CC0, 100 assets) |
| Wooden piece move / capture knock | chess, checkers, Chinese checkers, scrabble, mancala seeds | Kenney **Impact Sounds** (CC0, 130 assets); Freesound search *wooden block drop*, *board game piece* |
| Card flip / shuffle / deal | klondike, pyramid, golf, tripeaks | Kenney **Casino Audio** (CC0); Freesound search *card shuffle*, *card flip* |
| Disc/stone placement | othello, mancala | Kenney Impact Sounds; Freesound search *pebble drop*, *tile click* |
| Win / lose / draw jingles | all apps | Freesound search *win jingle* (CC0 filter); short public-domain classical excerpts from Musopen |
| Ambient/menu music loops | all apps (optional) | Musopen (PD recordings), Incompetech (CC-BY), Free Music Archive (CC filter) |
| Engine loop, pitch-shifted with speed | `rust/racing` (**adopted** — Freesound 369054, §2.1) | Freesound CC0 car-engine search (see `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD`) |

Sources:

- **Kenney — Audio** (all CC0; browse by pack):
  https://kenney.nl/assets/category:Audio
  - Interface Sounds: https://kenney.nl/assets/interface-sounds
  - Impact Sounds: https://kenney.nl/assets/impact-sounds
  - Casino Audio (cards/chips): https://kenney.nl/assets/casino-audio
- **Freesound** — huge foley database; **always check the per-sound
  licence** (site mixes CC0, CC-BY, and CC-BY-NC — filter to CC0/CC-BY
  in the UI; some uploaders mis-tag):
  - https://freesound.org/
  - Searches: https://freesound.org/search/?q=card+shuffle ·
    https://freesound.org/search/?q=board+game+piece ·
    https://freesound.org/search/?q=wooden+knock ·
    https://freesound.org/search/?q=pebble+drop
- **OpenGameArt audio** — search *ui click*, *card*, *board game*
  with CC0/CC-BY filters: https://opengameart.org
- **Musopen** — public-domain classical recordings & sheet music;
  recording licences are stated per track (prefer CC0/PD ones for
  loops/jingles): https://musopen.org
- **Free Music Archive** — filter by Creative Commons licence on the
  site: https://freemusicarchive.org
- **Incompetech (Kevin MacLeod)** — royalty-free loops, CC-BY
  (attribution in credits): https://incompetech.com/music/royalty-free/
- **Wikimedia Commons audio** (PD/CC per file):
  https://commons.wikimedia.org/wiki/Category:Audio
- **Pixabay sound effects** (Pixabay Content License — see §3):
  https://pixabay.com/sound-effects/

### 2.1 Adopted soundbank entry — Freesound 369054 (engine loop)

The one catalogue entry adopted into a project so far, recorded per
the §5 checklist:

| Field | Record |
|-------|--------|
| Bundled file | `rust/racing/app/assets/sounds/engine_loop.mp3` (Freesound preview transcode — original-resolution downloads need a free Freesound account) |
| Author | AndrewAlexander |
| Source URL | https://freesound.org/people/AndrewAlexander/sounds/369054/ |
| Licence | **CC0 1.0** — <http://creativecommons.org/publicdomain/zero/1.0/> (no attribution required; recorded anyway) |
| Date verified / adopted | 2026-12-14 (licence badge re-checked on the sound page) |

Sound details from the page: `car_idle_ext_loop.wav` — “Honda CRV,
idle engine noise from exterior. Can be looped. Recorded with a
Zoom H2n.” WAV, 4.344 s, 44.1 kHz, 16-bit, stereo, 753.8 KB; from
the pack “Car sounds (driving, stopping, reversing, etc)”.

**Attribution text** (voluntary under CC0, for credits screens):
`car_idle_ext_loop.wav by AndrewAlexander — Freesound 369054, CC0.`

**Pitch-shifting for increasing speed:** the loop is recorded at
idle, so playback rate 1.0× is idle. `rust/racing` resamples it with
rodio's `Player::set_speed` on a linear speed map — 0 px/s → 1.00×,
60 → 1.30×, 150 (half top speed) → 1.75×, 300 (top speed) → 2.50×,
reverse clamped at 0.75× — implemented and unit-tested in
`rust/racing/app/src/audio.rs` (`engine_rate_for_speed`). Worked
examples, the mapping formula, and caveats (cap ≈2.5× on this
recording) are in `docs/PUBLIC_DOMAIN_CAR_SOUNDS.MD`
(“Pitch-shifting the idle loop with speed”). The same file's
provenance table lives next to the clip in
`rust/racing/app/assets/sounds/SOURCES.MD`.

## 3. General repositories (quick reference)

| Site | Images | Sounds | Licence shape | Notes |
|------|--------|--------|---------------|-------|
| Kenney.nl | ✅ packs | ✅ packs | **CC0** everything | First stop for games; no attribution |
| OpenGameArt.org | ✅ | ✅ | CC0/CC-BY/CC-BY-SA/OGA-BY mixed | Filter by licence; per-file check |
| Wikimedia Commons | ✅✅ | ✅ | PD/CC-BY/CC-BY-SA per file | Best for chess sets, card decks, photos |
| itch.io (free) | ✅ | ✅ | Per item (CC0 tag exists) | https://itch.io/game-assets/free/tag-cc0 |
| Freesound.org | — | ✅✅ | CC0/CC-BY/NC mixed | Filter NC out; verify per sound |
| Musopen.org | — | ✅ music | PD/CC0 per recording | Classical loops & jingles |
| Free Music Archive | — | ✅ music | CC per track | Filter on-site |
| Incompetech | — | ✅ music | CC-BY | Attribution required |
| Pixabay | ✅ photos/textures | ✅ | Pixabay Content License (custom) | Free incl. commercial; no unaltered resale, no trademark use |
| Pexels | ✅ photos/textures | — | Pexels License (custom) | Similar to Pixabay; check per-use rules |
| Unsplash | ✅ photos | — | Unsplash License (custom) | Similar; photos only, no sprites |
| Google Fonts | fonts | — | SIL OFL | Embeddable; see §1.7 |

Pixabay/Pexels/Unsplash licences are *custom* free licences, not
Creative Commons — fine for backgrounds/textures in a free or
commercial game, but read the terms (e.g. no selling the unaltered
photo, no implying endorsement) before shipping.

## 4. Licence quick notes

(Summary only — full table and commercial-use analysis:
[PUBLIC_DOMAIN_RESOURCES.MD](PUBLIC_DOMAIN_RESOURCES.MD) §5.)

- **CC0 / public domain** — use anywhere, no attribution. Preferred.
- **CC-BY** — usable commercially; attribution required (keep the
  record in §5).
- **CC-BY-SA** — share-alike: derivatives must carry the same licence;
  think before using on game art that you may relicense.
- **NC variants (CC-BY-NC etc.)** — non-commercial only; avoid unless
  the project is definitively non-commercial.
- **Site licences (Pixabay/Pexels/Unsplash)** — free incl. commercial,
  with their own restrictions (above).
- Trademarks/logos depicted in an otherwise-free asset are **not**
  covered by the asset's copyright licence.

## 5. Adoption checklist

When (not in this task) an asset is actually adopted into a project:

1. Open the asset page; copy its exact licence + author + source URL.
2. Append a row to that project's asset log — following the existing
   precedent in `rust/klondike/docs/ASSETS_USED.MD` — e.g.:
   `file | author | source URL | licence | date adopted`.
3. Prefer formats the engine consumes directly (PNG with alpha for
   sprites; SVG only if the front-end rasterizes it — current ggez
   apps load PNGs, and the klondike card SVGs are special-cased).
4. Check tintability/transparency at the app's cell size, then
   regenerate screenshots (`build-scripts/capture-ggez-screenshots.sh`)
   and eyeball the result.
5. For sounds: keep clips short, normalize loudness to the existing
   synthesized effects, and keep the synthesized fallback if a clip
   is ever removed for licence reasons.
