# BPM Tapper — Godot

A minimal Godot 4 tap-tempo tool: **one big TAP button**, press it in
time with the music, and the beats-per-minute is shown on screen.

There is no Rust GDExtension and no art assets — the whole
project is a few GDScript/scene files plus one `tap.wav` sound,
following the pure-GDScript
pattern of [`../ui_examples`](../ui_examples/README.MD) and
[`../marbles`](../marbles/README.MD).

## How the BPM is calculated

Exactly as specified, with no interval averaging or smoothing:

```
BPM = (taps in the last 5 seconds) × 12
```

(12 = 60 seconds ÷ the 5-second window.) The window is a sliding one:
every frame, taps older than 5 seconds are dropped
(`beat_tracker.gd: prune()`, a tap exactly 5s old no longer counts),
so the reading is always the count inside the trailing 5 seconds.

Consequences worth knowing:

- The **first tap reads 12 BPM** (1 × 12) and the number climbs as
  you tap — it settles at the true tempo after roughly 5 seconds of
  steady tapping. The line under the readout shows the live count
  (`N taps in last 5s × 12`) so the arithmetic is always visible.
- **Stop tapping and the BPM decays to 0**, one tap expiring every
  frame as it crosses the 5-second boundary, instead of freezing on
  the last reading.
- Tapping faster than the beat still works out: e.g. 10 taps inside
  any 5-second window reads 120 BPM whether they were evenly spaced
  or not.

## Controls

| Input | Action |
|---|---|
| Tap / click the **TAP** button | Register one beat |
| `Space` | Register one beat (desktop/keyboard) |

The button is at least 280×180px, expands to fill the leftover
vertical space, and is given `FOCUS_NONE` so Space cannot both
activate a focused button and fire the keyboard handler (which
would double-count one press). The project uses `canvas_items`
stretch with `expand` aspect and sensor orientation
(`project.godot`), so the same scene fills a desktop window or a
portrait/landscape phone.

## Running

Open `godot/bpm/project.godot` in Godot 4.8 and run the main scene,
or headless:

```bash
godot-4 --headless --path godot/bpm --quit-after 30   # smoke-run the scene
```

On Ubuntu the binary is `godot-4` (see `OPENCODE_RUN_GODOT.MD` at the
repo root); elsewhere use your `godot` executable.

## Tests

The counting logic is split from the UI (`BeatTracker` takes explicit
timestamps) so it can be checked headlessly with synthetic times:

```bash
godot-4 --headless --path godot/bpm --import   # once, registers the BeatTracker class
godot-4 --headless --path godot/bpm -s res://tests/test_beat_tracker.gd
```

`tests/test_beat_tracker.gd` covers the tracker (empty window, 1 tap,
10 taps = 120 BPM, the exact 5s expiry boundary, full decay, reset)
and the live scene (readout starts at 0, ten taps show 120, the
count line, Space-as-tap). It exits non-zero on any failure.

## Files

- `main.tscn` — the whole UI as a scene: full-rect `Control` root,
  title, the large BPM readout, the taps-count line, the TAP button
  and a hint label. Edit sizes/text here in the scene editor.
- `main.gd` — wires the button (and Space) to the tracker and
  refreshes the readout every frame so expired taps decay the BPM.
- `beat_tracker.gd` (`BeatTracker`) — the counting rule itself:
  append tap timestamps, prune those outside the last 5 seconds,
  `bpm = count × 12`. No engine UI dependencies.
- `tests/test_beat_tracker.gd` — headless checks (see above).
- `project.godot` — Godot 4.8 project, 480×800 base viewport,
  `gl_compatibility`, touch emulation on.

No `export_presets.cfg` is included (same as `godot/marbles` and
`godot/ui_examples`); add a preset in the editor if you want to
export it.
