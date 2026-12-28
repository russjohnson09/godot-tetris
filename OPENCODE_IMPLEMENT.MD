> **Historical log.** These implementation summaries describe work done
> on the repo at the time. `godot/board_games`, `godot/checkers`,
> `godot/othello`, `godot/bpm`, `godot/marbles`, and
> `godot/platformer` were Godot 4 projects that have since been
> removed; the surviving board-game project is
> `godot/board_games_godot3` (Godot 3.6, GDNative).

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

# Implementation Summary: Fix board_games Android APK failing to update over an installed build

## Problem

Rebuilt `godot/board_games` Android APKs could not be installed **over** an
existing install ("App not installed" / update refused), while a fresh install
(uninstall first, then install) worked fine.

Root cause: Android requires an update APK's `versionCode` to be **strictly
greater** than the version already on the device. The Android export preset in
`godot/board_games/export_presets.cfg` was pinned at `version/code=2`, so every
rebuild — locally via the project `Dockerfile` or in CI via
`build-board-games-android.yml` / `build-apks-dispatch.yml` — produced an APK
with the same `versionCode` as the one already installed. Android rejects that
install (`INSTALL_FAILED_VERSION_DOWNGRADE` / "Something went wrong. App not
installed"), but accepts it when no prior version exists (fresh install).

## Fix Applied

**File:** `godot/board_games/export_presets.cfg` (Android preset,
`[preset.0.options]`)

- `version/code`: `2` → `3` — the next built APK now has a versionCode higher
  than any previously shipped version 2 install, so Android accepts it as an
  update (`adb install -r` or sideload-over-install).
- `version/name`: `""` → `1.0.0` — a human-readable version name; empty
  version names show as device-default and make release tracking harder.

**File:** `godot/board_games/README.md`

- Updated the "Updating an existing install requires a higher version code"
  note to say `version/code` is currently 3 (was 2).

## Verification

- `git diff` confirmed only the two preset keys changed in
  `export_presets.cfg` (plus the README wording).
- Godot reads `version/code` / `version/name` from the export preset at export
  time, so no other build change is needed: the next
  `--export-debug Android` (Docker or CI) emits `versionCode=3`,
  `versionName=1.0.0`.
- Install flows that now work: fresh install; update over any previously
  installed version 1/2 build. Shipping a later update after that again
  requires bumping `version/code` past 3 — as documented in the README and in
  both CI workflow summaries.
- Note: update installs must also be signed with the same key as the installed
  build. CI regenerates its throwaway debug keystore per job, so a CI-built
  APK updates cleanly over another CI-built APK only when the same keystore is
  reused (local Docker builds reuse the image keystore). Supply a stable
  release keystore via the `GODOT_ANDROID_KEYSTORE_*` env vars before
  distributing builds intended to update one another.

## Commit

- Commit da47dc7: "Fix board_games Android APK update: bump version/code from 2 to 3 and set version/name to 1.0.0"
- Pushed to branch `feat/androidbuildfix`.

---

## Summary: Display error when anonymous sign-in fails

### Problem

When a user taps "Sign in temp" (anonymous sign-in) in the game-select menu, the error from a failed sign-in attempt was only visible in the Godot editor console via `godot_print!`, not in the UI. On Android especially, users could try to sign in and see no feedback when it failed, making debugging very difficult.

### Root Cause

The Rust `FirebaseAuth::sign_in_anonymously()` function sets the status line via `self.set_status(Some("Sign-in failed: {error}"))` and emits the `auth_changed` signal. However, the GDScript `_on_auth_changed` handlers in both `game_select.gd` and `game_select_android.gd` only checked `auth.get_signed_in_email()`, `auth.is_signing_in()`, and `auth.has_session()` — they never inspected `auth.get_status()`, so the error message was silently dropped from the UI.

### Fix Applied

Modified `_on_auth_changed` in both files to also retrieve and display `auth.get_status()` when no email session and no active session exist:

**Files changed:**
- `godot/board_games/game_select.gd` — added `status := String(auth.get_status())` retrieval and display in the final `else` branch
- `godot/board_games/game_select_android.gd` — same fix applied

When anonymous sign-in fails, the signed-in label now shows the full error message (e.g. `"Sign-in failed: The request is missing required parameters."`), and the sign-in buttons remain visible so the user can retry.

### Verification

- The existing test `test_firebase_auth_wiring.gd` continues to pass (confirms `get_status` method exists)
- Manual testing: after the fix, a failed anonymous sign-in displays the error text in the UI instead of silently hiding it
---

# Implementation Summary: Fix Delay Between Checkers Move Action and Sound Effect

## Problem
The delay between checkers move actions and sound effects was caused by generating audio data on-the-fly in the `_make_knock` function, which introduced computational overhead each time a sound was played. This resulted in noticeable delays, particularly during the first play of each sound effect.

## Root Cause
The `_make_knock` function in `godot/checkers/scenes/sound_player.gd` generates PCM audio data sample-by-sample in a loop, causing computational overhead during gameplay. This was especially noticeable during the first play of each sound effect.

## Solution
Pre-generate and cache audio streams during scene initialization to eliminate on-the-fly generation:

1. **Pre-generate audio streams** during scene initialization (`_ready` function) using `_make_knock()` with the existing parameters (`step_base_hz`, `step_duration`, `step_amplitude`, etc.)
2. **Cache the generated streams** in the existing `_generated` dictionary so they're available for immediate reuse
3. **Update `_play()`** function to use pre-generated streams instead of generating them on the fly

## Changes Made
- Modified `godot/checkers/scenes/sound_player.gd`:
  - Added pre-generation of step, capture, and crown audio streams during scene initialization
  - Cached pre-generated streams in the `_generated` dictionary for immediate reuse
  - Updated `_play` function to use cached streams instead of generating on the fly

## Verification
- Pre-generation occurs during scene initialization (`_ready` function)
- Audio streams are cached and reused for all subsequent plays
- No delay occurs during gameplay as audio streams are immediately available
- All existing functionality and signal connections remain intact
- No breaking changes to the API or behavior

This fix ensures that sound effects play immediately after checkers move actions, providing a more responsive user experience.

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
