# Marbles (After Dark screensaver) — Godot port

A Godot 4.7 re-creation of the classic **After Dark Marbles** screensaver
(`MARBLES2.AD`, 1992), mirroring [`rust/marbles`](../../rust/marbles) feature
for feature but built on **Godot's built-in 2D physics engine** instead of a
handwritten integrator: marbles are `RigidBody2D`s, pins/walls/floor are
`StaticBody2D`s, and Godot's solver handles gravity, bouncing, friction and
marble-on-marble collisions.

## How it works

- **Marbles drop** from the top at a random x, already falling (~300 px/s)
  with a random sideways throw (up to ~450 px/s). One marble is in flight at
  a time by default, with a 0.4s pause between drops; both are configurable
  (`--max-concurrent`, `--delay`, or the `,/.` and `[`/`]` keys) — with several
  in flight they bounce off each other via the physics engine. Up to **50
  marbles may be in flight at once**: `--max-concurrent` and the `,/.` keys
  are clamped to 1–50 (values above 50 behave as 50), matching the cap the
  Rust original (`rust/marbles`) applies to its `.` key; this port
  previously stopped at 16. Slots are reserved as soon as a marble is
  chosen to settle (see "Magical stacking"), so with many marbles aloft
  several stopping on the same physics tick cannot all freeze onto the
  same lattice slot.
- **Gravity** is 900 px/s² (set in `project.godot`: `physics/2d/default_gravity`
  and 120 physics ticks/sec). Bounciness is per-material and deliberately
  low: pins ~35% velocity return, walls ~40%, floor/marble ~30% (calmer than
  the Rust original's 85% and than an earlier 60%/65%/55% pass — with Godot
  combining the two bodies' materials by max, the higher values made marbles
  ping off pins, walls and the pile instead of coming to rest).
- **Pin density** matches the Rust port's settings (32800/28000/16400 px²
  per pin for few/many/lots — roughly 24/28/48 pins at 1024×768). Denser
  layouts wedged marbles between big pins high above the floor. Positions
  are randomized: each pin is jittered by up to ±25% of the grid spacing
  (plus a small per-row vertical shift) instead of sitting on a near-perfect
  lattice with ±4px jitter, and candidates are resampled to keep at least a
  marble-width of edge-to-edge clearance from neighbouring pins so marbles
  cannot wedge between two pins that jittered together. Rebuilding pins
  (resize, or `1`–`6`) produces a fresh layout.
- **Magical stacking**: when a marble stays below 100 px/s for a full 1s
  (i.e. it has effectively stopped moving, rather than merely slowing
  briefly), it freezes onto the same lattice as the Rust port — bottom row at
  x = 16n + 8, each row above offset by half a marble and 14px up, nestled
  in the hollow between two below — but only onto a slot *supported from
  below* (bottom row, or both marbles underneath present) within 24px. A
  marble that stops on a pin away from the pile keeps flying instead, so
  it rolls off and reaches the bottom rather than freezing mid-air; after
  a 30s give-up it settles wherever it ended up. Settled marbles remain
  frozen physics bodies, so later marbles bounce off the pile naturally.
- **Sensitive marble**: type 8 is a smiley face; when knocked hard
  (>120 px/s relative speed, via `body_entered`) it shows the shocked face for
  0.4s. Faces are drawn upright in `main.gd._draw()` regardless of body rotation.
- **Collision donks**: any contact faster than 90 px/s relative speed
  (marble↔marble, pins, walls, floor) plays a short synthesized "donk"
  — a pitch-dropping sine burst generated at runtime as an
  `AudioStreamWAV` (no audio asset needed), loudness scaled by impact,
  through a 6-player pool with a 45ms cooldown so rapid ricochets don't
  machine-gun. Tune `DONK_*` constants at the top of `main.gd`.

## Controls

| Key | Action |
|-----|--------|
| `1` / `2` / `3` | Pin count: few / many / lots |
| `4` / `5` / `6` | Pin size: xsmall / medium / big |
| `,` / `.` | Max marbles in flight − / + (clamped to 1–50) |
| `[` / `]` | Drop delay − / + (arms the spawn timer) |
| `Space` | Pause / resume |
| `R` | Reset (reload scene) |
| `F` | Toggle fullscreen (matched by physical key position too, so it works on non-US layouts) |
| `Esc` / `Q` | Leave fullscreen, else quit |

Command-line args (same names as the Rust app, via `--` user args in Godot):
`--pins none|few|many|lots`, `--pin-size xsmall|medium|big`,
`--speed slow|medium|fast` (sets `Engine.time_scale` 0.5/1.0/2.0 at startup
only; it is not shown in the HUD and cannot be changed with a key),
`--delay <seconds>`, `--max-concurrent <n>` (clamped to 1–50),
`--fullscreen`.

## Running

Open `project.godot` in Godot 4.7 and run the main scene, or headless:

```
godot --path godot/marbles -- --pins lots --max-concurrent 3 --fullscreen
# Dense pile-up: the maximum allowed in flight (also `--max-concurrent 50
# --delay 0 --quit-after ...` headless, to exercise spawning at the cap).
godot --path godot/marbles -- --pins lots --max-concurrent 50
```

The window is resizable (canvas_items stretch, expand aspect); pins and
walls rebuild on resize, matching the Rust app's behaviour. Settled marbles
keep their positions across a resize.

## Files

- `main.tscn` — root `Node2D` scene with HUD labels.
- `main.gd` — simulation management: pins/walls creation, spawn timer,
  settle-to-lattice logic, knock detection, input, CLI args, drawing.
  Marbles are spawned by instantiating `marble.tscn`, not built in code.
- `marble.tscn` — one marble as a scene: a `RigidBody2D` root (in the
  `marble` group, contact monitoring on, rotation locked, sleep off)
  with a `CollisionShape2D` child (circle radius 8) and its physics
  material (friction 0.25, bounce 0.3). Edit these in the scene editor
  for small tweaks — the shape/material sub-resources are shared by
  every instance, so one edit applies to all marbles.
- `marble.gd` (`MarbleBody`) — `RigidBody2D` subclass holding only the
  per-marble state (type, sensitivity, shocked timer, settle timers);
  attached to the root of `marble.tscn`.
- `project.godot` — Godot 4.7 project (1024×768, physics gravity 900,
  120 ticks/sec).

Note: marbles render as flat coloured circles with a highlight (and face for
the sensitive marble) drawn by `_draw()` rather than sprite textures, so the
project needs no art assets.
