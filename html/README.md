# Checkers — static HTML front-end

A dependency-free static web build of the checkers game. All rules —
mandatory captures, forced multi-jumps, crowning, the greedy one-ply
AI — live in the shared Rust core (`rust/checkers/core`) compiled to
WebAssembly; the JavaScript here only renders the board and drives
input. No Godot, no server-side anything, no online play.

## Running it

Open `index.html` in a browser — it works straight from disk
(`file://`) because the engine is inlined as base64 in
`checkers.wasm.js`. Serving the folder statically works too; the page
then just instantiates `checkers.wasm` directly:

```bash
python3 -m http.server -d html 8000   # http://localhost:8000
```

## Playing

- Pick **Human** or **Computer** for each side, then **Start game**:
  human vs AI, human vs human, or AI vs AI (watch the engine play
  itself, one paced hop at a time).
- Dark moves first. Click a piece, then a highlighted square — gold
  dot = step, orange ring = jump. Captures are mandatory, so only
  pieces that may legally move are selectable.
- When a human plays Dark against the AI, the board flips so the
  human's pieces are at the bottom (same rule as the ggez app).
- **New game**/`Space` restarts, **Undo**/`U` takes back one hop,
  **Menu**/`Esc` returns to the side-picker.
- The core has no draw rule, so the page declares a draw on threefold
  position repetition to keep games from shuffling forever.

## Rebuilding the engine

The committed `checkers.wasm`/`checkers.wasm.js` come from
`rust/checkers/web` (a small `extern "C"` FFI wrapper over
`checkers_core`; build artifacts are committed so the page is usable
without a Rust toolchain). To rebuild after changing the core:

```bash
rustup target add wasm32-unknown-unknown   # one-time
./html/build.sh
```

## Files

| File | Role |
|------|------|
| `index.html` | menu + board markup |
| `style.css` | styling (palette mirrors the ggez app) |
| `checkers.js` | rendering, clicks, AI pacing, repetition draw |
| `checkers.wasm` | compiled `checkers_web` rules engine |
| `checkers.wasm.js` | same engine as base64 for `file://` use |
| `build.sh` | regenerates the two wasm artifacts |
