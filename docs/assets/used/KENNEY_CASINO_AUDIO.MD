# Card-placement foley — Kenney "Casino Audio"

Card-drop sound effects used by `godot/board_games` (Klondike
and Spider), adopted 2025-12-19; transcoded OGG → WAV on
2026-12-24 so card drops need no real-time Vorbis decode on
the mixer thread. Note this is a per-mix CPU saving, not a
fixed start delay — preloaded OGG already starts on the next
mix chunk just like WAV (research:
`docs/technical/GODOT_AUDIO_OGG_VS_WAV.MD`).

| Field | Value |
|---|---|
| Asset | Casino Audio |
| Author | Kenney (<https://kenney.nl>) |
| Source | <https://kenney.nl/assets/casino-audio> (`kenney_casino-audio.zip`, files `Audio/card-place-1.ogg` … `card-place-4.ogg`) |
| License | **CC0 1.0 Universal** — public domain; commercial use, modification, and redistribution all permitted, no attribution required |
| Format | OGG Vorbis in the pack → committed as 16-bit PCM WAV (stereo, 44.1 kHz) |
| Date verified | 2025-12-19 |

## Files used (in `godot/board_games/assets/audio/`)

| Bundled file | Committed file | Used by |
|---|---|---|
| `card-place-1.ogg` | `card-place-1.wav` | `klondike/sound_player.gd`, `spider/sound_player.gd` (`PLACE_SOUNDS`) |
| `card-place-2.ogg` | `card-place-2.wav` | same |
| `card-place-3.ogg` | `card-place-3.wav` | same |
| `card-place-4.ogg` | `card-place-4.wav` | same |

Processing: transcode only (`ffmpeg -i card-place-N.ogg
-acodec pcm_s16le card-place-N.wav`, or the in-repo equivalent
`./scripts/ogg-to-wav card-place-N.ogg`); no edits to the audio
itself. The OGG originals are not committed — the WAVs are the
files the game preloads.

### Unused alternates (still in the zip, not committed)

The pack also ships card-shuffle/deal, chip, dice, and
roulette-style foley plus music jingles — adopt on the same CC0
terms if a future game needs them.

## License checklist

- [x] Source URL resolves to the original listing.
- [x] License confirmed CC0 on the asset page ("License: CC0").
