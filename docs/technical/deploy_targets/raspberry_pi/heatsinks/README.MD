# Heatsinks on the Raspberry Pi 3

The Pi 3's BCM2837 SoC (quad-core Cortex-A53 @ 1.2 GHz) is the
hottest chip on the board and the one that matters. When it reaches
**85 °C** the firmware throttles the CPU clock to stay under the
limit — a sustained game session in an enclosed case will hit this.
A heatsink doesn't make the Pi faster; it keeps the clocks from
dropping, which is where the real performance is.

## Which chips get a heatsink

A typical 3-piece kit (one large, two small) maps to:

| Chip | Location | Priority |
|---|---|---|
| **BCM2837 SoC** (CPU+GPU) | Large square chip, centre of the board | **Required** — the only one that really needs cooling |
| **LAN9514** USB/Ethernet controller | Small chip near the Ethernet jack | Optional — runs warm but much cooler than the SoC on later board revisions |
| **RAM** (LPDDR2) | **Underside** of the board — the Pi 3's RAM is on the bottom | Optional — warm under load, rarely throttles |

What you can skip:

- **Wi-Fi/BT module** (CYW43438, near the antenna): runs cool,
  doesn't need a sink.
- Don't bother chasing every chip — the common "cool all three"
  advice is partly a myth. Core Electronics' testing found the
  SoC is the only chip that genuinely needs it; the LAN chip only
  ran hot on early board revisions with a power-design quirk that
  was later fixed.

## How to attach

1. Power off, unplug everything, and ground yourself — the board is
   static-sensitive.
2. Wipe each chip with isopropyl alcohol to remove skin oils; the
   thermal tape won't stick to a dirty surface.
3. Peel the paper backing off the heatsink's pre-applied **thermal
   adhesive tape** and press it firmly onto the chip — align once,
   it doesn't reposition well. Use tweezers/forceps rather than
   fingers.
4. The RAM heatsink goes on the **bottom** of the board — note it
   may interfere with standoffs or a flat surface; check clearance
   before committing.
5. In an enclosed case (e.g. the Game HAT's acrylic shell) passive
   sinks rely on whatever airflow exists — a small fan helps a lot
   if temperatures still throttle.

Never use regular glue or paste alone — use the thermal tape/ pads
that come with the kit.

## Removing a heatsink

The tape is single-use — once peeled, it won't reliably re-stick, so
removal is really "replace," not "reposition."

1. **Shear, don't pull.** Work a thin plastic card (gift card, pick)
   or dental floss under one edge and roll/twist — the adhesive
   releases far easier under shear than straight pull. Avoid metal
   screwdrivers near components.
2. **Warm if stubborn.** Hairdryer on **low**, 6+ inches away, 10–20
   seconds — enough to soften the adhesive, nowhere near hot enough
   to matter. Skip heat guns entirely (300 °C+).
3. **Clean the residue.** Isopropyl alcohol (90%+) on a lint-free
   cloth or swab; a plastic scraper for stubborn spots. Inspect the
   chip for lifted solder mask before sticking the next sink on.
4. **Fresh tape for round two.** Either a new heatsink ($1) or a
   thin layer of replacement thermal tape.

## Verifying it works

```bash
vcgencmd measure_temp        # current SoC temp in °C
vcgencmd get_throttled      # bit 3 (0x8) = soft temp limit active now
                            # bit 16 (0x10000) = throttling has occurred
```

- Idle/desktop use: expect ~40–50 °C.
- Under game load, stock clocks want to stay under ~75–80 °C with a
  sink; if `measure_temp` sits near 85 °C or `get_throttled` shows
  `0x50000`, the sink isn't keeping up (case airflow or missing sink).

## Videos

- [How to Install Heat Sinks for Raspberry Pi 3 Model B+](https://www.youtube.com/watch?v=JFarNZ-WTXk)
  — Data Slayer, 2:43. Chip-by-chip walkthrough on the 3B+; good
  visual of which chips get sinks.
- [How to Install Raspberry Pi 3 Heat Sinks](https://www.youtube.com/watch?v=Xg5n56x9Y7A)
  — generic Pi 3 sink install.
- [Raspberry Pi 3 — heatsinks, acrylic housing and fan, measured
  temperatures](https://www.youtube.com/watch?v=e5yMbFIsDSU)
  — install plus before/after temps; useful for the Game HAT's
  enclosed-case scenario.
- [How to Cool Your Raspberry Pi — Myths Debunked](https://core-electronics.com.au/videos/how-to-cool-your-raspberry-pi-myths-debunked)
  — Core Electronics; explains why the SoC is the only chip that
  truly needs cooling.
- [Raspberry Pi 3: Extreme Passive Cooling](https://www.youtube.com/watch?v=1AYGnw6MwFM)
  — deeper DIY if the stock sink isn't enough.
- [How to Install Heat Sinks (Pi Zero/Zero 2 W)](https://www.youtube.com/watch?v=wgAxEDqVg28)
  — 30-second peel-and-stick demo of the basic technique.
- [Dual Fan Heatsink for Pi 3 B+ — thermal test](https://www.youtube.com/watch?v=j_QrsNwVwNA)
  — full kit install incl. Ethernet chip sink and underside RAM
  shim, with before/after temps.
- [How to Apply Thermal Interface Tape](https://www.qats.com/cms/2011/10/14/how-to-apply-thermal-interface-material-thermal-tape/)
  — ATS video/article: clean with alcohol, peel TIM, smooth out
  bubbles, press firmly.

Removing heatsinks / adhesive:

- [How to Remove Thermal Interface Material from a Heat Sink](https://www.youtube.com/watch?v=_Bj7RaU5rN0)
  — ATS lab demo: lifting tape with a blade edge, scraper technique,
  alcohol cleanup. Closest thing to a "correct" removal method.
- [How to Remove a Stuck Heatsink to CPU (Correctly)](https://www.youtube.com/watch?v=RvTM_NMsGmo)
  — careful prying technique for adhered sinks.
- [What happens if you use thermal GLUE instead of paste](https://www.youtube.com/watch?v=Zeda7qLteuI)
  — cautionary tale: what real adhesive (vs. tape) removal looks
  like — soak in high-% IPA/acetone, expect damage risk. Our sinks
  are tape, not glue, so this is the worst case to avoid.
- [Ryzen CPU stuck to cooler — here's how to remove it](https://www.youtube.com/watch?v=nV3je7BGB_4)
  — hairdryer + thin blade technique for heatsinks bonded with
  paste; the warming step applies to tape too.

## Board photos

Useful references for identifying the chips on a real Pi 3B:

- [Wikimedia Commons — Raspberry Pi 3 Model B category](https://commons.wikimedia.org/wiki/Category:Raspberry_Pi_3_Model_B)
  — high-res, freely licensed photos of each component:
  - [SoC (BCM2837)](https://commons.wikimedia.org/wiki/File:Raspberry_Pi_3_Broadcom_BCM2837_Main_Processor_-_SOC_(35761930473).jpg)
  - [LAN9514 USB/Ethernet controller](https://commons.wikimedia.org/wiki/File:Raspberry_Pi_3_LAN9514_USB_to_Ethernet_controller_(36571511715).jpg)
  - [RAM chip (underside)](https://commons.wikimedia.org/wiki/File:Raspberry_Pi_3_B8132B4PB-8D-F_DDR3_RAM_IC_(36524678586).jpg)
  - [Micro-SD slot](https://commons.wikimedia.org/wiki/File:Raspberry_Pi_3_Micro_SD_slot_(36524674006).jpg)
- [Pimoroni — "A deep dive into the Raspberry Pi 3 B+ hardware"](https://blog.pimoroni.com/a-deep-dive-into-the-raspberry-pi-3-b-hardware/)
  — board-to-board comparison photos; confirms SoC/LAN/RAM positions
  are essentially unchanged from the 3B to 3B+.
- [Make: — "Meet the new Raspberry Pi 3"](https://makezine.com/article/technology/raspberry-pi/meet-the-new-raspberry-pi-3/)
  — labeled top/bottom board photos naming each chip.

## Reference heatsink

The sizing baseline is a heatsink made specifically for this board:
[Adafruit #3083 — Aluminum Heat Sink for Raspberry Pi
3](https://www.adafruit.com/product/3083), **14 × 14 × 8 mm**, $1.50,
with thermal adhesive pre-applied. Its footprint is the SoC
package outline — use it as the reference when judging generic
3-piece kits: the large sink should be ~14 × 14 mm and sit fully on
the SoC without overhanging neighbors.

## Official documentation

- [Raspberry Pi 3 Model B — Product Information Portal](https://pip.raspberrypi.com/categories/520-raspberry-pi-3-model-b)
  — official product page; links datasheet, mechanical drawing,
  and reduced schematics.
- [Mechanical drawing PDF](https://pip-assets.raspberrypi.com/categories/520-raspberry-pi-3-model-b/documents/RP-008335-DS-1-raspberry-pi-3-b-mechanical-drawing.pdf)
  — board outline (85 × 56 mm), mounting holes, and per-component
  **Z-Height** callouts (the tallest parts are ~16 mm). Useful for
  checking heatsink/fan height clearance inside an enclosure, but
  **Raspberry Pi does not publish a heatsink specification** — the
  ~14 × 14 mm SoC footprint used for sizing is the package
  dimension, not an official recommendation.
- [Cooling a Raspberry Pi Device (whitepaper)](https://pip-assets.raspberrypi.com/product-information/p119flv9bbvu38ls02h98hufz8to)
  — official Raspberry Pi Ltd doc covering why Pis throttle and the
  cooling options (heatsinks, fans, cases, underclocking). Note it
  confirms you can't damage the board by running hot — throttling
  is protective, cooling just preserves clock speed.

## Shopping notes

Stick-on aluminum kits are $2–13 on eBay/Amazon; the Pi 3 needs no
special tooling. Any "Raspberry Pi 3/4/5 compatible" 3-piece kit
with thermal tape works. See the Game HAT section in
[../RASPBERRY_PI_3.MD](../RASPBERRY_PI_3.MD) — its acrylic case
makes a sink (and possibly a fan) a worthwhile add-on.
