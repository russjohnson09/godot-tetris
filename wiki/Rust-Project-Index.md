# Rust project index

Every project under `rust/` is its own Cargo workspace rooted at
`rust/<name>/Cargo.toml` — see [Rust overview](Rust-Overview) for the
layout. "Members" below lists the `[workspace]` members of each root
manifest; `+ <name>_godot` marks a GDExtension crate living in its own
workspace. Small single-crate dirs are marked `.` for a root package;
`. (egui_apps)` means the crate has no `[workspace]` table of its own
and is governed by the `rust/egui_apps` workspace.

## Board & card games

| Project | Members | What it is |
|---------|---------|------------|
| `checkers` | `app`, `core`, `network`, `web` + `checkers_godot` | English draughts. `network` is the checkers-specific layer over `p2p_transport` for WebRTC online play; `web` (`checkers_web`) is a wasm32 FFI wrapper driving the static front-end in `html/`. |
| `chess` | `app`, `core` + `chess_godot` | Standard chess: full rules (castling, en passant, promotion, check/mate/stalemate, draws) plus AI opponents; ggez app and Godot extension. |
| `chinese_checkers` | `app`, `core` | Chinese checkers on the classic 121-hole star board. |
| `mancala` | `app`, `core` | Mancala, the Western Kalah(6,4) variant. |
| `othello` | `.`, `othello_godot` | Othello with custom piece/board sprites and animations (ggez at the root, Godot extension as a member). |
| `scrabble` | `app`, `core` | Two-player Scrabble on the classic 15x15 board. |
| `canasta` | `app`, `core` | Canasta — rummy-style partnership card game: you + an AI partner vs two AI opponents. |

## Solitaire

| Project | Members | What it is |
|---------|---------|------------|
| `klondike` | `app`, `core`, `update_cards` + `klondike_godot` | Klondike solitaire. `update_cards` is a small CLI that fetches the CC0 card SVGs and records provenance in `docs/ASSETS_USED.MD`. |
| `spider_solitaire` | `app`, `core` | Spider solitaire; the Godot node lives in the separate top-level `rust/spider_godot` crate. |
| `spider_godot` | `.` | `SpiderCore` GDExtension node driving `spider_solitaire_core` for `godot/board_games`. |
| `tripeaks` | `app`, `core` + `tripeaks_godot` | TriPeaks solitaire. |
| `pyramid` | `app`, `core` | Pyramid solitaire. |
| `golf` | `app`, `core` | Golf solitaire. |
| `golf_kids` | `.` (+ `gui/`) | Kid-friendly Golf solitaire: face cards removed (Ace–Ten, 40-card deck), every instruction spoken via `tts_wrapper`. |

## Other games & puzzles

| Project | Members | What it is |
|---------|---------|------------|
| `tetris` | `app`, `tetris_core`, `tetris_godot` | The repo's namesake — `tetris_core` owns the logic; ggez app and Godot extension included in one workspace. |
| `peggle` | `app`, `core` | Peggle-style physics puzzle: pegs, ball physics, levels, scoring. |
| `racing` | `app`, `core` | Top-down 2D racing (ggez) with CC0 car sounds. |
| `tower_of_hanoi` | `app`, `core` | Tower of Hanoi puzzle. |
| `wine_glasses` | `app`, `core` | Wine-glasses flipping logic puzzle. |
| `marbles` | `app`, `core` | After Dark Marbles screensaver: marble physics through pins, lattice stacking. |
| `math_quiz` | `app`, `core` | Arithmetic quiz — addition and subtraction. |
| `platformer` | `platformer_core`, `platformer_godot` | Godot platformer; the core holds display-independent tile grid and level data — no ggez app. |
| `gba_rust` | `.` | A tiny Pong ROM for the Game Boy Advance, written with the `gba` crate. |
| `loss` | `.` (+ `gui/`) | A minimalist interpretation of Tim Buckley's "Loss" in ASCII art and egui. |

## Godot extensions & shaders

| Project | Members | What it is |
|---------|---------|------------|
| `example_godot_extension` | `.` | Bare-minimum Godot 4 GDExtension — copy this crate as the starting point for a new extension. |
| `crt_warp_shader` | `.` | `CrtWarp` node: CRT edge-warping (barrel distortion) ColorRect shader, configurable from the inspector. |
| `tv_static_shader` | `.` | `TvStatic` node: television-static ColorRect shader with three static variations. |
| `secure_password_store` | `core`, `secure_password_store_godot` | Secure credential storage for Godot 4 apps across desktop and Android (OS keychain). |
| `firebase` | — | Umbrella dir: `auth_godot` (a `FirebaseAuth` GDExtension node: email/password + anonymous sign-in, session persistence, token renewal) and `note_taker`. |
| `soundboard` | `.`, `soundboard_godot` | Melody-synthesis library (Twinkle Twinkle, All Star) plus a Godot extension. |
| `openrouter_chat` | `core`, `app`, `openrouter_chat_godot` | Chat client for the OpenRouter AI API: CLI app plus a Godot extension used by `godot/openrouter_chat`. |

## Networking & chat

| Project | Members | What it is |
|---------|---------|------------|
| `chat_firebase` | `.` (+ `gui/`) | Chat client backed by Cloud Firestore over its REST API, with Firebase Auth (email/password and anonymous sign-in). |
| `p2p_chat` | `.` (+ `gui/`) | Serverless peer-to-peer chat: mDNS LAN discovery plus direct TCP; no signalling/STUN/TURN/relay servers. |
| `p2p_transport` | `.` | Game-agnostic WebRTC P2P transport (Firestore signalling via `webrtc_firebase`, auth via `chat_firebase`); per-game crates own session prefix, channel label, wire codec. |
| `webrtc_firebase` | `.` | WebRTC data channel between two clients, using Cloud Firestore purely as the signalling database for the SDP/ICE handshake. |
| `sqlite_chat` | `. (egui_apps)` | Chat demo backed by a local SQLite file, switchable to Supabase via Diesel/SQLx or SeaORM. |

## Audio & voice

| Project | Members | What it is |
|---------|---------|------------|
| `microphone` | `.`, `ui`, `a4_virtual_mic` (+ `gui/`s) | Microphone input detection (cpal): enumerate devices, capture mono f32 audio, measure level/voice activity. `a4_virtual_mic` creates a virtual mic streaming a 440 Hz tone. |
| `speech_synthesis` | `.` | Offline text-to-speech: pure-Rust eSpeak NG port (22 050 Hz PCM/WAV) plus playback via rodio. |
| `tts_wrapper` | `.` (+ `gui/`) | The repo's preferred TTS: a `Speaker` trait over the OS `tts` crate with silent/recording fallbacks. |
| `sega_genesis_sound` | `.` | Docs + skeleton for Sega Genesis/Mega Drive sound hardware: YM2612 FM synth, SN76489 PSG, Z80 driver. |
| `stylophone` | `stylophone_core` | Hardware-independent DIY stylophone core: note→frequency, vibrato, glide, square-wave voice. |
| `straycat_wrapper` | `. (egui_apps)` | Wrapper around the straycat-rs UTAU resampler: parses a note sheet + oto.ini, renders per note, stitches one WAV. |
| `voicebank_creator` | `. (egui_apps)` | Create custom UTAU voicebanks: VCCV/Arpasing recitation lists, mic recording to WAV, oto.ini generation. |
| `audio` | — | Staging directory for audio-related libraries (`speech_distort`); not a workspace. |

## Tools & misc

| Project | Members | What it is |
|---------|---------|------------|
| `script-tools` | `.` | Rust replacements for the bulk logic in the bash scripts under `scripts/` (`cargo run --bin script-tools`). |
| `egui_apps` | virtual workspace | Aggregates the egui `gui/` crates from sibling projects (chat_firebase, note_taker, loss, microphone, p2p_chat, sqlite_chat, straycat_wrapper, tts_wrapper, voicebank_creator) so they build together. |
| `tetromino_sheet` | `.` | Generates the tetromino sprite-sheet PNGs committed next to the crate. |
| `rustdocs` | — | Generated `cargo rustdoc` JSON output checked in for reference (e.g. `chess_core.json`); not a crate. |
