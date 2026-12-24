# OGG vs WAV sound-effect delay in Godot

Research notes for issue #79, which questions a claim added in
PR #78 — `docs/assets/used/KENNEY_CASINO_AUDIO.MD` says the
Kenney card-drop samples were "transcoded OGG → WAV … so card
drops play without Vorbis decode latency", implying WAV is
*faster* than OGG in a way a player can hear.

## Short answer

When the stream is `preload()`ed, there is no meaningful
per-trigger *delay* difference between OGG and WAV. Both formats
live fully in RAM by the time `play()` is called, and both start
sounding on the next audio-mix chunk. What differs is **CPU cost
during playback**: OGG decodes Vorbis packets in real time on the
mixer thread (~4–5× the mix cost of WAV in a 600-voice stress
test), while WAV just reads PCM frames. That cost is continuous,
not a startup lag — for a handful of simultaneous SFX it is
negligible even on phones, but it is why Godot's docs still
recommend WAV for short, frequently-played effects.

The delay fixed by PR #78 (issue #58) was real but only partly
format-related — see "What actually caused the delay" below.

## How Godot plays a sound, step by step

1. **Load time.** `preload("res://….ogg")` reads the file when the
   script loads; the `AudioStream` then lives in RAM. For OGG the
   whole *compressed* stream is kept in memory — Godot does not
   decode Vorbis at load (unlike Unity's "Decompress On Load"
   option, which Godot does not offer). For WAV the raw PCM is
   loaded as-is.
2. **`play()` time.** The `AudioStreamPlayer` calls
   `instantiate_playback()`. For OGG that allocates a libvorbis
   DSP state and parses the three header packets (already in
   RAM — see `_alloc_vorbis()` in
   `modules/vorbis/audio_stream_ogg_vorbis.cpp`). This is a small
   setup cost, not a decode of the file. For WAV the playback
   object just points at the sample data.
3. **Mixing.** The audio thread mixes in fixed-size chunks; a
   `play()` takes effect on the next chunk, then the chunk waits
   in the output buffer. `AudioStreamPlaybackOggVorbis::
   _mix_internal()` decodes packets into the mix buffer in real
   time for the whole playback — that is where the extra CPU goes.
4. **Output latency.** What the player hears as "delay" is
   dominated by the output path: engine mix buffer
   (`audio/driver/output_latency`, ~15 ms default), OS audio
   stack, hardware driver, Bluetooth. On Android this path is
   longer and more device-variable than desktop (Godot's Android
   driver historically uses OpenSL ES; see
   `AudioServer.get_output_latency()`). All of this is
   **format-independent**.

## What "load, don't preload" looks like

A real per-trigger hitch happens when a sound is `load()`ed (or
`ResourceLoader.load()`ed) inside the play path: disk I/O plus
resource import runs on the calling thread, synchronously. Godot
caches loaded resources, so the symptom is "first play stutters,
later plays are instant" — exactly the signature reported for
issue #58. On Android, slower storage and weaker CPUs make the
same mistake more visible, which matches "more pronounced on
Android".

`preload()` moves that cost to scene/script load, and exported
`AudioStream` properties assigned in the inspector do the same.
This is why "all sounds pre-generated WAVs, preloaded" was the
right fix regardless of format.

## What actually caused the delay fixed in PR #78

Checking the pre-#78 code (PR diff) against the two hypotheses:

- **Klondike/Spider card drops** — the sounds were *already*
  `preload()`ed (`PLACE_SOUNDS` held four `preload(
  "res://assets/audio/card-place-N.ogg")` entries). So the
  "assets were loaded in every time" hypothesis does not apply
  here; there was no per-drop disk load. The OGG→WAV transcode
  removed the decoder-init at `play()` and the real-time decode
  on the mixer thread — a CPU saving, not the removal of a fixed
  start delay.
- **Checkers knocks** — `scenes/sound_player.gd` *synthesized*
  each knock in GDScript on the first `step_applied` event of
  that kind (caching the stream afterwards). Generating a
  0.09–0.18 s sample buffer in script on the main thread is a
  genuine first-play delay and the most plausible source of the
  reported lag. PR #78 replaced it with offline-generated WAVs
  (`tools/generate_checkers_sounds.gd`), preloaded and assigned
  at `_ready`.
- **Android amplification** — higher OS/driver output latency
  plus slower CPUs inflating the synthesis cost explains why the
  delay felt worse on Android, without needing an OGG-specific
  explanation.

## Evidence

- Godot docs, *Importing audio samples*: WAV is "lightweight to
  play back on the CPU (hundreds of simultaneous voices in this
  format are fine)"; OGG Vorbis "require[s] significantly more
  processing power to play back". Recommendation: WAV for short,
  repetitive SFX; OGG for music, speech, long effects.
  <https://docs.godotengine.org/en/stable/tutorials/assets_pipeline/importing_audio_samples.html>
- godot-proposals #1144 benchmark: 600 `AudioStreamPlayer`s,
  audio-thread spikes ~17–19 ms with WAV vs ~80–85 ms with OGG —
  ~4–5× sustained mix cost. Below the underrun threshold this is
  invisible; above it, OGG voices glitch, they don't start late.
  <https://github.com/godotengine/godot-proposals/issues/1144>
- Godot forum (engine contributor mrcdk): streams are loaded into
  RAM and decompressed/decoded *while playing* — OGG via
  `AudioStreamPlaybackOggVorbis::_mix_internal()`, WAV via
  `AudioStreamPlaybackWAV::_mix_internal()`.
  <https://forum.godotengine.org/t/how-are-audio-streams-handled-in-internal-memory/108659>
- Godot docs, *Sync the gameplay with audio*: `play()` never
  starts sound immediately; it starts on the next mixed chunk, so
  all formats share the same buffer-driven baseline delay.
  <https://docs.godotengine.org/en/stable/tutorials/audio/sync_with_audio.html>
- Engine source: `AudioStreamPlaybackOggVorbis::_alloc_vorbis()`
  does header parse + `vorbis_synthesis_init` at playback
  instantiation.
  <https://github.com/godotengine/godot/blob/master/modules/vorbis/audio_stream_ogg_vorbis.cpp>

## Rules of thumb for this repo

- **Preload every SFX** (const `preload()`, or an `@export`
  `AudioStream` default). Never `load()` in a play path; use
  `ResourceLoader.load_threaded_*` for assets that must arrive
  late.
- **Don't synthesize streams at play time.** Generate WAVs
  offline (the `tools/generate_checkers_sounds.gd` pattern) or
  in `_ready`, not on first use.
- **WAV for short, frequent SFX; OGG for music/ambience.** This
  is the docs-recommended split — for mixer-CPU and RAM/disk
  reasons (~10× memory for decoded vs Vorbis-compressed audio),
  not trigger delay. For the four sub-second card drops, WAV
  costs ~10× the bytes but removes all decode work — a fine
  trade, and the reason the PR #78 transcode is worth keeping.
  Transcode OGG sources with `./scripts/ogg-to-wav FILE.ogg`
  (Rust `script-tools` subcommand, `rust/script-tools/src/audio.rs`)
  — it needs no ffmpeg install and emits the spec's granule
  length exactly.
- **On Android, treat residual delay as an output-latency
  problem**, not a format problem: `audio/driver/output_latency`
  and `audio/driver/mix_rate` are the levers (smaller buffer →
  less delay but crackling risk on slow devices).
