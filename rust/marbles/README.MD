# Marbles (After Dark screensaver)

A Rust implementation of the classic **After Dark Marbles** screensaver
(`MARBLES2.AD`, 1992, by Mike Overlin / Kevin McLeod, artwork by Igor
Gasowski) — the one people remember: colourful marbles drop through a
field of pins and magically stack at the bottom.

Reference: [Vortitron/after-dark](https://github.com/Vortitron/after-dark)
CSS recreation and the original module analysis in its
`all/modules/marbles.js`.

## How it works

- **Marbles drop** from the top at a random x position, already falling
  (~300 px/s) with a random sideways throw (up to ~450 px/s). By default
  one marble is in flight at a time, with a 0.4s pause between drops;
  both are configurable (`--max-concurrent`, `--delay`, or the `,/.` and
  `[`/`]` keys) — with several in flight they also bounce off each other.
- **Gravity** is ~900 px/s². Pins are lively (a marble leaves one at
  ~85% of its arrival speed); side walls return ~65%, the floor
  ~55%. The marble then rolls along the floor and bounces off any
  marbles already settled.
- **Magical stacking**: when a marble stops, it snaps to a lattice —
  the bottom row sits at x = 16n positions, each row above offset by
  half a marble and 14px up, nestled in the hollow between two below.
  A marble that stops on a pin (away from the pile) stays put.
- **Fixed-step physics**: the simulation advances in fixed 1/240s steps
  regardless of frame rate (frame time is accumulated and whole steps
  are run; the remainder carries over). Running a frame's leftover time
  as a smaller partial step made a marble at rest on the floor lift off
  for one substep every frame, resetting its stop timer — it sat frozen
  until the 30s give-up and no next marble was released ("marbles are
  stopping after just one").
- **Sensitive marbles**: one in nine is a smiley face. When it takes a
  hard knock it turns into the open-mouthed "shocked" face briefly
  (the module's `OH_SOUND` moment).
- **Redraw**: after 5 minutes (default) the screen clears and pins
  re-scatter. The pile also resets when it reaches the top.

## Run

Execute cargo commands from the repository root:

```bash
cargo run --manifest-path rust/Cargo.toml -p marbles_app
```

### Command-line options

```bash
cargo run --manifest-path rust/Cargo.toml -p marbles_app -- --pins lots --pin-size big --speed fast --delay 0.15 --max-concurrent 4 --fullscreen
```

| Option | Values | Default |
|--------|--------|---------|
| `--pins` | `none` \| `few` \| `many` \| `lots` | `many` |
| `--pin-size` | `xsmall` \| `medium` \| `big` | `big` |
| `--speed` | `slow` \| `medium` \| `fast` | `medium` |
| `--delay` | seconds between marble releases (float ≥ 0) | `0.4` |
| `--max-concurrent` | max marbles in flight at once (integer ≥ 1) | `1` |
| `--fullscreen` | start in fullscreen (toggle any time with `F`) | off |

### Keyboard controls

| Key | Effect |
|-----|--------|
| `1` / `2` / `3` | Pin count: few / many / lots |
| `4` / `5` / `6` | Pin size: x-small / medium / big |
| `F` | Toggle fullscreen (Esc leaves fullscreen before quitting) |
| `,` / `.` | Fewer / more marbles in flight at once (1–50) |
| `[` / `]` | Halve / double the delay between marble drops |
| `Space` | Pause / resume |
| `R` | Reset (clear pile, re-scatter pins) |
| `Esc` / `Q` | Quit |

## Layout

```
rust/marbles/
├── Cargo.toml          workspace: marbles_core + marbles_app
├── core/               marbles_core: simulation logic
│   └── src/
│       ├── lib.rs      crate root
│       ├── marble.rs   marble entity (types, smiley/shocked states)
│       ├── pin.rs      pin obstacles and sizes
│       └── simulation.rs  physics, pin scattering, lattice settling
└── app/                marbles_app (ggez front-end)
    └── src/
        └── main.rs     rendering, keyboard controls, CLI parsing
```

## Test

```bash
cargo test --manifest-path rust/Cargo.toml -p marbles_core
```

The core tests cover marble types and sensitivity, pin sizing,
pin scattering (count and non-overlap), and that marbles actually
drop and settle over simulated time — all headless.

## Credits

Original After Dark Marbles © 1992 Berkeley Systems Inc. Behaviour
and constants reconstructed from the module analysis in
[Vortitron/after-dark](https://github.com/Vortitron/after-dark)
(marbles.js). This Rust remake draws marbles procedurally (no original
artwork) with highlights and smiley faces.
