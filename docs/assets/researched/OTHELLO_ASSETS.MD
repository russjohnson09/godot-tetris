# Othello (Reversi) Assets — Research

Candidate free-for-commercial-use **CC0** art and audio for the Othello
front-ends: `rust/othello` (ggez app) and `godot/othello`.
Researched 2026-12-23.

Current state: all shipped art and audio is **generated in-repo** —
`rust/othello/src/asset_gen.rs` produces `board.png`,
`black_piece.png`, `white_piece.png`, `game_over.png` and synthesizes
`place.wav`, `flip.wav`, `jingle.wav`; `godot/othello/assets/` carries
the same generated discs. Per `AGENTS.MD`, generated assets count as
in-repo (no external license needed), so the candidates below are
optional upgrades — nicer discs, a real board texture, or a flip
animation — not license gaps.

## Candidates — pieces & board (CC0 unless noted)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| PIXEL PERFECT: Ultimate Game Component Kit — Rad Potato | <https://rad-potato.itch.io/pixel-perfect-ultimate-game-component-kit> | CC0 | PNG (16×16 + 32×32, dark & light themes) | 1000+ free sprites including **reversi discs**, dice, chess pieces, poker chips, boards. Already listed as a checkers alternate in `CHECKERS_ASSETS.MD`. Best free fit for a pixel-art reskin of both front-ends. |
| Pixel Board Pieces — Riclmbr | <https://riclmbr.itch.io/pixel-board-pieces-2761-chess-checkers-dominoes-dice-chips> | CC0 (**paid**, ~$5) | PNG + GIF + sheets + data.json | 2,761 sprites: dedicated **reversi flips — 4 color pairs with a flip animation**, plus a reversi board, checkers, mancala board, move highlights and capture FX. Only paid option on this list; the animation frames are the unique draw. |
| Kenney Boardgame Pack | <https://kenney.nl/assets/boardgame-pack> | CC0 | PNG + SVG + spritesheets | Round tokens/discs in 7 colors × 3 styles recolor cleanly into black/white reversi discs; includes card/chip sound effects usable as place/flip audio. |
| Boardgame Tiles — Sharm | <https://opengameart.org/content/boardgame-tiles> | **CC-BY 4.0 / 3.0 / OGA-BY 3.0** — NOT CC0 | PNG | Square-board tilesets (wood, plastic, glass) for chess/checkers/reversi boards. Attribution (Lanea Zimmerman) is required — usable only if the project accepts a BY license; prefer the CC0 options first. |
| Wikimedia Commons Reversi diagrams | <https://commons.wikimedia.org/wiki/Category:Reversi> | Mixed (check per file) | PNG / SVG / photos | Real board photos and diagram tiles; licenses vary file-by-file — verify each before use. |
| Poly Haven wood/leather PBR | <https://polyhaven.com> | CC0 | Albedo/normal/roughness | High-res textures to re-render the generated `board.png` with a wood or leather look; same approach as the adopted `card_table_felt.png` felt. |

## Candidates — audio (CC0)

| Asset | Source | License | Format | Notes |
|---|---|---|---|---|
| Kenney Casino Audio (54 SFX) | <https://opengameart.org/content/54-casino-sound-effects-cards-dice-chips> | CC0 | WAV / OGG | Chip-place and chip-slide sounds map well onto disc place/flip. |
| Playing Card Sounds — BMacZero | <https://opengameart.org/content/playing-card-sounds> | CC0 | WAV | `contact1/2.wav` are short percussive taps — serviceable disc-placement clicks. |
| Freesound CC0 1.0 | <https://freesound.org> | CC0 (per-sound) | WAV / MP3 | Search "stone click" / "board game piece" for a weightier flip sound; follow the `rust/racing` `SOURCES.MD` recording precedent. |

## Recommendation

**No adoption needed** — the generated discs and WAVs already cover
function and are license-clean. If a polish pass happens:

1. **Rad Potato Ultimate Game Component Kit** (free CC0) for a
   coherent pixel-art disc + board reskin.
2. **Riclmbr Pixel Board Pieces** only if the animated disc-flip
   frames are wanted badly enough to spend a few dollars (still
   CC0 after purchase).
3. Keep `asset_gen.rs` as the generator of last resort so a bare
   checkout still runs; follow the card-game pattern of falling
   back to drawn shapes when files are missing.

## License checklist for whichever is adopted

Per `docs/FREE_SOUNDS_AND_IMAGES.MD` attribution checklist: record
source URL, license, author, and verification date here and in
`docs/FREE_SOUNDS_AND_IMAGES.MD` once files are committed under
`rust/othello/assets/` or `godot/othello/assets/`; create a
`docs/assets/used/<PACK>.MD` record and a project `ASSETS_USED.md`
manifest entry.
