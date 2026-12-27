https://github.com/russjohnson09/godot-tetris/releases


# godot-tetris

A monorepo of small games and experiments built around two ideas: game
logic in Rust, and thin front-ends for each target. Most projects
follow the same `core` + front-end layout — a display-independent
Rust core crate holding the rules/state, driven by a ggez app, an
egui window, a terminal UI, or a Godot 4 GDExtension:

- **Godot games** — Godot 4 projects whose gameplay runs in a Rust
  GDExtension (`godot-tetris/`, `godot_othello/`, and friends).
- **ggez games** — standalone Rust games (Tetris, solitaire variants,
  Mancala, Checkers, Othello) with screenshots below.
- **Libraries & extensions** — credential storage, microphone I/O,
  synthesized sound, AI chat, CRT/TV shader nodes, and other reusable
  crates under `rust/`.
- **Tooling** — build Dockerfiles, screenshot/video capture scripts,
  Slack/OpenCode automation, and example workflows.

Run cargo from the **repository root** with `--manifest-path`
pointing at the workspace you want, e.g.:

```bash
cargo run --manifest-path rust/Cargo.toml -p golf_app
cargo test --manifest-path rust/Cargo.toml -p tripeaks_core
```

Each project below links to its own README for rules, controls, and
API details. PNG and WAV files are [Git LFS](GIT_LFS.MD) throughout
the repo.

## Games written with ggez

Thirteen games have ggez front-ends (plus Godot ports for Tetris and
Othello). The four solitaire games share the card SVG art in
`rust/klondike/assets/cards/`. Regenerate these screenshots with
`build-scripts/capture-ggez-screenshots.sh` (see
[docs/SCREENSHOTS.MD](docs/SCREENSHOTS.MD)); the solitaire family is
catalogued in [docs/SOLITAIRE.MD](docs/SOLITAIRE.MD).

### Tetris

![Tetris ggez demo mid-game](rust/tetris/screenshots/tetris.png)

`tetris_core` holds the full rules (movement, rotation, wall kicks,
lock/clear, hold, events); the ggez app (`tetris`) plays it
standalone and the same core backs the Godot port in
`godot-tetris/`. Details: [rust/tetris/README.md](rust/tetris/README.md).

```bash
cargo run --manifest-path rust/tetris/Cargo.toml -p tetris
```

### Klondike Solitaire

![Klondike Solitaire fresh deal](rust/klondike/screenshots/klondike.png)

The classic seven-pile solitaire: draw-1/draw-3 stock, foundations,
drag-and-drop, an autoplay AI, a winnability check, and SVG cards.
Rules: [docs/KLONDIKE_SOLITAIRE_RULES.MD](docs/KLONDIKE_SOLITAIRE_RULES.MD).
Details: [rust/klondike/README.MD](rust/klondike/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p klondike_app
```

### Mancala

![Mancala opening position](rust/mancala/screenshots/mancala.png)

Western Kalah(6,4) with an animated sowing hand, per-seed sound
effects, and a greedy AI opponent. Details:
[rust/mancala/README.MD](rust/mancala/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p mancala_app
```

### Checkers

![Checkers opening position](rust/checkers/screenshots/checkers.png)

English draughts: mandatory captures, multi-jumps, crowning, undo,
and a one-ply AI. Details: [rust/checkers/README.MD](rust/checkers/README.MD).
A static HTML/WebAssembly build (same Rust core, local play only)
lives in [html/](html/README.md) — open `html/index.html` in a
browser.

```bash
cargo run --manifest-path rust/Cargo.toml -p checkers_app
```

### Pyramid Solitaire

![Pyramid Solitaire fresh deal](rust/pyramid/screenshots/pyramid.png)

Remove exposed Kings alone, or pairs of exposed cards summing to 13,
to clear the 28-card pyramid. Details:
[rust/pyramid/README.MD](rust/pyramid/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p pyramid_app
```

### Golf Solitaire

![Golf Solitaire fresh deal](rust/golf/screenshots/golf.png)

Four face-up piles of seven; play a pile top onto the waste when it
is one rank away (Ace/King wrap). Score is the cards left — lower is
better, and 0 holes out. Details: [rust/golf/README.MD](rust/golf/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p golf_app
```

### Golf — Kid-Friendly (spoken instructions)

A terminal and GUI version of Golf with the face cards removed
(Ace–Ten only, 40-card deck, Ace wraps on Ten, one forgiving redeal)
whose instructions are spoken aloud through the preferred TTS library
(`rust/tts_wrapper/`) and printed on screen. Details:
[rust/golf_kids/README.MD](rust/golf_kids/README.MD).

```bash
cargo run --manifest-path rust/golf_kids/Cargo.toml                    # terminal
cargo run --manifest-path rust/golf_kids/Cargo.toml --bin golf_kids_gui # GUI
```

### TriPeaks Solitaire

![TriPeaks Solitaire fresh deal](rust/tripeaks/screenshots/tripeaks.png)

Three overlapping, face-down peaks over a face-up base row; play any
uncovered card one rank from the waste to dig toward the peaks.
Details: [rust/tripeaks/README.MD](rust/tripeaks/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p tripeaks_app
```

### Othello

![Othello after a few opening moves](rust/othello/screenshots/othello.png)

Reversi with custom board/piece sprites, animated flips, sound
effects, AI opponents, and an env-var switch to exit on game
completion (used for recorded AI-vs-AI videos). The same logic backs
the Godot port in `godot_othello/`. Details:
[rust/othello/README.MD](rust/othello/README.MD).

```bash
cargo run --manifest-path rust/othello/Cargo.toml
```

### Scrabble

Two-player Scrabble on the standard 15x15 board: official tile
distribution and premiums, cross-word validation, bingos, tile
exchanges, a built-in common-words lexicon, and a greedy AI. Its
screenshot is produced by `build-scripts/capture-ggez-screenshots.sh`
(see [docs/SCREENSHOTS.MD](docs/SCREENSHOTS.MD)). Details:
[rust/scrabble/README.MD](rust/scrabble/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p scrabble_app
```

### Chess

Standard chess: complete legal move generation (castling, en
passant, promotion), check/checkmate/stalemate detection, the
fifty-move/insufficient-material/repetition draws, and a two-ply
AI. Its screenshot is produced by
`build-scripts/capture-ggez-screenshots.sh`. Details:
[rust/chess/README.MD](rust/chess/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p chess_app
```

### Chinese Checkers

The star-board race game for 2–6 players: steps and chain jumps
on the 121-hole star (cube-coordinate core), per-player Human/AI
from the menu, and a greedy progress-to-target AI. Its screenshot
is produced by `build-scripts/capture-ggez-screenshots.sh`.
Details: [rust/chinese_checkers/README.MD](rust/chinese_checkers/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p chinese_checkers_app
```

### Peggle

A simple physics-based puzzle game: aim and shoot balls that bounce
off coloured pegs, clearing all orange pegs to advance. Blue pegs
score points, green pegs grant extra balls, purple pegs are worth
5×. Details: [rust/peggle/README.MD](rust/peggle/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p peggle_app
```

### Marbles (After Dark screensaver)

A Rust recreation of the classic 1992 After Dark Marbles screensaver:
colourful marbles drop through a field of pins and magically stack
on a lattice at the bottom. The sensitive smiley marble turns shocked
when knocked. Details: [rust/marbles/README.MD](rust/marbles/README.MD).

```bash
cargo run --manifest-path rust/Cargo.toml -p marbles_app
```

## Godot projects & Rust GDExtensions

Godot 4 projects whose logic lives in a Rust GDExtension built with
godot-rust. Build the extension crate first (see each README), then
open/run the project with Godot.

| Project | What it is | Details |
|---|---|---|
| `godot-tetris/` | Godot Tetris front-end (`node_2d.gd`) driven by the `tetris_godot` extension over `tetris_core` | [rust/tetris/README.md](rust/tetris/README.md) |
| `godot_othello/` | Fully playable Othello/Reversi; the `OthelloCore` node draws the board, handles input/AI/sound — no game code in the project itself | [godot_othello/README.md](godot_othello/README.md) |
| `godot_openrouter_chat/` | Godot chat client backed by the `openrouter_chat_godot` extension, with secure API-key storage | [rust/openrouter_chat/README.md](rust/openrouter_chat/README.md), [godot_openrouter_chat/SECURE_KEY_STORAGE.MD](godot_openrouter_chat/SECURE_KEY_STORAGE.MD) |
| `godot_secure_password_store/` | Minimal demo exercising the `SecurePasswordStore` extension (debug details shown in a label, incl. on Android) | [godot_secure_password_store/README.MD](godot_secure_password_store/README.MD) |
| `godot_crt_warp_shader/` | Demo for the `CrtWarpRect` node: CRT barrel distortion, scanlines, and vignette over child content | [godot_crt_warp_shader/README.MD](godot_crt_warp_shader/README.MD), [rust/crt_warp_shader/README.MD](rust/crt_warp_shader/README.MD) |
| `godot_tv_static_shader/` | Demo for the `TvStaticRect` node: animated TV static with configurable intensity and three variations | [godot_tv_static_shader/README.MD](godot_tv_static_shader/README.MD), [rust/tv_static_shader/README.MD](rust/tv_static_shader/README.MD) |
| `godot_example_extension/` | Minimal host project for the bare-minimum example extension (`ExampleGreeter` node) — a starting point for new extensions | [godot_example_extension/README.MD](godot_example_extension/README.MD), [rust/example_godot_extension/README.MD](rust/example_godot_extension/README.MD) |
| `godot/bpm/` | BPM tapper: a single TAP button (or Space) whose taps in the last 5 seconds × 12 are shown as BPM on screen; pure GDScript with a headless-tested `BeatTracker`, no GDExtension | [godot/bpm/README.MD](godot/bpm/README.MD) |
| `godot/os_info_godot3/` | Godot 3.6 (GLES2) project that displays the current OS details on screen: distro, kernel, hostname, engine, renderer, GPU, CPU, screen, locale and clock; pure GDScript, no GDNative — runnable on the Raspberry Pi | [godot/os_info_godot3/](godot/os_info_godot3/) |

## Rust libraries & experiments

Reusable crates and self-contained toys under `rust/`. Each links to
its README (or entry point) for usage.

| Project | What it is | Details |
|---|---|---|
| `rust/tetris/` | Tetris workspace: `tetris_core` rules, the ggez game above, and `tetris_godot` | [rust/tetris/README.md](rust/tetris/README.md) |
| `rust/othello/` | Othello/Reversi logic + ggez game, plus the `othello_godot` extension and headless AI-vs-AI video capture | [rust/othello/README.MD](rust/othello/README.MD) |
| `rust/klondike/` | Klondike core/app, greedy autoplay AI, winnability analysis, and the `klondike_update_cards` SVG refresh tool | [rust/klondike/README.MD](rust/klondike/README.MD) |
| `rust/mancala/`, `rust/checkers/`, `rust/chess/`, `rust/chinese_checkers/`, `rust/scrabble/`, `rust/pyramid/`, `rust/golf/`, `rust/tripeaks/` | Board/card games with display-independent cores and ggez apps (see screenshots above) | each game's README linked above |
| `rust/secure_password_store/` | OS-native credential storage for Godot (Windows Credential Manager, Android Keystore, Linux keyutils), initializing `ndk-context` from inside the extension on Android | [rust/secure_password_store/README.MD](rust/secure_password_store/README.MD), [Android setup](rust/secure_password_store/ANDROID_SETUP.MD) |
| `rust/soundboard/` | Synthesizes melodies in memory as WAV and plays them back (seven built-in tunes); also a Godot extension | [rust/soundboard/README.MD](rust/soundboard/README.MD) |
| `rust/chat_firebase/` | Chat backed by Cloud Firestore over its REST API (rooms + messages subcollections) with Firebase Auth email/password and anonymous sign-in; CLI client and library mirroring `sqlite_chat`, plus an egui GUI (`chat_firebase_gui`) showing the ID-token expiration time/countdown and auto-rotating the token 15 minutes before expiry | [rust/chat_firebase/README.MD](rust/chat_firebase/README.MD), [gui](rust/chat_firebase/gui/README.MD) |
| `rust/p2p_chat/` | Serverless peer-to-peer chat: mDNS discovery on a shared Wi-Fi LAN plus direct TCP dialing by an out-of-band-shared address across the internet (public IPv4 + port-forward or global IPv6) — no signalling/STUN/relay/bootstrap servers. Includes an egui GUI (`p2p_chat_gui`) with Listen/Discover/Dial and a chat transcript | [rust/p2p_chat/README.MD](rust/p2p_chat/README.MD), [gui](rust/p2p_chat/gui/README.MD) |
| `rust/webrtc_firebase/` | WebRTC peer-to-peer data-channel chat between two clients (pure-Rust webrtc-rs), using Cloud Firestore — the same Firebase project/config as `chat_firebase` — purely as the SDP signalling/handshake database (non-trickle offer/answer documents, polled); chat traffic itself never touches Firestore | [rust/webrtc_firebase/README.MD](rust/webrtc_firebase/README.MD) |
| `rust/openrouter_chat/` | OpenRouter AI chat: CLI client, ggez GUI, Godot extension, plus the reusable `ggegui` (egui-on-ggez) crate | [rust/openrouter_chat/README.md](rust/openrouter_chat/README.md) |
| `rust/microphone/` | Input-device enumeration, capture, level/speech detection, and speaker playback; terminal UI, egui GUI, and `a4_virtual_mic` (a virtual mic fed by a tone or a real mic) | [rust/microphone/README.MD](rust/microphone/README.MD), [gui](rust/microphone/gui/README.MD), [virtual mic](rust/microphone/a4_virtual_mic/README.MD) |
| `rust/tts_wrapper/` | **Preferred text-to-speech library**: a thin wrapper around the [`tts`](https://crates.io/crates/tts) crate, speaking through each OS's own voices (SAPI/WinRT, AVFoundation/AppKit, Speech Dispatcher, Android JNI). One `Speaker` trait with OS-voice, silent/recording, and best-effort-fallback implementations, so games and demos speak their instructions wherever a speech service exists and degrade quietly headless. Includes an egui GUI (`tts_wrapper_gui`) with voice selection and a speak button | [rust/tts_wrapper/README.MD](rust/tts_wrapper/README.MD), [gui](rust/tts_wrapper/gui/README.MD) |
| `rust/speech_synthesis/` | Offline speech synthesis to WAV/PCM with a pure-Rust eSpeak NG port and embedded English data (no OS speech service needed); complementary to `tts_wrapper` when rendered audio files, not live OS voices, are required | [rust/speech_synthesis/README.MD](rust/speech_synthesis/README.MD) |
| `rust/straycat_wrapper/` | Example wrapper around [straycat-rs](https://github.com/UtaUtaUtau/straycat-rs), the Rust WORLD-based UTAU singing resampler: parses a note sheet + voicebank `oto.ini`, runs straycat-rs once per note, stitches the renders into one WAV. Built-in test song is "Mary Had a Little Lamb" in CV syllables; the voicebank and resampler binary are user-supplied (not bundled) | [rust/straycat_wrapper/README.MD](rust/straycat_wrapper/README.MD) |
| `rust/loss/` | A minimalist interpretation of Tim Buckley's *Loss*: ASCII art in the terminal and an egui window titled "Loss" (`rust/loss/gui/`) | `rust/loss/src/`, `rust/loss/gui/src/main.rs` |
| `rust/crt_warp_shader/` | Godot extension providing the warp-everything `CrtWarpRect` node | [rust/crt_warp_shader/README.MD](rust/crt_warp_shader/README.MD) |
| `rust/tv_static_shader/` | Godot extension providing the `TvStaticRect` static-noise node, plus a standalone `.gdshader` route | [rust/tv_static_shader/README.MD](rust/tv_static_shader/README.MD) |
| `rust/example_godot_extension/` | Bare-minimum rust GDExtension to copy as a starting point | [rust/example_godot_extension/README.MD](rust/example_godot_extension/README.MD) |
| `rust/stylophone/` | Core DSP pieces (voice, glide, vibrato, lowpass, notes) for a planned DIY Pico-based stylophone | [rust/stylophone/README.MD](rust/stylophone/README.MD) |
| `rust/script-tools/` | Rust replacements for the bulk logic of `scripts/*`; the bash scripts stay as thin wrappers | [rust/script-tools/README.md](rust/script-tools/README.md) |
| `rust/tetromino_sheet/` | Tetromino sprite PNGs and the sheet they were cut from | `rust/tetromino_sheet/` |
| `misc/fibonacci_lib/` | Tiny dependency-free Fibonacci library with tests | [misc/fibonacci_lib/README.md](misc/fibonacci_lib/README.md) |
| `rust/gba_rust/` | Bare-metal Game Boy Advance Pong in Rust (runs in mGBA); research into Rust→GB/GBC/GBA toolchains | [rust/gba_rust/README.MD](rust/gba_rust/README.MD) |

## Tooling, docs & automation

| Area | What it is | Details |
|---|---|---|
| `build-scripts/` | Ubuntu Dockerfiles that build the Rust workspaces and Godot projects (incl. an Android APK image), screenshot capture, and game-video recording | [build-scripts/README.MD](build-scripts/README.MD) |
| `scripts/` | OpenCode implement/review runners (shared `opencode-common.sh`) and Slack senders (`send-slack-message`, `send-slack-file`) | `scripts/` |
| `docs/` | Design docs and plans: notes on screenshots, solitaire variants, public-domain assets, Android storage, and hardware builds | [docs/SCREENSHOTS.MD](docs/SCREENSHOTS.MD), [docs/SOLITAIRE.MD](docs/SOLITAIRE.MD), [docs/FREE_SOUNDS_AND_IMAGES.MD](docs/FREE_SOUNDS_AND_IMAGES.MD), [docs/assets/](docs/assets/) |
| Bot tasks | `.github/workflows/opencode-implement.yml` drives the checklist in `BOT_TASKS.MD` via the configs in `opencode-configs/` | [BOT_TASKS.MD](BOT_TASKS.MD) |
| Setup notes | Ollama/OpenCode local-model notes from early development | [SETUP.md](SETUP.md) |
