# GamePi43 — PSP-style handheld recommendation

The **Waveshare GamePi43 Accessories Kit** is the best off-the-shelf
match found for turning the project's **Raspberry Pi 3 Model B** into a
PSP-like handheld. Buy the accessories kit, not the full GamePi43 kit —
the full kit bundles another Raspberry Pi.

- Official product: [GamePi43 Accessories](https://www.waveshare.com/gamepi43-acce-us.htm)
  — **$59.99** as of Dec 2026; re-verify before ordering.
- Wiki/setup: [Waveshare GamePi43 wiki](https://www.waveshare.com/wiki/GamePi43)
- Alternate US seller: [RobotShop](https://www.robotshop.com/products/waveshare-gamepi43-add-ons-for-raspberry-pi-to-build-gamepi43-us)
  — about $65, listed in stock as of Dec 2026.

## Why it matches the requested build

| Requirement | GamePi43 |
|---|---|
| Pi 3 Model B compatible | Yes — Waveshare explicitly lists 3B |
| Built-in screen over HDMI | Yes — 4.3" IPS, 800×480, connected with the included HDMI adapter |
| Audio over HDMI | Yes — the HDMI display/input board feeds the onboard speaker and 3.5 mm earphone jack; configure HDMI audio (`hdmi_drive=2` where the OS does not default to it) |
| Battery location/charging | Yes — two 18650 cells, charge circuit, battery-level LEDs |
| Built-in buttons | Yes — d-pad, A/B/X/Y, Start, Select, hotkey, and two shoulder buttons |
| PSP-like form factor | Closest practical match — wide handheld shell and 800×480 widescreen display |
| True analog stick | **No** — this is the main missing feature |

## Parts not included

- Raspberry Pi 3 Model B and microSD card
- **Two matched 18650 cells**. Waveshare warns that cells must be the
  same type/brand, inserted with correct polarity, and short enough for
  the holders — some protected cells over 67 mm do not fit. Buy a
  reputable matched pair rather than mixing spare cells.
- A suitable 5 V power supply for charging. Waveshare's wiki calls for
  5 V/3 A when charging and playing.

## Important caveats

- **No true analog input.** The controls are digital GPIO switches.
  The smaller Waveshare Game HAT has a thumbstick-shaped control, but
  it is also exposed to Linux as digital directions, not analog axes.
  If real analog input becomes mandatory, plan on a custom ADC/
  microcontroller input board or a compact USB gamepad instead.
- **Not a formal HAT+ board.** It uses the GPIO header for power and
  controls plus an HDMI adapter for video/audio, but does not follow
  the official EEPROM/HAT+ specification. Functionally it is still the
  right kind of expansion kit for this build.
- **Input driver required.** RetroPie uses the `mk_arcade_joystick`
  GPIO driver. For `godot/board_games_godot3`, either reuse that kernel-driver
  approach so the controls appear as a Linux gamepad, or write the
  planned GPIO→input bridge.
- **Power transition reboots.** Waveshare notes that the Pi can reboot
  when the charge cable is inserted or removed, so save before changing
  power state.
- **Battery life is modest.** Waveshare's FAQ estimates roughly 2–3
  hours depending on the game/load.
- **Thermals still matter.** Install a low-profile heatsink before
  closing the acrylic case; see [../heatsinks/](../heatsinks/).

## Can true analog input be added?

Not directly. Raspberry Pi GPIO pins are **digital-only** — they read
high/low states and have no built-in analog-to-digital converter (ADC).
The GamePi43 also does not include an ADC or an analog stick, so both
the Pi and the accessory board would need additional hardware for real
analog axes.

Practical options, easiest first:

1. **Use a small USB controller or encoder.** A compact gamepad, or a
   microcontroller board such as an RP2040/Arduino/Teensy reading two
   potentiometers and presenting itself as a USB HID gamepad, is the
   most reliable option. Linux and Godot see ordinary analog axes with
   no custom kernel work.
2. **Add an ADC chip.** An MCP3008-style SPI ADC can read the
   X/Y potentiometer wipers, after which a userspace daemon can expose
   them through Linux `uinput`. This is compact but custom: the
   GamePi43 already uses several of the Pi's normal SPI/I2C-capable
   pins for buttons, so wiring/driver work must be planned against its
   pinout rather than assuming the stock SPI or I2C buses are free.
3. **Use the Game HAT's stick as a parts donor only with caution.** Its
   thumbstick is electrically exposed as digital directions. Even if
   the physical stick mechanism has usable potentiometers, recovering
   analog values would require reverse engineering/cutting into the
   board plus an ADC — not a plug-in upgrade.

There is also a mechanical problem: the stock GamePi43 shell has no
analog-stick opening or mounting provision. A true analog version means
case modification or a replacement 3D-printed front panel in addition
to the electronics. Since analog input is optional for this project,
the practical recommendation is to keep the stock digital controls
first and revisit analog only if a game actually needs it.

## GamePi43 vs Game HAT

| | GamePi43 | Game HAT |
|---|---|---|
| Display | 4.3" IPS, 800×480 | 3.5" IPS, 480×320 |
| Controls | d-pad + buttons + 2 shoulders | thumbstick-shaped digital control + buttons + 2 shoulders |
| True analog stick | No | No |
| Battery | 2×18650 | 1×18650 |
| Approx. board/kit price | $60 | $45 |
| Best use | PSP-like widescreen handheld | Smaller/cheaper handheld |

For this project's 1280×800 UI, the GamePi43's 800×480 display is the
better target: roughly 60–62.5% linear scale instead of the Game HAT's
roughly 37.5–40%. A handheld-specific UI layout is still recommended.

## Software display configuration

Waveshare's RetroPie instructions use a custom HDMI mode equivalent to:

```ini
hdmi_force_hotplug=1
hdmi_group=2
hdmi_mode=87
hdmi_cvt=800 480 60 6 0 0 0
```

For HDMI audio, ensure the OS/audio stack selects the HDMI output; on
legacy `config.txt` configurations `hdmi_drive=2` forces HDMI rather
than DVI mode. Validate both video and speaker/headphone output on the
target OS image before building the rest of the handheld software flow.
