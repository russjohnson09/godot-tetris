# Project Summary

`godot-tetris` is a Godot 4 game project that pairs a Godot front end with
Rust game-logic libraries exposed through a GDExtension. The repository also
contains a few side experiments built while testing the toolchain.

## Main components

- `godot-tetris/` — Godot project for Tetris. Uses `TetrisGodot.gdextension`
  to load the Rust extension and drives rendering from `node_2d.gd`.
- `rust/tetris/` — Cargo workspace with three crates:
  - `tetris_core` — framework-independent game rules (piece movement,
    rotation, wall kicks, collision, line clears, events).
  - `tetris_godot` — GDExtension bindings that connect `tetris_core` to Godot.
  - `app` — standalone `ggez` client that synthesizes a tone on line clears.
- `rust/othello/` — Rust logic (and placeholder Godot project `godot_othello/`)
  for an Othello/Reversi implementation.
- `rust/microphone/` — Cargo workspace with the `microphone` library
  (cpal-based input-device enumeration, mono capture and level/speech
  detection, with a demo binary) and `ui/` (`microphone_ui`), a simple
  terminal UI built on the library.
- `rust/tetromino_sheet/` — experimental tetromino sprite/data helper.
- `misc/fibonacci_lib/` — small shareable Rust library computing Fibonacci
  numbers, with documentation under `docs/`.

## Tooling

- Root `package.json` uses the `opencode-ai` npm package; `npm test` runs
  `node --test`.
- `.github/workflows/opencode-implement.yml` drives an automated "bot" that
  executes `IMPLEMENT.MD`, completing tasks in `BOT_TASKS.MD`.
- `README.md` / `SETUP.md` contain notes on running opencode and local Ollama
  models used during development.
