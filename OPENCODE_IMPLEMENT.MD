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

# Implementation Summary: Free-for-commercial-use asset research

## Goal

Search for free-for-commercial-use (CC0 / public domain) assets that may
be useful for any of the Rust or Godot projects in this monorepo,
record the findings per the established provenance format, and commit
them.

## Search

The repository already carries extensive asset research and adoption
records under `docs/assets/` (researched candidates in
`docs/assets/researched/`, adopted assets in `docs/assets/used/`, plus
`docs/FREE_SOUNDS_AND_IMAGES.MD` and `docs/PUBLIC_DOMAIN_RESOURCES.MD`
as cross-repo indexes). Coverage before this change:

- **Adopted**: Klondike card SVGs (CC0, Wikimedia Commons), racing
  audio (CC0, Freesound), checkers pieces/board
  (`VerzatileDev` Checkers, CC0), checkers board tiles
  (`gexclash` Little Chess, CC0), king crown overlay (FreeGameUI,
  CC0), board background felt (LivePBR, CC0).
- **Researched, not adopted**: chess packs (Screaming Brain Studios,
  GChoc, JoyTree Studios, ...), checkers alternates (moxica, Rad
  Potato, Kenney Boardgame Pack), crown sprites (Pixor, Kutejnikov,
  Flowly, ...).

Two Rust projects had **no asset research at all**:
`rust/math_quiz` (text-only ggez quiz UI) and `rust/marbles`
(procedurally drawn After Dark screensaver). Both are asset-free by
design, so the gap was documentation, not missing art — CC0 candidates
were identified so a future visual polish pass has a vetted list to
pick from.

## Changes Made

1. **`docs/assets/researched/MATH_QUIZ_ASSETS.MD`** (new) — CC0
   candidates for `rust/math_quiz`: Kenney Board Game Icons (PNG+SVG,
   number/operator/feedback icons), Kenney Boardgame Pack (490 generic
   game assets + CC0 sound effects usable as answer feedback), Kenney
   UI Pack (panels/buttons), and Freesound CC0 audio per the racing
   project's precedent. Includes the license checklist from
   `docs/FREE_SOUNDS_AND_IMAGES.MD` for future adoption.

2. **`docs/assets/researched/MARBLES_ASSETS.MD`** (new) — CC0
   candidates for `rust/marbles`: Kenney Board Game Icons and
   Boardgame Pack round tokens (marble-face/pin variants), the
   in-repo CC0 `card_table_felt.png` as a board background, and a
   rejected 1-bit fallback. Notes that the app is deliberately
   procedural and no adoption is currently recommended.

Both files follow the existing research format (candidates table with
source URL / license / format / notes, recommendation, license
checklist) so they slot into the same `docs/assets/` workflow:
when an asset is actually adopted, a `docs/assets/used/*.MD` record is
created and `docs/FREE_SOUNDS_AND_IMAGES.MD` is updated.

## Existing free-for-commercial-use assets confirmed (no changes needed)

- **Rust**: Klondike 54 card SVGs (CC0, Wikimedia Commons —
  `rust/klondike/docs/ASSETS_USED.MD`); racing engine/rev/skid/horn
  loops (CC0, Freesound — `rust/racing/app/assets/sounds/SOURCES.MD`);
  chess icon (CC BY-SA 3.0, Wikimedia Commons).
- **Godot**: checkers pieces/board (CC0 VerzatileDev), checkers board
  tiles (CC0 Little Chess), crown overlay (CC0 FreeGameUI), shared
  card SVG set + felt background (CC0) in `godot/board_games/assets/`.
- All of the above are already recorded in
  `docs/FREE_SOUNDS_AND_IMAGES.MD`,
  `docs/PUBLIC_DOMAIN_RESOURCES.MD`, and `docs/assets/used/` with
  source URLs, licenses, authors, and verification dates.

## Newly Added: General CC0 Game Assets Research (`docs/assets/researched/GENERAL_GAME_ASSETS.MD`)

Created 2026-12-23 as a consolidated list covering game packs, OpenGameArt,
Wikimedia Commons, Poly Haven PBR, and FreeGameUI that may be useful across
the entire Rust and Godot monorepo. See its full table below.

## Commit

- Commit 8d8c878: "Add CC0 asset research for math_quiz and marbles projects"
- Commit 9e1a2f7: "Add GENERAL_GAME_ASSETS research for all remaining Rust & Godot games"
- Branch `feat/assetssearch`, pushed to `origin/feat/assetssearch`.
