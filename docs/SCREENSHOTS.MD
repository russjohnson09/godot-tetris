# Screenshots

This document describes how the screenshot images used throughout the repository are generated and where they live.

## How They Are Produced

All ggez game screenshots are regenerated automatically by:

```bash
build-scripts/capture-ggez-screenshots.sh
```

The script builds each ggez binary in its workspace and runs it once with the environment variable `GGEZ_SCREENSHOT` pointing at an output PNG path, capturing one frame per run (headless via `xvfb-run -a -s "-screen 0 1728x2200x24"` when no display is available).

### Games Covered (ggez)

| Game | Output Path | Notes |
|---|---|---|
| tetris | `rust/tetris/screenshots/tetris.png` | Scale 3.2 → 1600px wide; uses `Image::to_pixels` padding for GPU alignment |
| klondike | `rust/klondike/screenshots/klondike.png` | |
| mancala | `rust/mancala/screenshots/mancala.png` | |
| checkers | `rust/checkers/screenshots/checkers.png` | |
| pyramid | `rust/pyramid/screenshots/pyramid.png` | |
| golf | `rust/golf/screenshots/golf.png` | |
| tripeaks | `rust/tripeaks/screenshots/tripeaks.png` | |
| scrabble | `rust/scrabble/screenshots/scrabble.png` | |
| chess | `rust/chess/screenshots/chess.png` | |
| chinese_checkers | `rust/chinese_checkers/screenshots/chinese_checkers.png` | |

## Othello (Git LFS)

Othello's sprites/sounds (`*_board.png`, `*_sound.wav`) are Git LFS files. A clone made without LFS contains text pointer files that fail to decode at startup. Run:

```bash
git lfs pull --include="rust/othello/assets/*" --exclude=""
```

before re-running this script.

## Regenerate All

Run from the **repository root**:

```bash
cargo build --bin <binary>   # ensure up-to-date target/debug/<binary>
./build-scripts/capture-ggez-screenshots.sh
```

Or simply invoke the script — it handles building all games listed above.

## Where Screenshots Live

Each game's screenshot is stored under `rust/<game>/screenshots/<game>.png`, as produced by `build-scripts/capture-ggez-screenshots.sh`. The paths for the ggez games covered above:

```
rust/tetris/screenshots/tetris.png
rust/klondike/screenshots/klondike.png
rust/mancala/screenshots/mancala.png
rust/checkers/screenshots/checkers.png
rust/pyramid/screenshots/pyramid.png
rust/golf/screenshots/golf.png
rust/tripeaks/screenshots/tripeaks.png
rust/scrabble/screenshots/scrabble.png
rust/chess/screenshots/chess.png
rust/chinese_checkers/screenshots/chinese_checkers.png
rust/othello/screenshots/othello.png
```

These paths are referenced in every game's README (e.g., `README.MD:37`, `README.MD:158`, etc.).

For a full regeneration of all screenshots, run:

```bash
cargo build --bin <binary>   # ensure up-to-date target/debug/<binary>
build-scripts/capture-ggez-screenshots.sh
```

## Godot board games (CI job summary)

The `Godot headless tests` job (`.github/workflows/godot-tests.yml`)
captures deterministic screenshots of `godot/board_games` as part of
every PR run:

- `godot/board_games/tools/capture_klondike_screenshots.tscn`/`.gd`
  instances `klondike/board.tscn`, drives `KlondikeCore` through a
  fixed-seed sequence (fresh deal → waste draws + picked card → win
  overlay via `debug_one_move_from_win()`), and writes
  `01-new-game.png`, `02-in-progress.png`, `03-game-over.png` under
  `godot/board_games/screenshots/ci/` (git-ignored). Config via
  `KLONDIKE_SCREENSHOT_SIZE` / `KLONDIKE_SCREENSHOT_DIR` /
  `KLONDIKE_SCREENSHOT_SEED`.
- The job uploads the PNGs as the `godot-board-games-screenshots`
  artifact and publishes them to the `ci-screenshots` branch at
  `runs/<run_id>/board-games/` via the Contents API (git push would
  route `*.png` through Git LFS, leaving pointer text at the raw
  URL). The job summary embeds the resulting
  `raw.githubusercontent.com` URLs — `data:` URIs are stripped by
  GitHub's sanitizer, so a hosted URL is the only way to show images.
- Captures run under Xvfb + `--rendering-driver opengl3`, not
  `--headless` (the dummy driver returns empty viewport images).
- PRs that change the board_games UI should also post these
  screenshots as PR comments (see AGENTS.MD "UI screenshots in PRs").

Local run (needs `klondike_godot` built and Xvfb):

```bash
xvfb-run -a -s "-screen 0 1480x1000x24" godot \
  --rendering-driver opengl3 --audio-driver Dummy \
  --resolution 1280x800 --path godot/board_games \
  res://tools/capture_klondike_screenshots.tscn
```

## Screenshot preview

### Tetris
![alt text](../rust/tetris/screenshots/tetris.png)

## Recorded media snapshots (`docs/screenshots/`)

`record-assets.yml` also produces a snapshot PNG and an MP4 per Rust
ggez game (artifact `rust-assets`). Copies of that media live under
`docs/screenshots/` as `rust_<game>.png` / `rust_<game>.mp4`:

- `rust_*.png` files are committed and stored via Git LFS (the `*.png`
  rule in `.gitattributes` already covers them).
- `rust_*.mp4` files are **not tracked** — `/docs/screenshots/*.mp4`
  in `.gitignore` keeps them local-only. They exist only as workflow
  artifacts (14-day retention) and in local checkouts.

There is no automated sync from the workflow artifacts into
`docs/screenshots/` yet; copy them down from the run's `rust-assets`
artifact when they need refreshing.