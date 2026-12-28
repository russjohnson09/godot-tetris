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

## Files used (in `godot/board_games_godot3/assets/audio/`)

| Bundled file | Committed file | Used by |
|---|---|---|
| `card-place-1.ogg` | `card-place-1.wav` | `klondike/sound_player.gd`, `spider/sound_player.gd` (`PLACE_SOUNDS`) |
| `card-place-2.ogg` | `card-place-2.wav` | same |
| `card-place-3.ogg` | `card-place-3.wav` | same |
| `card-place-4.ogg` | `card-place-4.wav` | same |

Processing: `./scripts/ogg-to-wav --trim-silence
card-place-N.ogg` (the `ogg-to-wav` subcommand of
`rust/script-tools`, same lewton/hound pipeline as the plain
transcode plus a silence trim: -35 dBFS threshold, 20 ms
pre-roll, 100 ms tail). The OGGs carry 0.04–0.30 s of leading
silence that made card drops sound late, so the committed WAVs
are trimmed (card-place-1: 0.689 s → 0.21 s, -3: 0.883 s →
0.50 s, -4: 0.601 s → 0.335 s; -2 already started cleanly).
To regenerate from the zip, drop `Audio/card-place-N.ogg` in a
temp dir and run the command above — no ffmpeg needed. The OGG
originals are not committed — the WAVs are the files the game
preloads.

### Unused alternates (still in the zip, not committed)

The pack also ships card-shuffle/deal, chip, dice, and
roulette-style foley plus music jingles — adopt on the same CC0
terms if a future game needs them.

## License checklist

- [x] Source URL resolves to the original listing.
- [x] License confirmed CC0 on the asset page ("License: CC0").
