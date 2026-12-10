# Plan: creating a stylophone

Status: **plan only** — this document describes how to build a DIY stylophone
and what it would cost; it does not build one yet. Part prices below were
checked against live vendor pages (linked inline, per `AGENTS.MD`); prices
marked *typical* are generic-market estimates for unbranded parts, not a
specific listing.

## Goal

Build a working, battery-powered stylophone in the spirit of the 1967 Dubreq
original (made famous by David Bowie's "Space Oddity"): a hand-held box with
a metal touch-strip keyboard along one edge, played with a metal stylus pen,
with built-in speaker, volume/pitch knobs, vibrato, and octave switching.

Acceptance bar:

- Power on → touch the stylus to the keyboard → a pitched, buzzy tone with
  vibrato comes out of the built-in speaker, and pitch follows the stylus
  position.
- Volume and tuning are adjustable with knobs; vibrato and octave are
  switchable, like the real thing.
- Runs untethered on batteries for at least a few hours of play.
- Total parts cost under ~$30 for the budget build (see "Cost summary").

## Background: how the original works

- The stylophone is not a keyboard of buttons. Its "keys" are exposed metal
  strips along the edge of the instrument. The player holds the box in one
  hand and a metal stylus pen (connected to the box by a wire) in the other;
  touching the stylus tip to the strip at a given point selects the pitch —
  the strip behaves like a resistive divider / slide potentiometer, so pitch
  is *continuous* (you can glide between notes, theremin-style).
- Sound comes from a simple electronic oscillator — buzzy and nasal, closer
  to a square wave than a piano — with a strong, fast vibrato that most
  players leave on permanently. The classic sound is famous precisely because
  it is crude.
- Controls on the original: volume knob, pitch/tuning knob, a three-way
  octave switch, vibrato on/off, built-in speaker, battery powered, in a
  hinged plastic box roughly the size of a paperback book.
- Modern reissues (Dubreq Stylophone S1/S2, GEN X-1, etc.) keep the same
  idea but quantize the strip into definite notes. A DIY build can choose
  either behaviour (see "Keyboard input options").

## Question: would a Raspberry Pi Pico be the cheapest synth brain?

**Yes — a Pico (RP2040) at $4–$6 is the cheapest capable option by a wide
margin.** The RP2040 has a unique advantage for this job: its PIO
(Programmable I/O) state machines can generate a clean I2S audio stream in
hardware-ish fashion, so 16-bit audio out needs no extra shield — just a
$5.95 I2S amp breakout. It also has 26 GPIO pins (room for a discrete-pad
keyboard *and* the audio pins), a built-in ADC for knobs, dual cores (one
can run audio, the other input/UI), and drag-and-drop USB flashing.

| Platform | Board cost | Audio path | Verdict for a stylophone |
|---|---|---|---|
| Raspberry Pi Pico (RP2040) | $4 MSRP non-W; [Pico W $6.00](https://www.pishop.us/product/raspberry-pi-pico-w/) | I2S via PIO → external I2S amp | **Recommended.** Cheapest, clean digital audio, plenty of GPIO/PIO. Wi-Fi on the W is unused (minor extra draw). |
| Raspberry Pi Pico 2 W (RP2350) | [$7.00](https://www.pishop.us/product/raspberry-pi-pico-2-w/) | I2S via PIO (12 state machines) | Worth it only for the stretch goal: Bluetooth 5.2 → BLE MIDI out. Otherwise $3 buys nothing a stylophone needs. |
| ESP32 dev board | ~$8–12 *typical* | Hardware I2S peripheral; built-in DAC is noisy | Workable but more expensive than a Pico, and the I2S-on-RP2040-via-PIO trick is actually *easier* to land in Rust. |
| Teensy 4.0 + Audio Shield | ~$24 + ~$16 *typical* | Best-in-class audio library | Lovely, but ~10× the Pico board cost for quality a buzzy stylophone does not need. |
| Arduino Uno/Nano | $23+ | PWM only (8-bit-ish, wants a lowpass filter) | Worst value: dearer than a Pico and sounds worse. |
| Raspberry Pi Zero 2 W | $15 + SD card + power overhead *typical* | ALSA/Linux audio | A whole Linux computer: slow boot, SD-card corruption risk if power dies mid-write. Massively overkill. |
| Pure-analog 555 build | ~$5–10 in discrete parts *typical* | Authentic buzzy oscillator | Genuinely cheap, but tuning drifts with temperature/battery, no presets/glide control, and every unit is hand-tuned. The Pico wins once preset notes and stable tuning count as requirements. |

## Proposed design

```
 metal pads ──GPIO──┐
 stylus (wired)     │
 pots (vol/tune) ──ADC──┤   RP2040 Pico
                      ├── oscillator + vibrato + lowpass ──PIO I2S──► MAX98357A ──► speaker
 battery ─────────────┘
```

### Controller

Raspberry Pi Pico (non-W, RP2350 Pico 2 only if BLE MIDI is wanted — see
staged plan). Verified prices: [Pico W $6.00](https://www.pishop.us/product/raspberry-pi-pico-w/),
[Pico 2 W $7.00](https://www.pishop.us/product/raspberry-pi-pico-2-w/) at
PiShop.us. The plain Pico is $4 MSRP (no live listing fetched; treat as
MSRP). One core runs the audio callback, the other polls inputs — the
RP2040's multicore split is a natural fit, though a single-core loop with a
PIO-fed sample buffer also works.

### Audio path

- **Synthesis (firmware):** square-wave core (the authentic buzzy timbre)
  mixed with a sine/triangle sub-blend, through a one-pole lowpass whose
  cutoff tracks pitch; 44.1 kHz / 16-bit samples; vibrato LFO ~6 Hz with
  switchable depth (the original's vibrato is wide and always-on-ish);
  short portamento (10–30 ms) when the stylus moves between notes so it
  glides like the strip original. All of this is plain `no_std` math —
  extractable into a host-testable `stylophone_core` crate (see "Firmware
  plan").
- **Output:** PIO-generated I2S → [Adafruit MAX98357A I2S class-D amp
  breakout, $5.95](https://www.adafruit.com/product/3006) (3.2 W into 4 Ω at
  5 V, runs 2.7–5.5 V, pin-selectable gain, no MCLK needed). The Pico has no
  hardware I2S peripheral; this is exactly what PIO is for.
- **Speaker:** [3″ 4 Ω 3 W speaker, $1.95](https://www.adafruit.com/product/1314)
  behind grille holes in the lid is the budget choice. Fun deluxe option:
  [medium surface transducer, $14.95](https://www.adafruit.com/product/1785)
  glued inside the lid — the box itself becomes the sounding board, which is
  very much in the spirit of the original's resonant plastic shell.

### Keyboard input options

| Option | How it works | Parts | Feel |
|---|---|---|---|
| **A. Discrete metal pads (recommended v1)** | One metal pad per note, each wired to a GPIO with pull-down; the stylus is wired to +3.3 V (coiled cord, exactly like the original's tethered pen). Touch = GPIO high → note on. Firmware debounces and applies glide; if the stylus bridges two pads, take the lower note (or first-pressed). | ~20 GPIO, copper tape/perfboard pads — cheapest | Definite notes, easy to play in tune; like the modern S1 reissue. ~20 pads fit beside the 3 I2S pins and 2–3 ADC pots. Natural scale + octave switch (like the original) rather than full chromatic. |
| B. Resistive strip + ADC (most authentic) | One continuous resistive strip (conductive foam/carbon track); stylus = wiper → one ADC channel → continuous pitch, true glissando. | 1 ADC pin, ~$2 of strip | Exactly like the 1967 original, vibrato/glissando for free. Harder to play in tune; needs frequent re-calibration in firmware. Best as a v2 experiment. |
| C. Capacitive touch (MPR121, I²C breakout ~$8 *typical*) | Capacitive pads read over I²C; finger-playable, no stylus needed. | Breakout board | Convenient but loses the stylus — half the instrument's identity. Skip. |

### Power

Pico accepts 1.8–5.5 V on VSYS; the MAX98357A runs 2.7–5.5 V and is loudest
at 5 V. Two sane budget choices:

- **18650 cell + TP4056-style charger board** (USB-C/USB charging, protection
  included), ~$6 + ~$3 *typical*. 3.7 V from the cell is fine for both the
  Pico and the amp (amp output drops somewhat vs 5 V — acceptable).
- **3×AAA holder** (~$3 *typical*): 4.5 V nominal, no charging required,
  volume fades as cells die. Good for a first prototype.

Bench prototyping can just use USB from a power bank.

### Enclosure and stylus

- Box: laser-cut plywood or a simple 3D-printed shell (filament ~$5
  *typical*), hinged like the original or fixed. Budget: a pre-made plywood
  craft box (~$5 *typical*) with the pad strip along the front edge and
  grille holes drilled in the lid.
- Pads: copper tape strips on perfboard (budget) or a small custom PCB
  (stretch). Copper oxidizes — nickel-plated tape or periodic replacement
  keeps contact reliable; note this as a known maintenance item, same as
  the original's strip.
- Stylus: any metal pen/knurled bolt with a wire to +3.3 V; a retractable
  ballpoint with the refill removed and a soldered wire works and feels
  right (~$2 *typical*).
- Controls: 10 kΩ B-pots for volume and tune (ADC), toggle for vibrato,
  3-way switch for octave, power switch, one LED (~$1 each *typical*).

## Firmware plan (fits this repo's conventions)

Mirror the core/front-end split the repo already uses (`klondike/core`,
`openrouter_chat/core`):

| Path | What it is |
|---|---|
| `rust/stylophone/stylophone_core/` | `no_std` crate, zero hardware deps: note→frequency, vibrato LFO, glide, one-pole lowpass, note-sheet parsing. Host-testable with `cargo test` like `tetris_core`/`klondike_core`. |
| `rust/stylophone/firmware/` | RP2040 binary: `rp2040-hal` BSP, PIO I2S state machine feeding the MAX98357A, GPIO pad scan + debounce, ADC pots. |
| `rust/stylophone/README.MD` | Build/flash/wiring documentation (per `AGENTS.MD`: high-level docs for anything added). |

**Repo tie-in:** `rust/soundboard` already stores melodies as human-readable
tab-delimited note sheets (Twinkle, All Star, Funkytown…). The stylophone
core should reuse that same note-sheet format for a **demo-song mode** —
auto-playing, obviously, the "Space Oddity" stylophone riff is the natural
first candidate. That gives the firmware a self-test that is audible, and
reuses a format already documented and tested in this repository.

Audio fallback: if PIO I2S in Rust turns out painful, PWM audio (16 PWM
channels on-chip + RC lowpass) is the documented plan-B — noticeably
noisier, but zero new hardware.

## Parts list and costs

Verified prices (fetched from vendor pages):

| Part | Example | Price | Source |
|---|---|---|---|
| Microcontroller | Raspberry Pi Pico (RP2040) | $4 MSRP ($6.00 Pico W) | [PiShop.us Pico W](https://www.pishop.us/product/raspberry-pi-pico-w/) |
| Microcontroller (alt) | Raspberry Pi Pico 2 W (RP2350, BLE) | $7.00 | [PiShop.us Pico 2 W](https://www.pishop.us/product/raspberry-pi-pico-2-w/) |
| I2S amp | Adafruit MAX98357A breakout | $5.95 | [Adafruit product 3006](https://www.adafruit.com/product/3006) |
| Speaker | 3″ 4 Ω 3 W | $1.95 | [Adafruit product 1314](https://www.adafruit.com/product/1314) |
| Speaker (alt, deluxe) | Medium surface transducer 4 Ω 3 W | $14.95 | [Adafruit product 1785](https://www.adafruit.com/product/1785) |

Typical generic-market prices (*not* from a fetched listing — treat as
estimates a buyer will reasonably find):

| Part | Est. price |
|---|---:|
| 18650 cell + holder | ~$6 |
| TP4056 charger board (or 3×AAA holder ~$3) | ~$3 |
| 2× 10 kΩ pots, toggle + octave switches, power switch, LED | ~$5 |
| Copper tape / pad stock, stylus pen + coiled wire | ~$4 |
| Perfboard, hookup wire, screws, grille cloth | ~$5 |
| Enclosure (plywood box or 3D-print filament) | ~$5 |

## Cost summary

| Build | Controller | Audio | Power/extras | Approx. total |
|---|---|---|---|---:|
| **Budget v1** | Pico $4 | MAX98357A $5.95 + speaker $1.95 | 3×AAA, plywood box, copper-tape pads | **~$25** |
| Comfortable v2 | Pico W $6 (or Pico 2 W $7) | same, or surface transducer +$13 | 18650 + charger, better enclosure/pads | **~$40–55** |

Either way this undercuts a store-bought reissue and, per the comparison
above, a Pico-based build is the cheapest route that still gets clean
digital audio and stable, programmable tuning.

## Build stages

1. **Bench prototype** — Pico + MAX98357A + speaker on a breadboard; fixed
   test notes; prove PIO I2S end-to-end (or fall back to PWM).
2. **Keyboard** — pad strip (option A), tethered stylus, debounce + glide;
   play a scale up and down.
3. **Controls + demo song** — volume/tune pots, vibrato, octave switch;
   `soundboard`-format demo tune auto-playing at power-on (Space Oddity
   riff).
4. **Enclosure + battery** — final box, 18650 + charger, grille holes,
   final tune/calibration pass.
5. **Stretch (each optional):** resistive-strip continuous pitch (option B);
   BLE MIDI if the Pico 2 W was chosen; custom pad PCB replacing perfboard.

## Risks and open decisions

- **PIO I2S in Rust** is the main unknown — hand-written PIO program via the
  `pio` crate. Mitigation: PWM-audio plan-B (above) requires no new parts.
- **GPIO budget:** 26 GPIO − 3 (I2S) − 2–3 (pots/switches read digitally)
  leaves ~20 pads. That matches the original instrument (roughly 20 keys +
  octave switching) — plan for a diatonic/natural layout, not 25-key
  chromatic, unless pads are multiplexed (not recommended for v1).
- **Pad reliability:** copper tape oxidizes; budget for re-taping or use
  nickel-plated contacts. The stylus tether is also a wear item.
- **Amp volume on battery:** at 3.7 V the MAX98357A delivers well under its
  5 V/3.2 W rating. Fine for a novelty instrument; if more volume is wanted,
  step up to 2×18650 or a boost converter (adds ~$2–3 and heat).
- **Fork in the road:** discrete pads (playable, modern) vs resistive strip
  (authentic, hard to play). This plan recommends pads for v1 and the strip
  as the v2 experiment, because a first build that can't be played in tune
  tends to stay unfinished.

## Suggested follow-up tasks

Paste-ready items for `BOT_TASKS.MD`, in build order:

- [x] Create `rust/stylophone/` workspace skeleton per `docs/STYLOPHONE_CREATION_PLAN.MD`: `stylophone_core` (note→freq, vibrato, glide, lowpass, note-sheet parsing, host tests) with no hardware dependencies yet.
- [ ] Add a PIO I2S (or PWM fallback) audio output path to the RP2040 firmware crate and document wiring to the MAX98357A.
- [ ] Add a demo song in the soundboard tab-delimited note-sheet format (Space Oddity stylophone riff) playable by the stylophone core.
- [ ] Document the stylophone build (parts, wiring, enclosure) in `rust/stylophone/README.MD`, linking prices back to this plan.
