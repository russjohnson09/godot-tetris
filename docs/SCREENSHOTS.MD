# Screenshots of the ggez games

One screenshot per game written with [ggez](https://ggez.rs/), stored
next to each game in `rust/<game>/screenshots/` (also embedded in
each game's README). The PNGs are Git LFS files like every other
`*.png` in this repository (see `.gitattributes`).

| Game | Screenshot |
|---|---|
| Tetris | ![Tetris](../rust/tetris/screenshots/tetris.png) |
| Klondike Solitaire | ![Klondike Solitaire](../rust/klondike/screenshots/klondike.png) |
| Mancala | ![Mancala](../rust/mancala/screenshots/mancala.png) |
| Checkers | ![Checkers](../rust/checkers/screenshots/checkers.png) |
| Pyramid Solitaire | ![Pyramid Solitaire](../rust/pyramid/screenshots/pyramid.png) |
| Golf Solitaire | ![Golf Solitaire](../rust/golf/screenshots/golf.png) |
| TriPeaks Solitaire | ![TriPeaks Solitaire](../rust/tripeaks/screenshots/tripeaks.png) |
| Othello | ![Othello](../rust/othello/screenshots/othello.png) |

The ggez chat client (`rust/openrouter_chat/app`) is not a game and
has no screenshot here.

## How the screenshots are captured

Every ggez game app supports a `GGEZ_SCREENSHOT` environment
variable. In screenshot mode an app:

1. starts a game instead of the start menu (Tetris pre-settles a
   few demo pieces; Othello plays a few opening moves; Klondike
   hides the startup fun fact) and draws a few normal frames,
2. renders one frame into an off-screen RGBA `ScreenImage` instead
   of the window,
3. on the *next* frame encodes that image as PNG (ggez records all
   canvases of a frame into one command encoder and submits it as
   the frame ends, so reading pixels back in the same frame would
   return the still-empty texture), copies it out of ggez's
   filesystem to the requested path, and quits.

In normal play (variable unset) nothing changes.

## Regenerating

From the repository root:

```sh
build-scripts/capture-ggez-screenshots.sh
```

The script builds each game and runs it once with
`GGEZ_SCREENSHOT=<repo>/rust/<game>/screenshots/<game>.png`. It
uses Xvfb when `DISPLAY` is unset and a null ALSA device (headless
shells have no sound card), and fails if any PNG is missing or
empty. To capture a single game by hand, e.g. Mancala:

```sh
cd rust/mancala
GGEZ_SCREENSHOT=$PWD/screenshots/mancala.png cargo run --bin mancala
```

Two game-specific notes the script handles:

- **Tetris (ggez 0.9):** `Image::to_pixels` in ggez 0.9 does not pad
  texture rows to the GPU-required 256-byte alignment, so PNG
  read-back panics unless the window width is a multiple of 64px.
  Tetris is therefore captured at scale `3.2` (1600px wide) rather
  than its default 500px. ggez 0.10 (the other games) pads
  correctly.
- **Othello assets are Git LFS files.** A clone made without LFS
  contains text pointer files in `rust/othello/assets/`, which fail
  to decode at startup. The script runs `git lfs pull` for them
  when needed (or delete the pointers and generate them with the
  `generate_assets`/`generate_sounds` bins — see
  `rust/othello/README.MD`).

## Godot checkers mobile screenshots

`godot/checkers` also has screenshots at phone sizes
(`1080x2400` portrait and `2400x1080` landscape — the same
phone rotated), captured under `godot/checkers/screenshots/mobile-<size>/`:
start menu, local game and the online popup (top, sign-in
bottom, sign-up bottom; the portrait set has no separate
sign-in-bottom shot because the form fits there without
scrolling). They exist to catch mobile layout regressions
(clipped text, unreachable popup fields, board/HUD overlap in
the `expand` stretch modes of `project.godot`) without a device
or emulator. Unlike the ggez PNGs above they are **not
committed**: `godot/checkers/screenshots/` is git-ignored (see
`godot/checkers/.gitignore`), so a new capture is reviewed by
opening the images rather than in a plain diff.

On demand in CI, `example_workflows/capture-godot-checkers-mobile-screenshots.yml`
(copy it into `.github/workflows/`, then run it manually; it is
`workflow_dispatch` only) runs the same capture script, uploads
the PNGs as the `godot-checkers-mobile-screenshots` workflow
artifact, and posts a link to that artifact to Slack (needs the
`SLACK_BOT_TOKEN` secret).

Regenerate them locally (deterministic, offline — see the harness
notes) from the repository root with:

```sh
godot/checkers/tools/capture-mobile-screenshots.sh
```

The script builds the `checkers_godot` extension, imports the
project and runs `tools/capture_mobile_screenshots.tscn`,
which instances the real main scene, drives it to each screen
and saves the viewport. The full shot list, the review
checklist and the current baseline observations (e.g. in
portrait the fixed-position board leaves the lower screen
empty; in landscape it sits left of centre) are documented in
`godot/checkers/README.md`, "Mobile screenshots".
