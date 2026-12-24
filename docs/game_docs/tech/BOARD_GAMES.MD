# Technical Notes — Board Games

High-level implementation notes for the collection described in
`docs/game_docs/gdd/BOARD_GAMES.MD`.

## Stack

- **Godot 4** project at `godot/board_games/` — GDScript front-ends plus
  GDExtension nodes for each game's rules.
- **Rust workspace crates** under `rust/`:
  - `checkers/core` — English draughts rules; `checkers/network` —
    WebRTC/Firebase online play.
  - `klondike/core` + `klondike/klondike_godot` — Klondike rules and its
    `KlondikeCore` GDExtension node.
  - `spider_solitaire` + `spider_godot` — Spider rules and its
    `SpiderCore` GDExtension node.
  - `checkers/checkers_godot` — headless `CheckersCore` node owning
    rules state, paced greedy-AI playback, and network threads.
  - `firebase/auth_godot` — shared `FirebaseAuth` node (email/password,
    anonymous sign-in, anonymous → email/password account linking with
    refresh-token session in the OS secure store).

## Architecture

One project, many games behind `game_select.tscn` (the `run/main_scene`).
Each game is a sibling scene; Checkers is a copy of `godot/checkers`.

- **Signal-driven GDExtension pattern** — logic nodes are headless:
  they expose board queries and actions as `#[func]`s and emit signals
  (`state_changed`, `step_applied`, `game_over`, `net_status_changed`,
  `games_list_changed`, etc.). Godot scenes render the board, handle
  input, and react to signals — no drawing inside Rust.
- **Self-contained game scenes** — each solitaire game ships as one
  `board.tscn` (rules queries, board, top bar, game-over overlay) with an
  `*_android.tscn` variant where needed.
- **Shared assets** — card art comes from the common `assets/cards/`
  SVG set; `ui_theme.tres` provides shared styling; `FirebaseAuth` is
  instanced by both `main.tscn` and the game-select pages.
- **Android** — `export_presets.cfg` plus per-game Android scene
  variants; `checkers_godot`/`klondike_godot`/`spider_godot` use godot's
  `experimental-threads` binding feature on Android (same workaround as
  tetris/othello/platformer).

## Online play (Checkers)

`p2p_transport` (`rust/p2p_transport`) owns the game-agnostic
WebRTC transport — host/join handshake, message pump, session
naming, hosted-games list, rematch protocol, Firebase Auth helpers —
with Firestore purely as the signalling database (see
`docs/technical/online_play/P2P_ONLINE_PLAY.MD`). `checkers_network`
adds the checkers profile (`checkers_` prefix, `move` envelope
events, host=Light/joiner=Dark). `CheckersCore` paces AI moves and surfaces
everything to GDScript via signals, keeping network I/O off the main
thread.

## Audio

All SFX are pre-generated WAVs under `assets/audio/`, preloaded
by the `sound_player` scenes so a play call is only `play()` —
nothing is loaded or synthesized on the trigger path. For why
WAV over OGG here (mixer-thread CPU, not start latency) see
`docs/technical/GODOT_AUDIO_OGG_VS_WAV.MD`.

## Testing

- `cargo test --manifest-path rust/<game>/Cargo.toml -p <crate>` for
  each Rust crate (rules + network), e.g. `rust/checkers/Cargo.toml`,
  `rust/klondike/Cargo.toml`, `rust/chess/Cargo.toml`.
- Dependency-free headless GDScript tests in `tests/`, run with
  `godot --headless --path godot/board_games -s res://tests/test_*.gd`.

## Run

```
godot --path godot/board_games
```
