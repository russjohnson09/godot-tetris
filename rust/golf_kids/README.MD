# Golf Kid-Friendly (terminal + GUI + spoken instructions)

A kid-friendly version of Golf Solitaire (`rust/golf/`), played in
the terminal or with a ggez GUI, with every instruction **spoken aloud
through the `tts_wrapper` library** — the repo's preferred
text-to-speech library and a wrapper around the
[`tts`](https://crates.io/crates/tts) crate
(OS voices: SAPI/WinRT on Windows, AVFoundation/AppKit on macOS,
Speech Dispatcher on Linux, JNI on Android).

Every instruction is also printed, so the game works quietly (and
testably) on a machine with no speech service: `tts_wrapper`'s
`best_effort_speaker()` speaks through the OS voices when one is
available and otherwise stays silent while the text remains on
screen.

## What changed for kids

- **No face cards.** Jacks, Queens, and Kings are removed from the
  deck entirely: Ace through Ten only, 40 cards
  (`golf_core::GolfConfig::kid_friendly()`, `max_rank: 10`).
- **Ace wraps on Ten** (and Ten on Ace), so the ends of the number
  line join up like a clock.
- **One forgiving redeal**: when the stock runs out, the middle pile
  can be turned back into a new draw pile once, instead of the game
  ending.
- **Spoken, concrete instructions**: the game names cards by their
  spoken words ("seven of hearts"), says exactly which pile can move
  right now, and explains refused moves in numbers ("Pile 1 shows
  the two of hearts. The middle card is the six of spades. A card can
  move only when the numbers are one apart…") with a hint to a pile
  that can move.

Otherwise the rules are standard Golf: four face-up piles of seven,
move a pile top onto the middle card when it is one rank higher or
lower, draw from the stock when stuck, clear all four piles to win.
See [`rust/golf/README.MD`](../golf/README.MD) for the full rules and
`golf_core` API.

## Run

Execute cargo commands from the repository root:

### Terminal version

```bash
cargo run --manifest-path rust/golf_kids/Cargo.toml                      # fresh deal, spoken instructions
cargo run --manifest-path rust/golf_kids/Cargo.toml -- --seed 7          # reproducible deal
```

| Type | Effect |
|---|---|
| `1`–`4` | Move that pile's top card onto the middle card |
| `d` | Draw a stock card (or redeal once when the stock is empty) |
| `u` | Undo the last move |
| `n` | New game |
| `h` | Hear the instructions again |
| `q` | Quit |

### GUI version

```bash
cargo run --manifest-path rust/golf_kids/Cargo.toml --bin golf_kids_gui
```

The GUI version plays the same kid-friendly Golf with mouse controls
and spoken instructions displayed on screen:

| Action | Effect |
|---|---|
| Click a gold pile | Move its top card onto the middle card |
| Click draw pile | Draw a card (or redeal once when empty) |
| `Space` / `d` | Draw a card |
| `u` | Undo the last move |
| `n` | New game |
| `h` | Hear the instructions again |
| `Esc` / `q` | Quit |

On Linux, building needs the Speech Dispatcher client headers for
the upstream `tts` crate (`sudo apt install libspeechd-dev`), and
speaking needs the `speech-dispatcher` daemon running. Without the
daemon the game still runs — instructions print instead of speaking.
Windows/macOS need no extra packages.

## Layout

```
rust/golf_kids/
├── Cargo.toml          golf_kids_app (binaries: golf_kids, golf_kids_gui)
├── src/
│   ├── lib.rs          library root (exports instructions module)
│   ├── main.rs         terminal loop: board, typed commands, announce()
│   └── instructions.rs pure spoken-text builders (welcome, turn hints,
│                       move/draw/win/loss wording) + unit tests
└── gui/
    └── src/
        ├── main.rs     ggez GUI: mouse/keyboard input, TTS announcements
        ├── layout.rs   window geometry, card positions, hit tests
        └── render.rs   drawing: cards, piles, instructions, game-over panel
```

The game logic itself lives in `golf_core` (`rust/golf/core/`), the
spoken output in `rust/tts_wrapper/`.

## Test

```bash
cargo test --manifest-path rust/golf_kids/Cargo.toml
cargo test --manifest-path rust/golf/Cargo.toml -p golf_core
```

The `golf_kids` tests assert on the exact instruction wording without
needing audio hardware; the `golf_core` tests cover the kid deck
(40 cards, no face cards) and Ace↔Ten wrap-around.
