# stylophone

Workspace skeleton for the DIY stylophone described in
[`docs/STYLOPHONE_CREATION_PLAN.MD`](../../docs/STYLOPHONE_CREATION_PLAN.MD)
(repository root): a battery-powered, Pico-based (RP2040) instrument in the
spirit of the 1967 Dubreq original, with a metal touch-strip keyboard, a
buzzy square-wave tone, vibrato, glide, and a built-in speaker.

## Current state

| Path | What it is |
|---|---|
| `stylophone_core/` | Hardware-independent crate (`no_std` with default features off; `std` default for host tests) with no external dependencies. Host-testable today. |
| `firmware/` | **Not created yet** — the RP2040 binary (PIO I2S output to a MAX98357A amp, GPIO pad scan, ADC pots) is the next follow-up task in the plan. |

## `stylophone_core`

The synthesis chain from the plan, with no hardware dependencies:

- **Note → frequency** (`note.rs`) — equal temperament, A4 = 440 Hz,
  from either a MIDI number or a pitch name (`C4`, `F#4`, `Bb3`).
- **Note-sheet parsing** (`note.rs`) — the same tab-delimited
  `note<TAB>beats<TAB>lyric` format used by `rust/soundboard` (see its
  README), so sheets written for the soundboard parse unchanged here.
  This is what a future demo-song mode will play.
- **Vibrato** (`vibrato.rs`) — switchable triangle-wave pitch LFO,
  depth in cents (default 6 Hz / 35 cents, like the original's
  always-on wobble).
- **Glide** (`glide.rs`) — 10–30 ms portamento between notes
  (default 20 ms), monotonic with no overshoot.
- **Lowpass** (`lowpass.rs`) — one-pole filter whose cutoff can track
  the sounding pitch, rounding off the square wave's harshest edges.
- **Voice** (`voice.rs`) — all of the above wired together as a
  sample-at-a-time square-wave oscillator:
  `next_sample()` / `render(&mut [f32])`, silent until `note_on(hz)`,
  decaying to silence after `note_off()`.

```rust
use stylophone_core::{parse_note_sheet, Voice, VoiceConfig};

let notes = parse_note_sheet("A4\t1\nR\t0.5\nC5\t2\n")?;
let mut voice = Voice::new(VoiceConfig::default()); // 44.1 kHz, vibrato on
voice.note_on(notes[0].frequency_hz);
let mut buffer = [0.0f32; 512];
voice.render(&mut buffer);
```

Only `alloc` is used (for the `Vec` returned by parsing); there are no
external dependencies, so the crate is ready to drop into the future
`no_std` firmware crate unchanged.

## Testing

Execute all cargo commands from the repository root:

```sh
cargo test --manifest-path rust/stylophone/Cargo.toml
```

The host tests cover pitch conversion, note-sheet parsing (pitches,
rests, error line numbers), the vibrato bounds, glide convergence, the
lowpass step/DC response, and rendering a note through `Voice` —
none of which need audio hardware or a Pico.

## Follow-ups (from the plan)

1. PIO I2S (or PWM fallback) audio output + MAX98357A wiring.
2. A demo song note sheet (Space Oddity riff) playable by this core.
3. Full build documentation: parts, wiring, enclosure.
