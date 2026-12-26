# Pi LCD hello-world test

Minimal Rust test program for a parallel HD44780 character LCD wired as
described in `docs/pi/hardware/lcd/HD44780_PINOUT.MD`.

It uses write-only 4-bit mode. The LCD `RW` pin must be tied to ground so
the 5 V display never drives the Pi's 3.3 V GPIO inputs.

## Default wiring

GPIO numbers below are BCM GPIO numbers, not physical pin numbers.

| LCD pin | BCM GPIO | Physical pin |
| --- | ---: | ---: |
| `RS` | GPIO 4 | 7 |
| `E` | GPIO 17 | 11 |
| `D4` | GPIO 22 | 15 |
| `D5` | GPIO 23 | 16 |
| `D6` | GPIO 24 | 18 |
| `D7` | GPIO 25 | 22 |

Also connect:

- `VSS` to ground
- `VDD` to 5 V
- `V0` to the contrast-potentiometer wiper
- `RW` directly to ground
- `A`/`K` to the backlight circuit appropriate for the module
- `D0`-`D3` left unconnected

The defaults avoid the reserved device-ID pins GPIO 5, 6, 13, 16, and 19.

## Run

From the repository root:

```sh
/home/pi/.cargo/bin/cargo run --manifest-path rust/pi_lcd_hello/Cargo.toml
```

Expected LCD output:

```text
HELLO WORLD
PI GPIO TEST
```

To use a different pin mapping, pass all six GPIO numbers in this order:

```sh
/home/pi/.cargo/bin/cargo run --manifest-path rust/pi_lcd_hello/Cargo.toml -- RS E D4 D5 D6 D7
```

The program uses `/dev/gpiochip0` and does not touch the device-ID or
presence pins.
