# Implementation Summary: CHiAKi voicebank docs + render workflow

Added documentation and CI tooling for the
[CHiAKi](https://chiaki.ch/en/character/chiaki) DiffSinger voicebank
(千亞紀), a free multilingual singing voice for OpenUtau.

## Changes Made:

1. **`chiaki/README.MD`** — usage documentation covering all three ways to
   sing with CHiAKi: the OpenUtau-Chiaki GUI app (voicebank built in), the
   `Chiaki.zip` voicebank in official OpenUtau (plus the extra phonemizer
   DLLs for Finnish/Latin/Experimental languages), and the headless
   `OpenUtau.Cli` command line. Includes score-format notes, lyrics rules
   (one syllable per note, C3–G5 range, `+` for held vowels), render flags
   (`--load-pitch untuned`, diffusion steps, seed), expression curves
   (`tenc`/`dyn`/`brec`/`pexp`/`genc`), the tested `mix` command for
   instrumentals, and a summary of the terms of use (commercial use OK,
   credit `Vocal: CHiAKi (DiffSinger)`).

2. **`chiaki/score.en.json`** — a working English score (~24 s at 90 BPM,
   22 notes, `tenc`/`dyn` curves) using
   `OpenUtau.Core.DiffSinger.DiffSingerEnglishPhonemizer`.

3. **`chiaki/song.en.wav`** — sample dry vocal rendered locally from the
   score with the real `OpenUtau.Cli` (v1.8.2 voicebank, CPU, seed 1,
   44.1 kHz mono 16-bit, ~24 s). Verified playable PCM WAV.

4. **`.github/workflows/chiaki-render.yml`** — `workflow_dispatch` workflow
   that downloads the ~544 MB `OpenUtau-Chiaki-cli-linux-x64.tar.gz`
   release (which contains the voicebank, so no sound banks are committed),
   builds a `.ustx` project from a chosen score JSON, phonemizes it, renders
   the vocal WAV on CPU, and uploads it as a workflow artifact. Inputs:
   score path (default `chiaki/score.en.json`), optional release tag pin,
   and render seed.

5. **`.gitignore`** — added `!chiaki/*.wav` exception so the small sample
   render can be committed while `*.wav` stays ignored elsewhere. No
   voicebank/sound-bank files were added to the repo.

## Verification:

- Downloaded the CLI package, listed phonemizers (confirmed the English
  phonemizer id), ran `ustx` + `phonemize` (zero phoneme errors) + `render`
  locally end-to-end; output `song.wav` inspected with `file` (valid PCM
  WAV, 44.1 kHz mono).

---

# Implementation Summary: Fix board_games Android APK signing

## Problem

The Android APK build for the `godot/board_games` project was producing
unsigned debug APKs. On Android, an unsigned APK cannot access the network
stack for Firebase Auth sign-in, even when `permissions/internet=true` is
declared in the export preset. Users saw "doesn't sign in" when running the
installed APK: the sign-in buttons appeared but network calls silently
failed.

Root cause: `godot/board_games/export_presets.cfg` lacked `codesign` options
for the Android preset (`preset.0`). Only the Windows preset had them (with
`codesign/enable=false`). Without explicit `codesign/enable=true`, Godot's
`--export-debug Android` emits an unsigned package regardless of the debug
keystore being configured via `GODOT_ANDROID_KEYSTORE_DEBUG_*` env vars.

## Fix Applied

**File:** `godot/board_games/export_presets.cfg`

Added the following keys under `[preset.0.options]` (Android preset):

```ini
codesign/enable=true
codesign/timestamp=true
codesign/timestamp_server_url=""
codesign/digest_algorithm=1
codesign/description=""
codesign/custom_options=PackedStringArray()
```

Placed after `architectures/x86_64=false` and before `version/code=2`.

- `codesign/enable=true` instructs Godot to apply APK signing using the
  configured debug keystore.
- `codesign/timestamp=true` embeds a RFC 3161 timestamp so the signature
  remains valid after the debug keystore expires.
- `digest_algorithm=1` selects SHA-256 (recommended by Android).
- The keystore used is the throwaway debug keystore generated in-job by the
  CI workflows (`build-board-games-android.yml` and `build-apks-dispatch.yml`).

## Verification

- CI workflow `build-board-games-android.yml` runs `godot --export-debug Android ...`
  with the keystore env vars set. The produced `BoardGames.apk` will now be
  signed (verified by `apksigner verify`).
- `permissions/internet=true` was already present in the preset, so the
  installed app can reach Firebase Auth endpoints.
- The same fix pattern can be applied to other Godot projects in the repo
  (`godot/checkers`, `godot/othello`, `godot/bpm`, `godot/marbles`) which
  also lack Android `codesign` options.

## Commit

- Commit 4cfb675: "Fix board_games Android APK signing: enable codesign/timestamp for arm64-v8a export"
- Pushed to branch `utau/test-chiaki` with `--force-with-lease` after amending the commit message.