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
| tetris | `docs/screenshots/tetris.png` | Scale 3.2 → 1600px wide; uses `Image::to_pixels` padding for GPU alignment |
| klondike | `docs/screenshots/klondike.png` | |
| mancala | `docs/screenshots/mancala.png` | |
| checkers | `docs/screenshots/checkers.png` | |
| pyramid | `docs/screenshots/pyramid.png` | |
| golf | `docs/screenshots/golf.png` | |
| tripeaks | `docs/screenshots/tripeaks.png` | |
| scrabble | `docs/screenshots/scrabble.png` | |
| chess | `docs/screenshots/chess.png` | |
| chinese_checkers | `docs/screenshots/chinese_checkers.png` | |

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

Each game's screenshot is now stored under `docs/screenshots/<game>.png` (see `docs/SCREENSHOTS...`). The original location (`rust/<game>/screenshots/<game>.png`) still exists but is kept for reference.

```
docs/screenshots/tetris.png
docs/screenshots/klondike.png
docs/screenshots/mancala.png
docs/screenshots/checkers.png
docs/screenshots/pyramid.png
docs/screenshots/golf.png
docs/screenshots/tripeaks.png
docs/screenshots/scrabble.png
docs/screenshots/chess.png
docs/screenshots/chinese_checkers.png
docs/screenshots/othello.png
```

These paths are referenced in every game's README (e.g., `README.MD:37`, `README.MD:158`, etc.).

For a full regeneration of all screenshots, run:

```bash
cargo build --bin <binary>   # ensure up-to-date target/debug/<binary>
./scripts/update-ggez-screenshots.sh
# or simply:
build-scripts/capture-ggez-screenshots.sh
```

## Related Files

- `build-scripts/capture-ggez-screenshots.sh`
- `scripts/clean_crlf.py` — normalizes line endings across the repo (CRLF → LF)
- `docs/REDUCE_DUPLICATE_DEPS.MD` — shared-dependency strategy (see docs/)
