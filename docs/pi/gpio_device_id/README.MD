# GPIO device identification — design notes

Detecting which custom device is connected to the Raspberry Pi by sensing
which GPIO pins are grounded. This is a known embedded pattern; this
document collects how it works, the variants, the Pi-specific constraints,
the alternatives, and the decisions that still need to be made before
building it.

**Status: design phase — nothing built yet.**

## The core pattern

The technique is called **pin strapping** (also *hardware strapping*,
*board ID encoding*, or *ID jumpers*):

1. The host (Pi) configures a set of GPIO pins as inputs with pull-ups.
2. The connector for each custom device has a fixed internal wiring that
   either grounds each ID pin or leaves it open.
3. Grounded reads as 0, open reads as 1 — together the pins form a binary
   number identifying the device type.
4. The Pi reads the pins at startup (or polls for changes) and looks up
   the device in a table.

With `n` ID pins there are `2^n` combinations. Reserve at least one:

| ID pins | Total codes | Usable device types |
| --- | --- | --- |
| 2 | 4 | 3 |
| 3 | 8 | 7 |
| 4 | 16 | 15 |
| 5 | 32 | 31 |

Typical reservation: all-open (`1111`) reads when nothing is connected at
all, so it cannot be a device type — that is why usable types are `2^n - 1`.
Whether all-grounded (`0000`) should also be reserved depends on the
connector design: if a fully inserted device can be told apart from
"nothing attached" by other means (e.g. a separate presence-detect pin),
`0000` is usable. A dedicated **presence pin** (one extra pin grounded by
*every* device) is cheap insurance and a common refinement.

### Why grounding and not pulling high

Grounding is the correct direction for a passive detection scheme:

- A floating input drifts toward the pull-up rail, so "open" naturally
  reads as logic 1 with no help from the device.
- The device plug needs no power connection to encode its identity —
  just bridges to ground.
- No risk of a device back-feeding voltage into a pin that is misconfigured
  or still initializing.

### Real-world uses of this pattern

- **Boot-mode strapping** on nearly every microcontroller and SoC,
  including the Pi's own BCM2837 — strapping pins sampled at reset decide
  boot behavior.
- **I2C address selection** — sensors and EEPROMs use ADDR pins tied high
  or low to select their bus address.
- **Module and cartridge identification** in industrial and test equipment.
- **USB-C** uses the analog descendant of this idea: resistor values on
  the CC line advertise orientation, role, and current capability.

## Pi-specific electrical constraints

### The short-circuit hazard (the one real danger)

If an ID pin is ever driven as an **output high** while the device grounds
it, the pin sources current straight to ground. The Pi's GPIOs can push
~8-16 mA — survivable briefly, but it stresses the pad driver and a
sustained fault can damage the pin. Mitigations:

- Pins assigned to device ID must be inputs in *every* piece of software
  that ever touches them — treat them as read-only by convention.
- Detection must run *before* any other GPIO configuration happens.
- For paranoia-grade safety, put a small series resistor (1 kΩ) in line
  with each ID pin. A grounded pin then never sees more than 3.3 mA even
  in the worst misconfiguration. This is cheap and common practice.

### Pull-ups and noise

- The Pi's internal pull-ups are weak (~50-65 kΩ). Fine for short wires on
  a breadboard; marginal for long cable runs where capacitive coupling
  and interference can pull a floating input around.
- For anything leaving the board, add **external 10 kΩ pull-ups** to 3.3 V.
  They are stiff enough for noise immunity yet weak enough that grounding
  still wins cleanly.
- Always **debounce in software**: read the pins several times over
  ~50 ms and require stable agreement before accepting an ID.

### 3.3 V logic only

The Pi's GPIOs are 3.3 V logic and **not 5 V tolerant**. A passive
grounding scheme never exposes the pins to 5 V, which is another point in
its favor — but keep it in mind if the connected devices also carry active
electronics.

## Pin selection on the 40-pin header

Not all GPIOs are free to use:

| Pins | Status | Notes |
| --- | --- | --- |
| GPIO 0, 1 (physical 27, 28) | **Reserved** | ID_SD/ID_SC — the HAT EEPROM I2C bus. Never use these for custom purposes; see the HAT alternative below. |
| GPIO 2, 3 (physical 3, 5) | Avoid | I2C1 with hard 1.8 kΩ external pull-ups on the board. Usable if I2C is unused, but the strong pull-ups fight your noise margin and the bus is useful. |
| GPIO 14, 15 (physical 8, 10) | Avoid | UART TXD/RXD, the serial console by default. |
| GPIO 18 (physical 12) | Caution | Often commandeered for PCM/PWM audio or IR. |
| mid-range pins — e.g. GPIO 5, 6, 13, 16, 19, 20, 21, 26 | **Preferred** | No fixed boot-time role, plain GPIO behavior. |

Power pins available on the header: 3.3 V (physical 1, 17), 5 V
(physical 2, 4), and plenty of GND positions (physical 6, 9, 14, 20, 25,
30, 34, 39). A detection scheme needs at least one GND position in the
device connector.

Boot-time state caveat: most GPIOs come up as inputs with defined pull
states after reset, but the exact pulls are part of the SoC's reset state,
not something to rely on — always set pulls explicitly in software before
reading.

## Software approaches on this Pi

The machine runs a 64-bit Debian 13-based OS with kernel 6.x; the GPIO
header is driven through the kernel's `pinctrl`/gpiochip interface
(`gpiochip0` / `rp1`-style naming does not apply here — Pi 3 uses the
classic bcm2835 gpiochip). Options, simplest first:

1. **`gpiozero` / `lgpio` (Python)** — the friendly path. Read pins as
   digital inputs with pull-ups, poll or use edge callbacks. Ideal for a
   detection daemon or a startup script.
2. **`pinctrl` CLI** — shipped with Raspberry Pi OS. `pinctrl get 5`
   style reads; fine for shell scripts and manual probing.
3. **libgpiod** (`gpiodetect`/`gpioget` are already installed) — the
   modern kernel ABI. Scriptable and language-agnostic.
4. **Device tree overlay** — if the device identity should change how the
   kernel itself boots (pinmux, drivers), the detection has to happen in
   firmware/overlays — a much heavier design, only needed if devices
   require different kernel drivers rather than different userland
   behavior.

A typical flow for the simple version:

```text
boot or hotplug-poll
  -> set ID pins as inputs, pull-up
  -> read 5x over 50 ms, require stable value
  -> look up ID in table -> configure system / launch software for device
```

## Alternatives to bare pin strapping

| Approach | How it works | When it beats strapping |
| --- | --- | --- |
| **Strapping pins** (this document) | Passive grounded/open pins encode a binary ID | Simplest, cheapest, zero electronics in the plug. Best for a handful of passive device types. |
| **Presence pin + strapping** | One pin grounded by every device, rest encode the type | Removes the ambiguity between "no device" and "device ID all-open"; hotplug detection becomes trivial. Costs one pin. |
| **Resistor ladder / ADC** | Each device carries a different resistor; host measures voltage with one ADC channel | One pin instead of n. But the Pi has no ADC — needs an external ADC or microcontroller, so it loses its main advantage here. This is how steering-wheel controls and some console peripherals work. |
| **1-wire serial ID** (DS2401 or similar) | A ~$0.50 chip in each device answers with a factory-unique 64-bit ROM code over a single wire | Unlimited unique devices (not just types — individual units), one pin total, handles hotplug. Requires a bit of 1-wire protocol plumbing (kernel w1 or bitbang). This is the professional probe/cartridge-ID approach. |
| **I2C ID EEPROM (HAT-style)** | Device carries a small EEPROM on GPIO 0/1 holding device-tree data; Pi firmware reads it at boot | The *official* Raspberry Pi mechanism — full HAT spec auto-configures the OS. Right answer for serious peripherals that need kernel-level configuration; overkill for simple passive gadgets. |

## Decisions made

1. **Grounded-pin strapping is the chosen scheme.** Alternatives (1-wire,
   EEPROM, resistor ladder) are documented above for reference but are not
   being pursued.
2. **Scale: ~10 device types maximum.** 4 ID pins give 16 codes, of which
   all-open means "nothing connected", leaving 15 usable types — enough
   with margin. No need for exotic encoding.
3. **Pin budget is not tight.** The devices are not expected to consume
   many GPIO lines each, so spending 4-5 pins on identification is
   acceptable. The full mid-range pin pool (GPIO 5, 6, 13, 16, 19, 20, 21,
   26) is available for ID plus device functions.

## Decisions made (round 2 — the design settles)

4. **Boot-time only detection.** No hotplug. The daemon reads the ID once
   at startup; devices are connected before power-on. This removes the
   hardest problems (edge-triggered detection, connect/disconnect state
   machine, mate-ordering during live insertion) entirely.
5. **Device roster:** simple LCD screens, OLED screens, speakers, and
   custom joystick controllers. See "Device type notes" below for the
   hardware implications of each.
6. **Consumer: a startup service.** An always-on daemon script, separate
   from everything else, owns detection *and* all interaction with the
   custom hardware. Godot does not read GPIO or the identity directly.
   Communication between Godot and the daemon is **file-based IPC**:
   Godot can write text to a file which the daemon renders on the
   LCD/OLED screen, and/or the reverse direction for input flowing the
   other way. This keeps Godot completely decoupled from the hardware.
7. **Connector: ribbon cable.** No hotplug mate-ordering concern — a
   ribbon connects all pins simultaneously at power-on, so ground and the
   ID pins are present from the start. No specialized connector design
   needed.
8. **Unknown IDs are a safe failure.** If the read ID is not in the
   table, the daemon logs an error and exits without running. The Pi
   remains fully usable; the GPIO-connected hardware is simply ignored.
   Fail-safe, never fail-active — an unrecognized attachment must not
   drive outputs or misconfigure pins.

## Resulting system shape

```text
power on
  -> systemd service starts the daemon
  -> daemon sets ID pins as inputs w/ pull-ups (inputs ONLY, forever)
  -> reads pins 5x over ~50 ms, requires stable agreement
  -> looks up ID:
       known   -> initialize that device's hardware, enter main loop
       unknown -> log error, exit (Pi unaffected, hardware ignored)
  -> main loop: device functions + file-IPC watch
       watches the IPC file(s); renders Godot-written text to LCD/OLED;
       other direction TBD per device
```

Suggested service shape: a `systemd` unit running the daemon as the `pi`
user (or a dedicated user in the `gpio`/`input` groups), restarting on
failure but NOT on clean exit, so the unknown-ID exit path stays
meaningful.

## Device type notes

- **OLED screens** — almost always SSD1306/SH1106 modules on I2C (or SPI).
  I2C means GPIO 2/3 — one more reason the ID pins must stay off those
  pins. Multiple I2C displays can share the bus if their addresses differ.
- **LCD screens** — character LCDs (HD44780) come either as parallel
  (hungry: 6+ pins) or with an I2C backpack (PCF8574, 2 pins shared bus).
  Prefer the I2C backpack versions. TFT LCDs are usually SPI.
- **Speakers** — three options in increasing quality/effort: PWM audio
  bitbanged on a GPIO (GPIO 18 is the classic; note the pin-conflict
  caution in the pin table), the existing 3.5 mm jack audio out (no GPIO
  at all — the Pi already drives it), or an I2S DAC board. Decide per
  device whether "speaker" means driving sound at all or just being
  present-identified.
- **Custom joystick controllers** — critical constraint: **the Pi has no
  ADC**. Digital joysticks (microswitch 4-way + buttons) are pure GPIO
  inputs and trivial. Analog thumbsticks need an external ADC
  (MCP3008/SPI or ADS1115/I2C) in the device itself, which also affects
  how many pins the device consumes and whether it shares the I2C/SPI
  buses with the displays.

## Pin budget sketch (to be finalized per device)

```text
GPIO 5   ID bit 0  (LSB)   input-only, pull-up, series 1k recommended
GPIO 6   ID bit 1          input-only, pull-up, series 1k recommended
GPIO 13  ID bit 2          input-only, pull-up, series 1k recommended
GPIO 16  ID bit 3  (MSB)   input-only, pull-up, series 1k recommended
GPIO 19  PRESENCE          grounded by every device; confirms attachment
GPIO 2/3 I2C bus           displays (OLED/LCD backpacks), possibly ADCs
GPIO 20/21/26 + others     joystick inputs, speaker PWM, SPI devices
```

## Remaining smaller questions

1. **Exact ID assignments** — which binary codes map to which devices.
   Leave room: assign sparsely (e.g. start at 0001 and leave gaps) so
   future revisions of a device can get adjacent codes.
2. **File-IPC details** — file location (a tmpfs path like `/run/` avoids
   SD card wear), format (plain text lines? JSON?), direction(s), and
   whether the daemon or Godot creates/owns the file. Also reverse
   direction: joystick input events written by the daemon for Godot to
   read, or is input not part of the IPC?
3. **Whether the joystick is an input to Godot at all** or purely a
   system-level device.
4. **Speaker meaning** per device type — see notes above.

## References and related docs

- `docs/pi/diy/BREADBOARD_ENCLOSURE.MD` — physical prototyping setup on
  this workstation.
- Raspberry Pi HAT specification (the official EEPROM-based alternative):
  github.com/raspberrypi/hats.
- `pinctrl`, `gpioget`, `gpioinfo` are installed on this machine for
  hands-on probing.
