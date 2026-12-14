# Porting going-digital/Talkie to Rust — research findings

Date: 2026-12-14
Task: research what would be necessary to port
<https://github.com/going-digital/talkie#introduction> to Rust.
This is research only; no Rust Talkie code was added.

## TL;DR

A Rust port is very feasible because the decoder core is tiny
(`Talkie/talkie.cpp` is 6.7 KB). The work is mostly *separation*,
not DSP invention:

1. Extract the bit reader + TMS5220 LPC lattice filter from the
   Arduino timer/PWM plumbing into a pull-based, state-owned Rust
   decoder (`&[u8]` in, `i16` samples out).
2. Extract one or more vocabularies from the `.ino` examples into
   byte-array constants (or blobs) — they are currently C arrays
   interleaved with Arduino sketches.
3. Decide the licensing story first (see below): the upstream
   headers say GPLv2 and there is no `LICENSE` file in the repo.

The optional encoder (`Talkie/encoder/freemat/*.m`) is a separate,
larger DSP project and is *not* needed to play existing Talkie data.

## What Talkie is

Talkie is a software implementation of the Texas Instruments
TMS5220-family LPC speech synthesis architecture (late
1970s/early 1980s), as used in Speak & Spell, the TI-99/4A Speech
System, the Acorn BBC Speech Synthesiser, Atari arcade games, etc.
It speaks a **fixed vocabulary** of pre-encoded words; contradicting
its "speech library" name, it has no text-to-phoneme or rules-based
infinite vocabulary (the upstream README lists that only as a future
plan). Sample rate is 8000 Hz (`#define FS 8000`).

Repository layout (upstream `master`, verified via the GitHub API):

| Path | Size | Role |
| --- | --- | --- |
| `Talkie/talkie.h` | 435 B | `Talkie` class: `say(uint8_t*)`, bit-reader state |
| `Talkie/talkie.cpp` | 6.7 KB | Decoder tables, frame parser, AVR ISR synth |
| `Talkie/examples/_1_Getting_Started/` | 4.0 KB | Tiny starter example (8 words) |
| `Talkie/examples/Vocab_US_Clock/` | 21 KB | Small female US voice, 35 words (time) |
| `Talkie/examples/Vocab_US_TI99/` | 161 KB | Deep male US voice, TI-99/4A data |
| `Talkie/examples/Vocab_US_Male(_Large)/` | 87/256 KB | Male US aeronautics voices |
| `Talkie/examples/Vocab_UK_Acorn/` | 86 KB | UK male voice (Kenneth Kendall), home-computing words |
| `Talkie/examples/Vocab_Soundbites/`, `_2_Voltmeter/` | 15/14 KB | Extra examples |
| `Talkie/examples/Demo_Toms_Diner/` | 121 KB | Compressor demo with music data — not a speech vocabulary |
| `Talkie/encoder/freemat/*.m` | ~0.3–5 KB each | Work-in-progress Freemat encoder (analysis → TMS bitstream) |

## How the upstream decoder works

Understanding these exact semantics is the porting surface:

- **Blocking decode loop (`say`)**: `say(data)` sets a bit pointer,
  then repeatedly decodes one frame and calls Arduino `delay(25)`
  — i.e. one frame every 25 ms (40 frames/s, 200 samples per frame
  at 8 kHz) — until a stop frame. Output hardware is configured on
  first call: Timer2 as 62.5 kHz PWM on digital pin 3, Timer1
  compare interrupt at exactly `F_CPU / 8000` Hz.
- **Bit reader (`rev` + `getBits`)**: TI speech ROMs were serial,
  so each stored byte is bit-reversed before use. `getBits(n)`
  (n ≤ 6 in practice) reads across byte boundaries from one or two
  reversed bytes. There is no bounds checking: `pgm_read_byte`
  past the end of an array is the caller's problem to avoid; the
  stop frame is the real terminator.
- **Frame format** (all fields MSB-first after reversal):
  - `energy`: 4 bits via `tmsEnergy[16]`.
    - `0` → rest frame (silence for this frame).
    - `15` → stop frame: zero energy and all coefficients, end.
    - otherwise: `repeat`: 1 bit; `period`: 6 bits via
      `tmsPeriod[64]` (0 = unvoiced/noise excitation).
  - If `repeat == 0`, coefficients follow and are looked up in
    tables: K1/K2 5 bits each (`tmsK1[32]`, `tmsK2[32]`), K3–K7
    4 bits each (`tmsK3..tmsK7[16]`), K8–K10 3 bits each
    (`tmsK8..tmsK10[8]`). If `period != 0` (voiced), K5–K10 are
    also present; unvoiced frames carry only K1–K4.
  - If `repeat == 1`, the previous coefficients are reused with
    the new energy/period (the common steady-vowel case).
- **Per-sample synth (Timer1 ISR)**: 10th-order LPC lattice
  filter. Voiced excitation is a 41-entry `chirp[]` impulse
  (scaled by energy, indexed by a period counter that wraps at
  `synthPeriod`); unvoiced excitation is a 16-bit LFSR
  (`rand = (rand >> 1) ^ ((rand & 1) ? 0xB800 : 0)`, then
  `u10 = ±synthEnergy` from the *updated* low bit — order
  matters). Forward path `u9..u0`, clamp `u0` to
  `[-512, 511]` (10-bit), reverse path updates state `x0..x10`,
  PWM byte is `(u0 >> 2) + 0x80`.

## What a Rust port must change

### 1. Cut the Arduino/AVR coupling (required)

- `pgm_read_byte(ptr)` → plain slice indexing `data[i]`.
- `delay(25)` per frame → frame = 200 samples at 8 kHz in a
  pull model (see API sketch below).
- `pinMode`, `TCCR1/2`, `TIMSK`, `ISR(TIMER1_COMPA_vect)`,
  `OCR2B` PWM → delete from the core. Output becomes an
  added-later adapter (WAV writer for desktop/tests; PWM/DAC
  driver behind a feature on embedded).
- File-scope globals (`synthEnergy`, `synthK1..K10`, static ISR
  state `x0..x10`, `synthRand`, `periodCounter`) → fields of one
  `Tms5220` struct. This also fixes the upstream quirk that two
  `Talkie` objects would share synth state.

### 2. Integer semantics (required, easy to get subtly wrong)

- C++ relies on integer promotion: e.g. `((int16_t)synthK10 * x9) >> 7`
  is computed in `int`, then assigned back to `int16_t` with
  wraparound narrowing. In Rust, compute in `i32` and use
  `as i16` casts (defined truncation) rather than `i16`
  arithmetic, which panics on overflow in debug builds.
- Tables: `tmsK1/tmsK2` contain values like `0x82C0` stored in
  `int16_t` (negative when read signed); `tmsK3..K10` contain
  `int8_t` values like `0x92`. Transcribe them as
  `0x82C0_u16 as i16` / `0x92_u8 as i8` bit patterns, or as the
  equivalent negatives — never as positive `i16` literals > 32767.
- `rev()` is a fixed 3-step bit permutation; in Rust use
  `u8::reverse_bits()` — identical result, one instruction.

### 3. Bit reader bounds (required improvement)

Keep `rev`/`getBits` semantics bit-for-bit, but make the reader
fallible: reading past the end should end synthesis cleanly
(return `None`/stop) instead of the C++ out-of-bounds read.
Well-formed Talkie data always ends with the energy-15 stop
frame, so EOF handling only matters for truncated/corrupt input.

### 4. Vocabulary data extraction (required for usable output)

Words in the examples look like:

```cpp
uint8_t spON[] PROGMEM = {0x65, 0x4A, 0xEA, ...};
voice.say(spON);
```

A small extractor script (Python is fine; a Rust tool is also
easy) should:

- parse `uint8_t spNAME[] PROGMEM = {...};` arrays out of a
  chosen `.ino` file, skipping `//`-commented arrays;
- emit one Rust file per vocabulary (`pub static SP_ON: &[u8] = &[0x65, ...];`)
  or a single concatenated blob + offset table if size matters;
- preserve the stored byte order exactly — do *not* un-reverse
  bytes in the extractor, because the decoder's `rev()` expects
  the ROM order.

Start with `_1_Getting_Started` (8 tiny words) or `Vocab_US_Clock`
(35 words) for tests; add TI99/Acorn/Large vocabularies only as
needed, since each is tens of KB of source.

### 5. Optional later: encoder

`Talkie/encoder/freemat/` contains a work-in-progress chain:
`autocorrelate.m`, `levinsonDurbin.m`, `pitchRefine.m`,
`lpcQuantise.m` (quantises to the same TMS tables above),
`lpcSynth.m`, `romgen.m`/`bitEmit.m`, plus a 2 MB sample WAV.
Porting *that* to Rust (autocorrelation LPC analysis, pitch
tracking, quantisation, bit packing) is a DSP project of its own
and upstream itself calls the quality not-yet-satisfactory.
It is only needed to encode *new* recordings; playing the
bundled vocabularies does not need it.

## Suggested Rust API shape

A `no_std`-friendly core with no allocation and no I/O, matching
how this repo's other cores are structured:

```rust
pub struct Tms5220<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_pos: u32,
    // current frame: energy, period, k1..k10,
    // chirp index, period counter, lfsr, lattice state x0..x10,
    // samples_left_in_frame: u16,
}

impl<'a> Tms5220<'a> {
    pub fn new(data: &'a [u8]) -> Self { /* ... */ }
}

impl Iterator for Tms5220<'_> {
    type Item = i16; // 8 kHz mono; scale the 10-bit clamp << 6
    fn next(&mut self) -> Option<i16> { /* one lattice step */ }
}

/// Convenience: render a whole word to samples (host/tests).
pub fn synthesize(data: &[u8]) -> Vec<i16> { Tms5220::new(data).collect() }
```

Desktop playback (rodio/cpal, as in `rust/tts_wrapper`), embedded
PWM/DAC output, and WAV-file dumping are adapters on top of this
iterator, not part of the core.

## Licensing — decide this first

- `talkie.h`, `talkie.cpp`, the examples, and the encoder scripts
  all carry `Copyright 2011 Peter Knight … GPLv2` headers.
- The GitHub API reports **no license file** for the repo
  (`GET /repos/going-digital/Talkie/license` → 404); the GPLv2
  notices are in the source headers.
- Translating the decoder/tables and redistributing the encoded
  vocabularies in Rust would normally create a GPLv2 derivative
  work. That is fine for an open-source/GPL release, but it is a
  gating question for closed or commercial use. (This section is
  engineering research, not legal advice.)
- Vocabulary *provenance* varies per README: Acorn ROM data
  (voiced by Kenneth Kendall), TI-99/4A ROM data, and two
  "unknown origin" ROM serials; the `Demo_Toms_Diner` data wraps
  a commercial Suzanne Vega recording and should not be reused.
  Even setting code licensing aside, reusing ROM-extracted speech
  data has its own rights questions.
- Clean-room alternative: implement the TMS5220 algorithm from
  TI's published documentation / emulator references rather than
  transliterating Talkie. MAME's device emulation
  (`tms5220.cpp`, BSD-3-Clause) is a useful cross-check, but
  copying its tables/code wholesale just swaps one license for
  another process. Third-party data you recorded and encoded
  yourself avoids the ROM-data issue entirely (but needs the
  encoder, above).

## What already exists in Rust?

- crates.io searches for `tms5220` / `tms5200` return **no
  TMS5220-compatible crate** (checked 2026-12-14). Adjacent hits
  (`pipit`, `oxideav-g728`, `lac`, …) are unrelated LPC codecs
  with different bitstreams — useful as code-reading references
  for lattice/LPC idioms, not drop-in decoders.
- This repo's `rust/tts_wrapper` uses OS text-to-speech voices;
  Talkie would instead give a tiny, deterministic,
  fixed-vocabulary retro voice — a different tool, complementary
  rather than a replacement.

## Testing plan for a future port

1. **Golden samples**: render `_1_Getting_Started` words
   (`spON`, `spIS`, …) and compare sample-for-sample against a
   reference: either the upstream C++ compiled for host with
   Arduino stubs (`delay`/pins/timers as no-ops, ISR body called
   manually), or careful hand-transcription of the ISR math.
2. **Frame-level unit tests**: rest frame (energy 0 → silence),
   stop frame (energy 15 → end + zeroed coeffs), repeat frame
   (coeffs held, energy/period updated), unvoiced frame
   (period 0 → LFSR path, K5–K10 *not* consumed), voiced frame
   with period > chirp length (excitation 0 past `chirp[41]`).
3. **Robustness**: truncated data (EOF mid-frame) ends cleanly;
   output always within the 10-bit clamp scaled to `i16`.
4. **Listen check**: dump a WAV per word (as `synthesize` above)
   and verify intelligibility by ear before wiring any playback.

## Effort estimate

| Piece | Estimate | Notes |
| --- | --- | --- |
| Core decoder (bit reader + tables + lattice Iterator) | 1–3 days | Small, but integer-semantics care is the whole job |
| Vocab extractor script + 1 vocabulary wired up | ~0.5 day | Regex/brace matching over `.ino` arrays |
| Golden tests vs host-stubbed C++ reference | 0.5–1 day | Stub Arduino.h/avr headers |
| Desktop playback adapter (rodio) | ~0.5 day pattern-copy | Same shape as `tts_wrapper` |
| Embedded PWM/DAC adapter | separate project | Timer/PWM HAL differs per board |
| Freemat encoder port | separate project (days–weeks) | Only for making new data |

The long pole is not code volume; it is (a) the GPL/data-rights
decision and (b) matching sample-exact behaviour.

## Recommended path (if pursued)

1. Decide distribution intent (GPL-OK vs clean-room) and pick a
   vocabulary whose data you're comfortable shipping
   (start: `_1_Getting_Started` or `Vocab_US_Clock`).
2. Create `rust/talkie/` following this repo's core+app pattern:
   `talkie_core` (`no_std` decoder + tables + tests) and a thin
   `talkie` example that renders words to WAV / plays via rodio.
3. Land the extractor script under `rust/talkie/tools/` so adding
   a vocabulary is a one-command regeneration.
4. Defer the encoder and any on-device PWM output until the
   offline renderer is proven by golden tests.

## References

- Upstream repo: <https://github.com/going-digital/talkie>
  - Decoder: `Talkie/talkie.cpp`, `Talkie/talkie.h`
  - Vocabularies/examples: `Talkie/examples/`
  - Encoder: `Talkie/encoder/freemat/` (`lpcQuantise.m`, `romgen.m`, …)
- MAME TMS5200/5220 device emulation (BSD-3-Clause):
  <https://github.com/mamedev/mame/blob/master/src/devices/sound/tms5220.cpp>
- Rust reference / `no_std` background:
  <https://doc.rust-lang.org/nomicon/> ·
  <https://docs.rust-embedded.org/book/>
- crates.io searches (no TMS5220 port found):
  <https://crates.io/search?q=tms5220> ·
  <https://crates.io/search?q=lpc+speech>
