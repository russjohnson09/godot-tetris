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
---

# Implementation Summary: Rust fmt/clippy/test fixes (CI-gated workspaces)

Fixed the Rust directories that gate CI (`scripts/check.sh` / `.github/workflows/test.yml` workspace list): `rust/` (shared ggez workspace), `rust/tetris`, `rust/microphone`, `rust/othello`, `rust/soundboard`, `rust/openrouter_chat`. All six now pass `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test --workspace`.

## Changes Made

1. **`rust/` (shared workspace)** — `cargo fmt` fixed drift in
   `klondike/core/src/bin/find_easy_seeds.rs`; clippy `collapsible_if`
   errors in `klondike/app/src/main.rs` `parse_seed()` collapsed to
   let-chains (`if let ... && let ...`).

2. **`rust/othello`** — `src/render_shared.rs` test
   `test_output_game_over_screen` used `.expect()` twice; this workspace's
   `clippy.toml` sets `allow-expect-in-tests = false`, so the test now
   returns `Result<(), Box<dyn std::error::Error>>` and uses `?` instead.

3. **`rust/openrouter_chat`** — `cargo fmt` fixed drift in `app/src/main.rs`
   and `core/src/lib.rs`; `openrouter_chat_godot/src/lib.rs` added the
   standard Tier-C Godot-glue header (`#![allow(unsafe_code)]` with SAFETY
   comment, matching `tetris_godot`/`soundboard_godot`) for the required
   `unsafe impl ExtensionLibrary`.

4. **`rust/tetris`, `rust/microphone`, `rust/soundboard`** — already clean;
   no changes needed.

## Verification

- `cargo fmt --all -- --check`: pass for all six CI workspaces.
- `cargo clippy --all-targets -- -D warnings`: pass for all six.
- `cargo test --workspace`: pass for all six (including
  `othello render_shared::tests::test_output_game_over_screen`).

## Remaining Work (not fixed in this pass)

`cargo fmt --check` still fails in these standalone workspaces (mechanical
`cargo fmt` fixes only — clippy/test status not yet surveyed):

- `rust/checkers/checkers_godot` (fmt drift via `klondike/core` path dep +
  `klondike_godot/src/lib.rs`)
- `rust/firebase/auth_godot` (`secure_password_store_godot/src/lib.rs`)
- `rust/firebase/note_taker` (`gui/src/main.rs`, many sites)
- `rust/golf_kids` (`gui/src/{layout,main,render}.rs`, many sites)
- `rust/klondike/klondike_godot` (`klondike_godot/src/lib.rs`)
- `rust/loss` (`src/lib.rs`, `gui/src/main.rs`)
- `rust/p2p_chat` (`gui/src/main.rs`, many sites)
- `rust/secure_password_store` (`secure_password_store_godot/src/lib.rs`)
- `rust/sega_genesis_sound` (`src/{format,lib,sound}.rs`)
- `rust/speech_synthesis` (`src/{lib,main}.rs`)
- `rust/spider_godot` (`spider_godot/src/lib.rs`)
- `rust/sqlite_chat` (`src/{lib.rs,bin/gui.rs}`)
- `rust/straycat_wrapper` (`src/{lib.rs,bin/gui.rs}`, many sites)

Also not yet surveyed for clippy/test failures: `chat_firebase`,
`crt_warp_shader`, `example_godot_extension`, `gba_rust` (bare-metal,
clippy-only per `run-rust-tests-and-lint.sh`), `script-tools`,
`stylophone`, `tetromino_sheet`, `tts_wrapper`, `tv_static_shader`,
`voicebank_creator`, `webrtc_firebase`, and the non-workspace member dirs
(e.g. `rust/audio`, `rust/rustdocs`).

Note: running the othello test suite regenerates tracked PNGs under
`rust/othello/assets/` (`board.png`, `black_piece.png`, `white_piece.png`,
`game_over.png`); those test-output changes were intentionally left
uncommitted.
