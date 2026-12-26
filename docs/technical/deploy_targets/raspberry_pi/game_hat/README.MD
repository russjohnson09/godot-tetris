# Game HAT — hardware list (DigiKey sourcing)

Complete parts list for the Waveshare Game HAT handheld build.
The HAT itself is **$44.95 at
[PiShop.us](https://www.pishop.us/product/game-hat-for-raspberry-pi/)**
(SKU 2149) — it's not stocked at DigiKey, so order it separately.
Everything else below can go in one DigiKey shipment.

## Included with the Game HAT

- Game HAT board (3.5" 480×320 IPS, GPIO buttons, speaker, charge
  circuit)
- Acrylic case
- HDMI connector (ribbon-to-HDMI for the Pi's display)
- RPi screws pack

## Required — not included

| Part | DigiKey PN | ~Price | Notes |
|---|---|---|---|
| 18650 Li-ion cell, 3400 mAh | Ultralast `UL1865-34-2P` — [3145-UL1865-34-2P-ND](https://www.digikey.com/en/products/detail/dantona-industries/UL1865-34-2P/13692683) | ~$8–12 | 3.7 V, button-top, protected. **Mandatory** — the HAT won't run without it. PiShop sells a 2200 mAh version if you want matching capacity |
| 18650 battery holder w/ leads | MPD `BH-18650-W` — [BH-18650-W-ND](https://www.digikey.com/en/products/detail/mpd-memory-protection-devices/BH-18650-W/3029217) or MPD `BK-18650-PC2` | $3.64 / $2.75 | Only if your cell doesn't have pre-attached leads — check the Waveshare wiki for the expected connector before buying |

## Required — core Pi hardware (already on hand or separate order)

| Part | Notes |
|---|---|
| Raspberry Pi 3 Model B | The HAT is officially compatible with 3B |
| microSD card | 16–32 GB for the OS image — see [../os/](../os/) |
| 5 V / 2.5 A micro-USB PSU | For flashing/charging; the HAT's battery powers the Pi once assembled |
| Heatsinks | See [../heatsinks/](../heatsinks/) — the 3 mm mini (`1528-1693-ND` family) fits the case height budget better than the 8 mm standard |

## Optional / situational

| Part | DigiKey PN | Notes |
|---|---|---|
| 2×20 shrouded header | Würth `732-5401-ND` | Only if soldering your own carrier board — the HAT plugs onto the Pi's existing header directly |
| M2.5 nylon standoffs | assorted | Only if stacking the HAT above another board — the Game HAT mounts flush |
| USB gamepad | — | The HAT's GPIO buttons are fixed-function; a USB gamepad is the escape hatch if Klondike needs more inputs |

## Ordering strategy

1. **PiShop**: Game HAT ($44.95) + optionally their matched 18650
   ($~10).
2. **One DigiKey order**: 18650 cell + holder + heatsink + microSD +
   any prototyping parts from [../hats/README.MD](../hats/README.MD) —
   flat $4.99 shipping covers all of it.

## Open questions to verify before ordering

- **Battery connector**: confirm on the
  [Waveshare Game HAT wiki](https://www.waveshare.com/wiki/Game_HAT)
  whether it expects bare wires, a JST plug, or a specific holder —
  determines whether the battery holder above is needed at all.
- **Charge input**: how the HAT charges the cell (GPIO 5 V vs its
  own input) affects whether the Pi needs mains power while
  charging.
