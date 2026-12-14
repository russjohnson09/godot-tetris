# Software TMS5220-family LPC speech synthesis in Rust — research findings

Date: 2026-12-14
Task: research a **software implementation of the Texas Instruments
TMS5220-family LPC speech synthesis architecture** that runs on
Windows from a Cargo project. Research only — no code was added.

> **Scope correction vs. the previous version of this document:**
> the earlier draft was framed as "port the Arduino library
> going-digital/Talkie to Rust" (AVR timers, PWM pins, `delay(25)`).
> That framing is dropped. The Arduino target is irrelevant here:
> the deliverable imagined is a plain Windows desktop Cargo project
> that takes TMS5220-format speech data and synthesizes audio
> samples in software. Talkie remains useful only as the simplest
> readable *behavioral reference* for the bitstream format and as a
> source of small test vocabularies — not as something to port.

## TL;DR

- The TMS5220 decoder algorithm is small and fully documented:
  25 ms frames at 8 kHz sample rate; each frame carries an energy
  (4 bits), a pitch period (6 bits, 0 = unvoiced), a repeat flag,
  and up to ten LPC reflection coefficients quantized at decreasing
  precision (K1–K2: 5 bits, K3–K7: 4 bits, K8–K10: 3 bits). A voiced
  excitation impulse ("chirp") or white noise (unvoiced, via a
  16-bit LFSR) drives a 10th-order lattice filter; output is
  clamped to 10 bits.
- As a Windows Cargo project this is a **dependency-free decoder
  core** plus a thin playback adapter. Playback follows this repo's
  existing pattern: `rodio` 0.23 → `cpal` → WASAPI default device
  (the same stack `rust/soundboard` uses). No Windows-specific code
  is needed in the core; `cargo run --release` yields an `.exe`.
- The DSP is the easy half. The real questions are (a) **speech
  data** — the chip only ever played pre-encoded ROM vocabularies,
  and ROM-extracted data carries its own rights issues — and
  (b) **licensing of references** if code/tables are copied rather
  than re-derived from TI's published patents/datasheet.
- **No Rust implementation exists**: crates.io API searches for
  `tms5220` (2026-12-14) return zero crates; `tms5200` returns one
  unrelated pinball tool. Adjacent LPC crates (`pipit`,
  `oxideav-g728`, …) use different bitstreams and are not drop-in.

## The TMS5220 architecture (what to implement)

The TMS5100 (1978), TMS5200, TMS5220, TMS5220C and compatible
second-sources (CD2501E etc.) are single-chip LPC vocoders: the
host streams compressed speech parameters from a serial speech ROM
and the chip synthesizes audio. Machines that shipped it include
the Speak & Spell learning aid, the TI-99/4A Speech Synthesizer,
the Acorn BBC Speech Synthesiser, and Atari arcade hardware.

Signal chain, per sample:

```text
bitstream ──► frame parser ──► {energy, pitch period, K1..K10}
                                    │
                voiced: chirp impulse train (period from pitch idx)
                unvoiced: white noise from 16-bit LFSR
                                    │
                            10th-order lattice filter
                                    │
                        clamp to [-512, 511] ──► DAC (10-bit)
```

### Frame format

Speech data is a serial bitstream (each byte stored bit-reversed,
because the original ROMs were serial devices; decoders apply an
8-bit reversal per byte — `u8::reverse_bits()` in Rust). Frames are
25 ms = 200 samples at the 8 kHz rate. Fields, MSB-first:

| Field | Bits | Meaning |
|-------|------|---------|
| energy index | 4 | Table lookup (`tmsEnergy[16]`, roughly logarithmic). `0` = silence frame; `15` = **stop** frame (end of utterance; everything after is ignored). |
| repeat flag | 1 | `1` = reuse the previous frame's K coefficients with the new energy/pitch (the common steady-vowel case — this is how the format stays compact). |
| pitch index | 6 | Table lookup (`tmsPeriod[64]`, fundamental period in samples). `0` = unvoiced (noise excitation). A stop/silence frame has no further fields. |
| K1, K2 | 5 + 5 | First reflection coefficients, only if `repeat == 0`. |
| K3..K7 | 4 each | Only if `repeat == 0`. |
| K8..K10 | 3 each | Only if `repeat == 0` **and** voiced (pitch ≠ 0). Unvoiced frames carry K1–K4 only; K5–K10 are treated as zero. |

### Excitation

- **Voiced:** a pseudo-impulse synthesized by the chip's chirp ROM —
  a fixed 41-entry waveform scaled by the frame energy, repeated
  every `period` samples (period counter wraps at the frame pitch).
  This is what gives the TMS voice its characteristic buzz.
- **Unvoiced:** white noise from a 16-bit linear feedback shift
  register (`rand = (rand >> 1) ^ ((rand & 1) ? 0xB800 : 0)`), output
  as ±frame-energy selected by the low bit. Update order matters
  for sample-exactness (the *updated* bit selects the sign).

### Lattice filter

Tenth-order LPC lattice driven by the frame's K coefficients
(tables `tmsK1[32]` … `tmsK10[8]` map indices to signed
coefficients). Per sample, the forward path propagates the
excitation through the stages and the reverse path updates the
state; the forward output is clamped to the 10-bit range
`[-512, 511]` before output. Scale that to `i16` by `<< 6` for
host audio.

### Two fidelity levels worth knowing about

MAME's emulation (see References) implements the *hardware*
behavior beyond the bitstream format: coefficients are
**interpolated** between frames over sub-cycles (the "IP" counter)
and the TMS5220C variant adds a per-frame rate-control field. The
simpler standalone decoders in the wild (Talkie and its descendants)
skip interpolation and step coefficients per frame — audibly fine
for fixed-vocabulary playback, and it is the semantics that
ROM-extracted data is normally played with on desktop software.
Recommendation: implement the simple per-frame model first (it is
what all existing speech data expects), and treat interpolation as
an optional fidelity upgrade, not a v1 requirement. Do **not**
implement the chip's register/FIFO/IRQ interface at all — on a PC
we feed the decoder bytes directly; there is no host bus to emulate.

Primary sources for a clean-room implementation: TI's patents
US 4,209,844 (LPC encoding), US 4,331,836 (51xx chip) and
US 4,335,277 (52xx chip) describe the frame format, tables, chirp
excitation and lattice in detail — this is the documentation MAME's
emulation was built from. See References.

## Windows Cargo project shape

Mirror this repo's core+app split (e.g. `rust/racing/core` +
`rust/racing/app`, `rust/canasta/core` + `app`):

```text
rust/talkie/
├── core/   # tms5220_core — pure decoder, no dependencies
│   └── src/lib.rs     # bit reader, tables, lattice; Iterator<i16>
└── app/    # tms5220 (bin) — Windows playback + WAV dump example
    └── src/main.rs    # rodio playback, word picker, --wav out
```

Suggested core API (std is fine on Windows; nothing here needs
`no_std`, but keeping the core dependency-free and allocation-free
makes it unit-testable headless):

```rust
pub struct Tms5220<'a> {
    data: &'a [u8],
    byte_pos: usize,
    bit_pos: u32,
    frame: Frame,               // energy, period, k1..k10
    samples_left_in_frame: u16, // 200 per frame at 8 kHz
    chirp_pos: usize,           // index into the 41-entry chirp
    period_counter: u32,
    lfsr: u16,
    state: [i16; 11],           // lattice state x0..x10
}

impl Iterator for Tms5220<'_> {
    type Item = i16; // 8 kHz mono, 10-bit clamp scaled << 6
    fn next(&mut self) -> Option<i16> { /* one lattice step */ }
}

/// Render a whole encoded word to samples (tests, WAV export).
pub fn synthesize(data: &[u8]) -> Vec<i16> { Tms5220::new(data).collect() }
```

### Output on Windows

- **Live playback:** `rodio` 0.23 (already the repo's audio backend
  in `rust/soundboard` and `rust/racing`) over `cpal`, which uses
  WASAPI for the default output device on Windows. Pattern:
  `DeviceSinkBuilder::open_default_sink()`, decode/queue samples,
  keep the sink alive while playing. No platform cfg code required.
- **Sample rate:** the decoder produces 8 kHz mono. Rodio/cpal
  handle conversion to the device's native rate (typically
  48 kHz), but for deterministic output (and credible WAV files)
  prefer resampling explicitly in the adapter — linear interpolation
  is plenty for 8 kHz speech — rather than depending on mixer
  conversion behavior. Decide once, test the WAV, done.
- **Offline rendering:** `synthesize()` + a minimal WAV writer gives
  golden-test files and a listen check with no audio hardware —
  the same reason `rust/speech_synthesis` exists alongside
  `rust/tts_wrapper` in this repo: when you need actual samples,
  bypass the OS voice service.
- **Not the right tool:** `rust/tts_wrapper` (the repo's preferred
  *text-to-speech* route) speaks text via OS voices (SAPI/WinRT on
  Windows). A TMS5220 synthesizer generates samples from encoded
  LPC data by design — complementary, not competing.

### Integer semantics (the classic porting trap)

Implement the lattice in `i32` and narrow with `as i16` casts
(defined truncation). The C references this is cross-checked
against rely on C integer promotion + wraparound narrowing;
naive `i16` arithmetic in Rust panics on overflow in debug builds.
Transcribe table constants by bit pattern (`0x82C0_u16 as i16`,
`0x92_u8 as i8`) or their negative equivalents — several table
entries are negative values stored in unsigned-looking hex.

### Bit reader bounds

Keep the bit-order semantics exact, but make reads fallible:
running past the end of the slice ends synthesis cleanly (`None`)
instead of reading out of bounds. Well-formed data always contains
the energy-15 stop frame, so EOF only matters for truncated input.
(Real hardware behaves equivalently: an empty ROM FIFO halts speech
exactly like a stop frame.)

## Speech data: the decoder is useless without it

The TMS5220 has no text-to-phoneme rules — it only ever played
**pre-encoded vocabularies** stored in speech ROMs. Any Windows
synthesizer project therefore needs encoded data from one of:

1. **ROM extracts** (TI-99/4A, Speak & Spell, Acorn speech ROMs).
   Largest vocabularies, but provenance and rights vary per ROM;
   treat as user-supplied data unless you have a clear licence for
   the specific dump.
2. **Talkie's bundled vocabularies** (see licensing below): small
   sets extracted from those ROMs and shipped as C arrays —
   `_1_Getting_Started` (8 words), `Vocab_US_Clock` (35 words),
   `Vocab_US_TI99`, `Vocab_US_Male`, `Vocab_UK_Acorn`, etc. An
   extractor that lifts the `uint8_t spNAME[]` arrays into `&[u8]`
   constants is ~30 lines and preserves byte order (do **not**
   un-reverse; the decoder's bit reversal expects ROM order).
3. **Self-encoded data** — record WAVs, then run LPC analysis
   (autocorrelation + Levinson-Durbin, pitch tracking, quantize to
   the TMS tables, bit-pack frames). Talkie's `encoder/freemat/`
   is a work-in-progress reference chain for exactly this; porting
   or reimplementing it is a separate DSP project (days–weeks) and
   only needed to create *new* utterances.

Recommended sequencing: decoder + Talkie `_1_Getting_Started` /
`Vocab_US_Clock` data for golden tests (pending the licence
decision below), encoder only if new vocabulary is ever required.

## Existing implementations (study, don't port an Arduino sketch)

| Implementation | Language / target | Licence | Role for this project |
|----------------|-------------------|---------|-----------------------|
| MAME `tms5220.cpp` | C++, full chip emulation (registers, FIFO, interpolation, 5220C modes) | BSD-3-Clause | Gold-standard behavioral reference; cross-check tables/frame semantics. Its register interface is out of scope for us. |
| going-digital/Talkie | C++, Arduino/AVR (`talkie.cpp`, ~6.7 KB decoder) | GPLv2 headers, no LICENSE file in repo | Simplest readable decoder + small vocabularies. Use as behavioral reference and test-data source (see licensing). |
| TI patents US4209844 / US4331836 / US4335277 | Primary documentation | — (patents expired) | Clean-room basis: frame format, tables, chirp, lattice described in prose/figures. |
| Rust crates | — | — | None found (crates.io API: `tms5220` → 0 crates, checked 2026-12-14). |

## Licensing — decide before writing code

- **Talkie** headers (`talkie.h/.cpp`, examples, encoder) carry
  `Copyright 2011 Peter Knight … GPLv2`; the repo has no `LICENSE`
  file (GitHub API license endpoint 404s — rechecked in prior
  research). Translating its decoder/tables or redistributing its
  vocabularies in Rust would normally create a GPLv2 derivative.
  Fine for an open-source/GPL release; a gating question for
  closed/commercial use. (Research note, not legal advice.)
- **MAME** device code is BSD-3-Clause — permissive, but copying
  its tables/code still needs attribution and is best treated as
  reference material rather than a code source.
- **Clean-room route:** implement from the TI patents/datasheet
  descriptions, using MAME/Talkie only to validate behavior
  (golden samples). This avoids code-licensing inheritance; the
  remaining rights question is purely the **speech data** (option 1
  vs 2 vs 3 above). Note Talkie's `Demo_Toms_Diner` data wraps a
  commercial Suzanne Vega recording — never reuse that one.
- Vocabulary provenance inside Talkie varies (Acorn ROM voiced by
  Kenneth Kendall, TI-99/4A ROM data, two "unknown origin" serials)
  — check per-vocabulary before shipping any of it.

## Testing plan (for a future implementation)

1. **Golden samples:** render the `_1_Getting_Started` words and
   compare sample-for-sample against a reference render — MAME's
   decoder path (with interpolation disabled/equalized) or Talkie's
   decoder logic transcribed for host. Decide the reference
   *semantics* (interpolated vs per-frame step) up front and pin it
   in the test.
2. **Frame-level unit tests:** silence frame (energy 0 → 200 silent
   samples), stop frame (energy 15 → iterator ends, coefficients
   zeroed), repeat frame (K held, energy/pitch updated), unvoiced
   frame (pitch 0 → LFSR path, K5–K10 not consumed from the
   bitstream), voiced frame with period > 41 (chirp contributes 0
   past its table).
3. **Robustness:** truncated data (EOF mid-frame) ends cleanly;
   output always within the 10-bit clamp scaled to `i16`.
4. **Windows smoke test:** `cargo run --release` plays a word via
   rodio/WASAPI; `--wav` dump listened to for intelligibility
   before claiming audibility. Tests themselves must not need audio
   hardware (assert on samples/WAV bytes only).

## Effort estimate

| Piece | Estimate | Notes |
|-------|----------|-------|
| Decoder core (bit reader + tables + lattice Iterator) | 1–3 days | Small; integer-semantics care is the whole job |
| Vocab extractor + 1–2 small vocabularies | ~0.5 day | Only if Talkie-data licence route is chosen |
| Golden tests vs reference semantics | 0.5–1 day | Pin interpolation choice first |
| Windows playback adapter (rodio) + WAV dump | ~0.5 day | Pattern-copy from `rust/soundboard` |
| Optional interpolation fidelity pass | ~0.5 day | Sub-cycle coefficient interpolation à la MAME |
| LPC encoder (new recordings → TMS data) | separate project, days–weeks | Defer unless new vocabulary is needed |

## Recommended path (if pursued)

1. Decide distribution intent (GPL-OK vs clean-room) and speech-data
   source; start with `_1_Getting_Started` or `Vocab_US_Clock`.
2. Create `rust/talkie/` in the repo's core+app pattern:
   dependency-free `tms5220_core` decoder + a thin Windows app
   binary (rodio playback, WAV dump).
3. Implement from TI patent/datasheet descriptions; validate
   against Talkie/MAME behavior with golden tests.
4. Defer the encoder (and hardware interpolation) until the decoder
   is proven sample-exact against the chosen reference semantics.

## References

- TI patents (primary sources; used by MAME's emulation):
  US 4,209,844 (LPC encoding) · US 4,331,836 (51xx) ·
  US 4,335,277 (52xx) — <https://patents.google.com/>
- MAME TMS5200/5220 device emulation (BSD-3-Clause, full-chip
  reference incl. frame parsing, interpolation, chirp/LFSR):
  <https://github.com/mamedev/mame/blob/master/src/devices/sound/tms5220.cpp>
- going-digital/Talkie (GPLv2; simplest decoder + test vocabularies;
  behavioral reference only — **not** an Arduino porting target):
  <https://github.com/going-digital/talkie>
- crates.io API searches, 2026-12-14 (no Rust TMS5220 crate):
  <https://crates.io/api/v1/crates?q=tms5220> (0 results) ·
  <https://crates.io/api/v1/crates?q=tms5200> (1 unrelated result)
- Repo audio precedents: `rust/soundboard` (rodio 0.23 playback of
  generated samples), `rust/tts_wrapper` (OS TTS via SAPI on
  Windows — different tool, see README), `rust/speech_synthesis`
  (offline sample rendering).
- What exists in Rust today: nothing TMS5220-compatible; adjacent
  LPC crates (`pipit`, `oxideav-g728`, `lac`) use different
  bitstreams — code-reading references for lattice idioms at most.
