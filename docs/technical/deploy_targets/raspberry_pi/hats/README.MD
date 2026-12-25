# Raspberry Pi HATs

Notes on HATs (Hardware Attached on Top) for the Pi 3 deploy target —
what they are, which ones fit the Pi 3, and which are worth
considering for `godot/board_games`.

## What a HAT is

A **HAT** is an add-on board that plugs directly onto the Pi's 40-pin
GPIO header (J8) and draws power from it — no separate wiring for
most functions. The name is a pun on "Hardware Attached on Top".
Official Raspberry Pi HATs follow the **HAT+** mechanical spec
(defined mounting holes, EEPROM identification); most third-party
boards just use the same GPIO stacking concept without the EEPROM.

Key facts:

- **Power comes through the GPIO header** (3.3 V and 5 V rails), so
  a HAT can be powered by the Pi's supply — though high-draw boards
  still want their own supply.
- **One stack at a time** in practice — stacking multiple HATs is
  possible with GPIO extenders but gets tall fast; inside an
  enclosure like the Game HAT's case, clearance is the real limit.
- **Pi 3B vs 3B+ matters.** The 3B+ moved the GPIO header and added
  PoE pins; some HATs only fit one revision. The Pi 3 **Model B**
  (non-plus) is what this project targets — check compatibility
  per product.
- Many "HATs" are really just GPIO boards in HAT form factor —
  anything you could wire to the header yourself can be bought as a
  HAT.

## HATs relevant to this project

### Waveshare Game HAT — handheld console (primary candidate)

Already covered in [../RASPBERRY_PI_3.MD](../RASPBERRY_PI_3.MD):
3.5" 480×320 IPS display (via HDMI ribbon), GPIO buttons, speaker,
18650 battery charging. ~$45 at PiShop.us, battery not included.
This is the form-factor accessory that turns the Pi 3 into a
self-contained game console — the main cost is the GPIO→input
bridge and a low-res UI mode.

### Sense HAT / Enviro+ — sensors (not needed)

Official/environmental sensor boards (temp, humidity, pressure,
joystick). Fun for learning, irrelevant to board games — listed for
completeness since they're the most commonly suggested Pi HATs.

### Scroll PHAT / LED matrix HATs — cosmetics (not needed)

8×24 or 16×24 LED scrolling displays. Could show game state or a
marquee, but purely decorative for this project.

### PoE HAT — **does not fit Pi 3B**

Raspberry Pi's official PoE HAT requires the **3B+ or Pi 4** (it
uses the 3B+'s extra PoE pins). The plain Pi 3 Model B is not
compatible. If networked play ever matters on a wired install,
consider a USB Ethernet adapter instead.

### GPIO breakouts / prototyping HATs — maybe later

Generic GPIO breakout boards are an alternative to the Game HAT's
integrated approach if you ever want custom controls (arcade
buttons, trackball). Only relevant if the Game HAT's fixed button
layout proves limiting — e.g. for Klondike's drag-and-drop.

## Compatibility quick-check

| HAT | Pi 3B (non-plus) |
|---|---|
| Waveshare Game HAT | Yes (officially listed) |
| Sense HAT / Enviro+ | Yes |
| Scroll PHAT | Yes |
| PoE HAT | **No — 3B+/4 only** |
| Most GPIO breakouts | Yes (check pin count/spacing) |

## References

- [Official GPIO pinout diagram](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html#gpio)
- [HAT+ specification](https://github.com/raspberrypi/hats) —
  mechanical/electrical standard for official HATs
- [Waveshare Game HAT wiki](https://www.waveshare.com/wiki/Game_HAT)
