# Math Quiz — Research

Candidate free-for-commercial-use **CC0** image/audio assets for the Rust
`math_quiz` project (`rust/math_quiz`). Researched 2026-12-23.

The `math_quiz_app` front-end currently renders questions, the answer
box, cursor and feedback purely via ggez meshes/text drawing with the
built-in font — no external assets are required (see `rust/math_quiz/README.MD`).
Any adoption here would be an optional visual upgrade, not a replacement.

## Candidates — images / UI sprites (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Kenney Board Game Icons | <https://kenney-assets.itch.io/board-game-icons> | CC0 | PNG + SVG | 250+ icons; could supply number tiles, math operator symbols (plus/minus/equals), tick/cross feedback icons, button backgrounds. Vector sources scale cleanly to any size. |
| Kenney Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG + spritesheets | 490 assets incl. tokens, cards, dice, borders — generic game furniture usable as panels/buttons/badges. Most battle-tested CC0 game-art source. |
| UI icons / UI panel (kenney.nl) | <https://kenney.nl/assets/ui-pack> | CC0 | PNG + Atlas + spritesheet | Dedicated UI package (buttons, sliders, checkboxes, panels) — closest fit for a clean quiz interface. |

## Candidates — audio (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Kenney Boardgame Pack sound effects | <https://kenney.nl/assets/boardgame-pack> | CC0 | WAV | Board Game Pack ships CC0 sound effects incl. click/ding/buzz — usable for correct/incorrect-answer feedback in `math_quiz_app`. |
| Freesound CC0 sound sources | <https://freesound.org> | CC0 1.0 | WAV/MP3 | See `rust/racing/app/assets/sounds/SOURCES.MD` for the precedent of using Freesound CC0 loops in Rust ggez apps via rodio. |

## Recommendation

**No adoption yet.** Math Quiz deliberately keeps zero external dependencies;
if visual polish is wanted later, adopt **Kenney UI Pack** (CC0) for UI
elements and **Kenney Board Game Icons** (CC0) for number/operator
sprites, plus Freesound CC0 clicks/dings for answer feedback — matching
the existing racing project's practice of using CC0 audio via rodio.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record source
URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`rust/math_quiz/assets/`.
