# Audio

Sound effects for the board_games project. All effects are
pre-generated WAV files (PCM, 44.1 kHz) that the sound-player
scenes `preload` — nothing is decoded or synthesized at play
time.

## card-place-1.wav … card-place-4.wav

Card-placement sounds played when a card lands on a pile
(Klondike and Spider).

- **Source:** Kenney — "Casino Audio"
  (<https://kenney.nl/assets/casino-audio>), files
  `Audio/card-place-1.ogg` … `card-place-4.ogg` from
  `kenney_casino-audio.zip`.
- **Author:** Kenney (kenney.nl)
- **License:** CC0 1.0 Universal Public Domain — free for
  commercial and personal use, no attribution required.
- **Format:** originally OGG Vorbis, sub-second foley hits;
  transcoded to 16-bit PCM WAV (stereo, 44.1 kHz) and trimmed
  of leading/trailing silence via
  `./scripts/ogg-to-wav --trim-silence card-place-N.ogg` so drops
  sound immediately. See
  `docs/assets/used/KENNEY_CASINO_AUDIO.MD` for full provenance
  and `docs/technical/GODOT_AUDIO_OGG_VS_WAV.MD` for what the
  format choice does and does not change.
- **Retrieved:** 2025-12-19; transcoded 2026-12-24.

## checkers-step.wav, checkers-capture.wav, checkers-crown.wav

The three move-feedback knocks played by
`scenes/sound_player.tscn` in reaction to the CheckersCore
`step_applied` signal: a quiet knock for a step, a lower/heavier
knock for a capture, a brighter one for a crowning.

- **Source:** generated in-repo by
  `tools/generate_checkers_sounds.gd` (run with
  `godot --headless --path godot/board_games -s res://tools/generate_checkers_sounds.gd`).
  Not an external asset; the decaying partial-stack + click
  recipe is the same one the dropped Rust `sound.rs` used
  (ggez app parity).
- **Format:** 16-bit PCM WAV, mono, 44.1 kHz
  (step 0.09 s, capture 0.16 s, crown 0.18 s).

## Reuse by the Chess game

`chess/sound_player.tscn` plays the same three checkers knock
WAVs in reaction to the ChessCore `move_applied` signal: a quiet
knock for a quiet move, a lower knock for a capture, and the
brighter knock for a promotion or a move that gives check. No new
audio files were added for chess — the samples are generic
move-feedback knocks.
