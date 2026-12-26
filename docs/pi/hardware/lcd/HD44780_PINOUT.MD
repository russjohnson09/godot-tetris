# HD44780 character LCD — pinout and Pi wiring notes

Pinout reference for the standard character LCD module in hand: pins
labelled `VSS VDD V0 RS RW E D0-D7 A K`. This is the classic **HD44780**
(or compatible) controller — the near-universal 16x2 / 20x4 text display
used across hobby electronics for decades.

Related: `docs/pi/gpio_device_id/README.MD` — these displays are part of
the custom-hardware device roster; the pin budget there assumes the
guidance in this document.

## Pin reference

### Power

| Pin | Meaning | Wiring |
| --- | --- | --- |
| `VSS` | Ground | Pi GND |
| `VDD` | Logic supply, **5 V** | Pi 5 V pin (physical 2 or 4) — see the voltage caveat below |
| `V0` | Contrast voltage (analog) | Wiper of a ~10 kΩ potentiometer across VDD/GND. Misadjusted contrast is the #1 "my LCD is dead" cause: too far one way shows nothing, too far the other shows solid black squares on every character cell |
| `A` | Backlight LED anode (+) | To 5 V **through a current-limiting resistor** unless the module has one built in (many do — check for a resistor near the backlight pins, often labelled R8/R9) |
| `K` | Backlight LED cathode (−) | Pi GND |

### Control

| Pin | Meaning | Wiring |
| --- | --- | --- |
| `RS` | Register Select | GPIO. 0 = command byte (clear, cursor move, config), 1 = character data |
| `RW` | Read/Write | **Tie to GND permanently** — write-only operation. See the voltage caveat: this is not just convenience, it is a safety measure on the Pi |
| `E`  | Enable | GPIO. Data is latched into the display on the falling edge; pulse high then low after the other pins are set up |

### Data

| Pins | Meaning |
| --- | --- |
| `D0`-`D7` | 8-bit parallel data bus — one bit per pin of each command or character byte |

**4-bit mode:** the controller supports transferring each byte as two
4-bit nibbles over `D4`-`D7` only. `D0`-`D3` are then simply left
unconnected. Virtually everyone uses this mode — it halves the GPIO cost
at the price of a small amount of extra software work the libraries
already handle.

## The 5 V problem (important for the Pi)

The HD44780 is a 5 V device. The Pi's GPIOs are 3.3 V logic and are
**not 5 V tolerant** — exposure to 5 V on a GPIO can damage the pin
permanently. The standard arrangement that works in practice:

1. **Pi -> display direction is fine.** Powered at 5 V, the HD44780's
   logic-high input threshold is typically ~2.2 V, so the Pi's 3.3 V
   outputs register as valid highs. RS, E, and the data lines can be
   driven directly by GPIOs.
2. **Display -> Pi direction is the danger.** If `RW` is high (read
   mode), the display drives the data bus at 5 V straight into the Pi's
   pins. Solution: **`RW` tied to GND**, write-only, forever. The display
   then never drives anything, and no Pi pin ever sees 5 V. Reading the
   display's busy flag or memory is something almost no application
   needs; fixed delays replace busy-waiting.
3. Power `VDD` from the Pi's 5 V rail. This is mildly out-of-spec use of
   the LCD (logic levels below the nominal CMOS high) but is the
   universally used arrangement and works reliably in practice.

For strictness or long cables, a proper level shifter on the 6 signal
lines removes all doubt — but with `RW` grounded almost nobody bothers.

## GPIO cost per display

Write-only 4-bit mode:

```text
RS + E + D4 + D5 + D6 + D7  = 6 GPIOs
optional backlight control  = 1 more (transistor or direct if current is small)
```

Power, contrast pot, and backlight wiring are analog/passive and consume
no GPIOs.

Consequences for the device-id project:

- **One parallel LCD is affordable** — the pin budget has room.
- **Multiple displays as parallel modules are not** — 6+ pins each does
  not scale. The I2C-backpack variant of this exact display (a PCF8574
  expander soldered on the back, a few dollars) reduces it to the shared
  I2C bus, and several backpacks can coexist on the same two pins with
  different addresses. Prefer backpacks whenever more than one text
  display might exist in the roster.
- OLED alternatives (SSD1306 etc.) are natively I2C/SPI and never had
  this problem — the parallel pinout documented here is specific to
  HD44780-class character LCDs.

## Rust test-program GPIO mapping

The `rust/pi_lcd_hello` test program uses this default write-only 4-bit
mapping. GPIO numbers are BCM numbers, not physical pin numbers.

| LCD pin | BCM GPIO | Physical pin |
| --- | ---: | ---: |
| `RS` | GPIO 4 | 7 |
| `E` | GPIO 17 | 11 |
| `D4` | GPIO 22 | 15 |
| `D5` | GPIO 23 | 16 |
| `D6` | GPIO 24 | 18 |
| `D7` | GPIO 25 | 22 |

These defaults avoid the device-ID pins GPIO 5, 6, 13, 16, and 19, the
I2C pins GPIO 2 and 3, the UART pins GPIO 14 and 15, the SPI pins, and
the usual audio/PWM pin GPIO 18. The test program accepts replacement pin
numbers if a different mapping is wired.

## Software

Common driver options on the Pi, all of which handle 4-bit mode,
initialization sequences, and timing internally:

- Python: `RPLCD` (smbus-backed, supports both parallel-GPIO and
  PCF8574-backpack wiring), or Adafruit's `Adafruit_CircuitPython_CharLCD`.
- Direct bitbang is also feasible — the protocol is simple: set RS/RW,
  place nibble on D4-D7, pulse E, repeat; initialization is a fixed
  command sequence ending in 4-bit mode selection.

Character generation note: the controller has a fixed font ROM for the
ASCII-ish character set plus 8 user-definable custom glyphs (5x8 pixels
each) — useful for simple bar graphs or game sprites on the text display,
within the daemon's display-rendering duties.
