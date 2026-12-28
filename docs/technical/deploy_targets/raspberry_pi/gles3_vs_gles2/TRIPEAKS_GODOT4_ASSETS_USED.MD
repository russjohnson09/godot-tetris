# Assets Used

> **Historical note:** the Godot 4 TriPeaks PoC and
> `godot/tripeaks_godot3` it mirrored have both been removed; this
> provenance record is kept for reference.

These assets are local copies needed by the standalone Godot 4 TriPeaks
proof of concept. Godot cannot load files outside the project directory
through `res://`, so they are copied here instead of referenced from
`godot/board_games` or `godot/tripeaks_godot3`.

## Playing-card SVGs — `cards/`

- 52 card faces named `{Rank}_of_{Suit}.svg` plus `Back01.svg`–`Back08.svg`.
- Source of truth in this repository: `godot/board_games/assets/cards/`.
- Original source: Wikimedia Commons / OpenClipart card SVGs.
- License: CC0 / public domain.
- Full per-file provenance: `rust/klondike/docs/ASSETS_USED.MD`.
- Modifications in this copy: none to the SVG files. Their Godot `.import`
  sidecars set `svg/scale=0.12`, matching `godot/tripeaks_godot3`, so the
  750×1050 vector art rasterizes at Pi-sized 90×126 textures.
- Used by `card.gd` through `res://assets/cards/<name>.svg`.

## Card-placement sounds — `audio/card-place-1.wav` … `card-place-4.wav`

- Source: Kenney "Casino Audio" (`Audio/card-place-*.ogg`), transcoded and
  silence-trimmed in the shared board-games asset set.
- License: CC0 1.0.
- Full provenance: `docs/assets/used/KENNEY_CASINO_AUDIO.MD`.
- Modifications in this copy: none to the WAV data. Their `.import`
  sidecars use uncompressed PCM (`compress/mode=0`) to match the Godot 3
  proof of concept more closely during A/B measurement.
- Used by `sound_player.gd`.

## Table felt — `textures/card_table_felt.png`

- Source: LivePBR "Emerald Green Billiard Table Baize Felt Cloth".
- License: CC0 1.0.
- Full provenance: `godot/board_games/assets/textures/README.md`.
- Modifications: copied through `godot/tripeaks_godot3`, where the
  1024×1024 shared texture was reduced to 512×512 for Raspberry Pi memory
  and rasterization cost. This copy is byte-identical to the
  `tripeaks_godot3` 512×512 file.
- Used as the full-window background in `main.tscn` / `main.gd`.
