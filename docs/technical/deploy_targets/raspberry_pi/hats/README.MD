# Raspberry Pi HATs — Pi 3 Model B compatibility

Notes on HATs (Hardware Attached on Top) for the Pi 3 deploy target.
Every board listed here is confirmed compatible with the **Pi 3
Model B** (non-plus) unless noted otherwise.

## What a HAT is

A **HAT** is an add-on board that plugs directly onto the Pi's 40-pin
GPIO header (J8) and draws power from it — no separate wiring for
most functions. The name is a pun on "Hardware Attached on Top".
Official HATs follow the **HAT+** spec (EEPROM identification, defined
mechanics); most third-party boards just use the GPIO stacking
concept without the EEPROM.

Key facts:

- **Power comes through the GPIO header** (3.3 V and 5 V rails).
- **One stack at a time** is practical — stacking is possible but
  gets tall fast, and enclosure clearance (e.g. the Game HAT's case)
  is the real limit.
- **Pi 3B vs 3B+ matters.** The 3B+ added PoE pins and moved things;
  several HATs only fit the plus or Pi 4. This project targets the
  non-plus **3B** — every entry below was checked against that.

## HATs that work on Pi 3 Model B

### Waveshare GamePi43 — PSP-style handheld (best match)

4.3" 800×480 IPS display over HDMI, onboard speaker/earphone jack
fed from the HDMI display path, digital GPIO controls, and charging
for two 18650 cells. ~$60 at
[Waveshare](https://www.waveshare.com/gamepi43-acce-us.htm) (Pi, SD
card, and batteries not included). This is the closest practical match
to a PSP-like handheld for the Pi 3B, but it has **no true analog
stick**. Full notes: [../gamepi43/](../gamepi43/).

### Waveshare Game HAT — smaller/cheaper handheld alternative

3.5" 480×320 IPS display (HDMI ribbon), GPIO buttons, speaker,
18650 battery charging. ~$45 at
[PiShop.us](https://www.pishop.us/product/game-hat-for-raspberry-pi)
(battery not included). Its thumbstick-shaped control is digital, not
true analog. See [../RASPBERRY_PI_3.MD](../RASPBERRY_PI_3.MD)
— the main work is the GPIO→input bridge and a low-resolution UI mode.
Full parts list: [../game_hat/](../game_hat/).

### Raspberry Pi Sense HAT — official sensor board

Accelerometer, gyroscope, magnetometer, temp/pressure/humidity,
colour sensor, 8×8 RGB LED matrix, 5-way joystick. Officially
compatible with every 40-pin Pi. Still in production (until at
least Jan 2028).
[DigiKey 2648-SC0329-ND](https://www.digikey.com/en/products/detail/raspberry-pi/SC0329/6196429)
(~$30) ·
[raspberrypi.com](https://www.raspberrypi.com/products/sense-hat/) ·
[product brief](https://pip-assets.raspberrypi.com/categories/1125-product-briefs/documents/sense-hat-product-brief.pdf)

### Adafruit DC & Stepper Motor HAT — motor control

Drives 4 DC or 2 stepper motors over I2C; works with any Pi with a
2×20 header (Pi 3B included). Plug-and-play, no soldering.
[DigiKey 1528-1373-ND](https://www.digikey.com/en/products/detail/adafruit-industries-llc/2348/5629421)
($22.50) ·
[adafruit.com/product/2348](https://www.adafruit.com/product/2348)

### Adafruit 16-Channel PWM/Servo HAT — servo/PWM control

16 servos or PWM outputs over I2C; Adafruit explicitly lists Pi 3 as
supported. Requires light soldering of headers.
[DigiKey 1528-1372-ND](https://www.digikey.com/en/products/detail/adafruit-industries-llc/2327/5629420)
· [adafruit.com/product/2327](https://www.adafruit.com/product/2327) ($17.50)

### Pimoroni Scroll pHAT HD — LED matrix display

17×7 pixel LED matrix with per-pixel brightness; compatible with Pi
3/2/B+/A+/Zero. pHAT form factor (Zero-sized) but plugs onto the
standard 40-pin header fine.
[shop.pimoroni.com/products/scroll-phat-hd](https://shop.pimoroni.com/products/scroll-phat-hd) ·
DigiKey PIM268 is obsolete — current part is **PIM491**
([datasheet](https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/826/Scroll_pHAT_HD_Web.pdf))

### Pimoroni Enviro+ — environmental sensors + LCD

Temp/pressure/humidity, light, gas, noise, mic, 0.96" colour LCD.
Datasheet: "compatible with all 40-pin header Raspberry Pi models."
[shop.pimoroni.com/products/enviro](https://shop.pimoroni.com/en-us/products/enviro) ·
DigiKey [PIM458](https://www.digikey.com/en/products/detail/pimoroni-ltd/PIM458/) (~$62)

### Adafruit Perma-Proto HAT for Pi Mini — prototyping

Solderable breadboard-style proto area that plugs onto the GPIO
header. 2×20 header fits the Pi 3B mechanically.
[DigiKey 1528-1371-ND](https://www.digikey.com/en/products/detail/adafruit-industries-llc/2310/5629417) (~$5) ·
[adafruit.com/product/2310](https://www.adafruit.com/product/2310)

### Pi Crust ProtoHAT — prototyping w/ EEPROM

Proto area + full GPIO breakout + EEPROM for HAT identification.
Compatible with Pi 2/3/3B+ per datasheet.
[chicagodist.com](https://chicagodist.com/products/pi-crust-protohat) ($9.99, in stock) ·
[Pi Supply](https://uk.pi-supply.com/products/pi-crust-protohat)

### Pimoroni Pico HAT Hacker / Mini Black HAT Hack3r — GPIO access tools

Skinny labeled breakout / debug board giving access to all 40 GPIO
pins **while a HAT is attached** — the right tool for developing
the Game HAT input bridge or probing custom controls.
[Pico HAT Hacker](https://www.adafruit.com/product/3577) (~$5) ·
[Mini Black HAT Hack3r](https://shop.pimoroni.com/products/mini-black-hat-hack3r)

### GPIO → breadboard breakouts (not HATs, but the right tool)

Small PCBs that move the Pi's 40-pin header onto solderless-
breadboard-friendly spacing. Options at DigiKey:

| Part | What it is | Price (DigiKey) |
|---|---|---|
| [Adafruit 2028 — T-Cobbler Plus](https://www.digikey.com/en/products/detail/adafruit-industries-llc/2028/5699179) (`1528-1424-ND`) | Ribbon cable + labeled T-shaped breakout; plugs into breadboard | ~$11.97 |
| [Adafruit 2029 — Cobbler Plus](https://www.adafruit.com/product/2029) | Compact version of the same; Adafruit lists DigiKey as distributor | ~$6.50 (Adafruit) |
| [Adafruit 2270 — IDC Breakout Helper](https://www.digikey.com/en/products/detail/adafruit-industries-llc/2270/5774226) (`1528-1500-ND`) | "Poor man's cobbler": pin-through socket + header straddles a breadboard; needs a separate 40-pin IDC ribbon cable | **$2.25** |
| [Adafruit 1988 — GPIO Ribbon Cable](https://www.digikey.com/en/products/detail/adafruit-industries-llc/1988/7241480) (`1528-2235-ND`) | 40-pin ribbon cable, 6", Pi 3 compatible — spare or for the 2270 | $4.38 |

All are Pi 3 compatible (40-pin header). The T-Cobbler is the
nicest (labeled pins, no soldering); the 2270 + 1988 cable is the
budget option; the 2029 is the compact middle ground.

### Starter prototyping kit (minimum viable)

For simply poking at GPIO before committing to a HAT or custom PCB,
a ribbon + breadboard + jumpers is enough — no breakout board
required:

| Part | Price (DigiKey) | Notes |
|---|---|---|
| [DFRobot FIT0096 — half-size breadboard](https://www.digikey.com/en/products/filter/solderless-breadboards/638) | $4.65 | 400 tie points, 7k+ in stock; best value |
| [Adafruit 4539 — half-size w/ mounting](https://www.digikey.com/en/products/detail/adafruit-industries-llc/4539/12082396) (`1528-4539-ND`) | ~$8 | Same 400 points + adhesive backing and M2 mounting holes |
| [Adafruit 1988 — GPIO ribbon](https://www.digikey.com/en/products/detail/adafruit-industries-llc/1988/7241480) (`1528-2235-ND`) | $4.38 | 40-pin IDC cable, Pi 3 compatible |
| [Digilent 310-001 — 140pc jumper kit](https://www.digikey.com/en/products/detail/digilent-inc/310-001/4090056) (`1286-1126-ND`) | ~$7 | Assorted M/M, M/F, F/F — best bang for buck |
| [DigiKey Standard kits](https://www.digikey.com/en/product-highlight/d/d/digikey-standard/jumper-wire-kits) | ~$10.86–12.32 | 20 wires/color-assorted; `DKS-20MM-20` (M/M), `DKS-20MF-20` (M/F), `DKS-20FF-20` (F/F), 20 cm |

Only a handful of the 40 pins are needed for input work, so jumper
the specific GPIO lines you use rather than breaking out everything.
Caveat: the ribbon's IDC socket grips **male header pins** —
breadboard jumper posts (~0.64 mm) usually fit, but if connections
are flaky that's the upgrade point for the T-Cobbler, which converts
the ribbon to proper breadboard rows.

### Permanent GPIO breakout (post-prototype)

Once a circuit is proven on the breadboard, move to a permanent
IDC-to-screw-terminal breakout — the ribbon plugs into a keyed
socket and stays; field wiring lands on screw terminals:

| Board | Price | Notes |
|---|---|---|
| [Adafruit 4437 — DIN Rail IDC→Terminal Block](https://www.digikey.com/en/products/detail/adafruit-industries-llc/4437/11569131) (`1528-4437-ND`) | ~$14 | IDC in → 40 screw terminals; DigiKey stocks it |
| [Senova DIN 40-Pin Breakout](https://senovasys.com/store/din-40-pin-breakout) | $24.95 | Same, but every terminal labeled; keyed IDC |
| [Geekworm G469](https://geekworm.com/products/g469) | ~$12 | Plugs onto header directly — no ribbon needed; screw terminals for all 40 pins |

If going fully permanent, the G469 skips the ribbon entirely; the
IDC breakouts keep the T-Cobbler/cable chain for bench access.

**Custom PCB note:** the ribbon ends in standard 2×20 IDC sockets —
they mate with a plain 2×20 male header. If your own PCB already
has the Pi pinout footprint, just solder a header on (e.g. Würth
WR-BHD shrouded keyed box header, DigiKey `732-5401-ND`, ~$0.30)
and the ribbon plugs in permanently — no adapter needed.

## HATs that will NOT fit Pi 3B (non-plus)

| Board | Reason |
|---|---|
| Raspberry Pi PoE HAT | Requires 3B+/Pi 4 PoE pins |
| DFRobot IO Expansion HAT (DFR0566) | Pi 4B/3B+ only |
| Raspberry Pi AI HAT / AI HAT+ | Pi 5 only |

For wired networking on the 3B, use a USB Ethernet adapter instead
of PoE.

## Compatibility quick-check

| HAT | Pi 3B (non-plus) |
|---|---|
| Waveshare GamePi43 | Yes (officially listed) |
| Waveshare Game HAT | Yes (officially listed) |
| Sense HAT | Yes (any 40-pin Pi) |
| DC & Stepper Motor HAT | Yes (2×20 header) |
| 16-Channel PWM/Servo HAT | Yes (Pi 3 listed) |
| Scroll pHAT HD / Enviro+ | Yes (40-pin header) |
| Proto HATs (Perma-Proto, Pi Crust) | Yes |
| Hack3r / Pico HAT Hacker | Yes |
| PoE HAT / DFR0566 / AI HAT+ | **No** |

## References

- [Official GPIO pinout diagram](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html#gpio)
- [HAT+ specification (PDF)](https://pip-assets.raspberrypi.com/categories/685-app-notes-guides-whitepapers/documents/RP-008281-DS-1-hat-plus-specification.pdf)
- [Waveshare GamePi43 wiki](https://www.waveshare.com/wiki/GamePi43)
- [Waveshare Game HAT wiki](https://www.waveshare.com/wiki/Game_HAT)
- [DigiKey — Top 10 HATs and pHATs](https://www.digikey.com/en/maker/blogs/2018/the-top-10-hats-and-phats-for-raspberry-pi)
