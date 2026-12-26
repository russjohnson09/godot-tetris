# TriPeaks Godot 3 headless integration test case

## Purpose

Verify that the Godot 3.6 TriPeaks proof of concept can load its main
scene, initialize the Rust GDNative rules library, build the card UI,
and exercise representative game and keyboard-control behavior on a
Raspberry Pi 3 without crashing.

## Keyboard controls

The game is playable without a mouse. The mouse cursor is hidden when
the main scene starts.

| Key | Action |
| --- | --- |
| Left/Right or Up/Down | Cycle through the currently legal tableau moves and the stock |
| Tab | Cycle forward through the same actions |
| Enter, keypad Enter, or Space | Play the selected card or draw the selected stock card |
| S | Draw from the stock directly |
| U or Backspace | Undo the previous move |
| N | Start a new randomly seeded game |
| Escape | Quit |

The selected action has a cyan border. Other playable tableau cards
remain yellow-highlighted. The same controls are shown at the bottom of
the game window, and the game-over panel repeats the new-game and quit
keys.

## Audio

Successful tableau-to-waste moves and stock draws play one of four
card-placement WAV variants. The sounds are Kenney Casino Audio samples
licensed CC0 and reused from the repository's board-games asset set.
Undo, new-game, and invalid actions do not play a placement sound.

The normal launcher uses Godot's ALSA audio driver instead of the dummy
driver. It prefers the Pi's HDMI output when that ALSA device is present.
Override these defaults when needed:

```sh
TRIPEAKS_AUDIO_DRIVER=Dummy ./run.sh       # no audio
TRIPEAKS_AUDIO_DEVICE=Default ./run.sh     # system default output
TRIPEAKS_AUDIO_DRIVER=PulseAudio ./run.sh  # PulseAudio output
```

## Recorded test environment

| Item | Value |
| --- | --- |
| Date | 2026-12-26 |
| Hardware | Raspberry Pi 3 Model B, 1 GB RAM |
| OS | Debian GNU/Linux 13 (trixie), aarch64 |
| Kernel | `6.18.65+rpt-rpi-v8` |
| Godot | `3.6.stable.official.de2f0f147`, Linux arm64 |
| Renderer | GLES2 through Xvfb, `llvmpipe (LLVM 19.1.7, 128 bits)` |
| Rust | `rustc 1.101.0 (4fe83d837 2026-12-22)` |
| Cargo | `cargo 1.101.0 (6b5fa4792 2026-12-16)` |
| Branch under test | `feat/raspberry-pi-godot-example` |

## How to run

From the repository root:

```sh
cd godot/tripeaks_godot3
./test.sh
```

`test.sh` performs three setup steps before running the test scene:

1. builds `rust/target/debug/libtripeaks_godot3.so` and copies it into
   `bin/` if the GDNative library is missing;
2. imports the SVG/PNG textures into Godot 3's `.import/` cache if the
   expected imported textures are missing;
3. launches `tests/test_runner.tscn` under `xvfb-run` with the GLES2
   video driver and dummy audio driver.

The test passes only if the process exits with status `0` and prints:

```text
ok - all tripeaks godot3 checks passed
```

## Covered behavior

The integration test performs 50 individual checks:

- `main.tscn` loads successfully.
- The `TriPeaksCore` GDNative node is present.
- The main scene builds its tableau UI after entering the scene tree.
- The tableau UI contains 28 cards.
- Stock and waste cards are visible after the initial deal.
- The seed label is hidden at the Pi-oriented 480 px width.
- The mouse cursor is hidden.
- The card sound player is created and ready.
- A deterministic game with seed 42 deals:
  - 18 peak cards,
  - 10 base-row cards,
  - 23 stock cards,
  - 28 remaining tableau cards.
- A fresh deal starts with zero moves, is neither won nor lost, can draw
  stock, and cannot undo before a move.
- `get_seed()` reports the seed passed to `new_game()`.
- The initial waste card exists, includes an SVG filename, and is face
  up.
- The first peak card starts covered and renders face-down.
- The first base-row card starts face-up.
- Clicking a covered peak card fails.
- Clicking stock succeeds, reduces the stock from 23 to 22, and
  increments the move counter.
- Undo after a stock draw succeeds, restores the stock to 23, and
  restores the move counter to zero.
- Keyboard selection actions are available after a fresh deal.
- The initially selected tableau card is visibly marked.
- Right and left arrow key events advance and reverse keyboard
  selection.
- Enter activates the selected keyboard action.
- A successful keyboard action assigns a pre-generated WAV card sound
  from the placement-variant set and starts playback.
- U undoes that keyboard action.
- S draws from the stock and starts card-sound playback.
- Backspace undoes the keyboard stock draw.
- Seed 42 has at least one legal tableau move.
- Every legal tableau move removes exactly one tableau card and is
  reflected in the move counter.
- Starting a new game with seed 77 updates `get_seed()`.
- Repeating seed 77 deals the same initial waste card.
- The main scene is freed and the test runner exits without a shutdown
  crash.

## Recorded result

The test was run after building the GDNative library and importing the
textures. It exited with status `0`.

Relevant output:

```text
Godot Engine v3.6.stable.official.de2f0f147 - https://godotengine.org
OpenGL ES 2.0 Renderer: llvmpipe (LLVM 19.1.7, 128 bits)

ok - main.tscn loads
ok - TriPeaksCore node present
ok - main scene builds tableau UI
ok - tableau UI contains 28 cards
ok - stock card is visible after deal
ok - waste card is visible after deal
ok - seed label is hidden at 480 px
ok - mouse cursor is hidden
ok - card sound player is ready
ok - peaks have 18 cards after deal
ok - base row has 10 cards after deal
ok - stock has 23 cards after deal
ok - 28 tableau cards remain
ok - move counter starts at 0
ok - fresh deal is playable
ok - stock can draw after deal
ok - cannot undo before any move
ok - get_seed reports the dealt seed
ok - waste top card present after deal
ok - waste card dictionary has SVG filename
ok - waste card is face up
ok - peak top starts covered
ok - covered peak renders face-down
ok - base card is face up
ok - click_peak on covered card fails
ok - click_stock draws a card
ok - stock shrinks on draw
ok - move counter increments on draw
ok - can undo after draw
ok - undo reverses the draw
ok - stock restored after undo
ok - move counter restored after undo
ok - keyboard selection actions available
ok - selected tableau card is visibly marked
ok - right arrow advances keyboard selection
ok - left arrow reverses keyboard selection
ok - Enter activates the selected action
ok - successful action assigns a card sound
ok - card sound is an imported WAV sample
ok - card sound uses a place variant
ok - successful action plays a card sound
ok - U undoes the keyboard action
ok - S draws from the stock
ok - stock draw plays a card sound
ok - Backspace undoes the stock draw
ok - at least one legal tableau move for seed 42
ok - each move removes a tableau card
ok - move counter tracks tableau moves
ok - get_seed updates on new game
ok - same seed deals same waste top
ok - all tripeaks godot3 checks passed
```

## Scope and limitations

This is a headless integration test. It verifies scene loading,
GDNative interop, deterministic rules behavior, basic UI construction,
keyboard-control logic, and clean shutdown. Because it runs through
Xvfb, rendering uses `llvmpipe` rather than the Raspberry Pi 3's
VideoCore IV GLES2 GPU. It therefore does not validate physical-display
performance, physical keyboard latency or key repeat behavior, audio
output, or thermal behavior.
