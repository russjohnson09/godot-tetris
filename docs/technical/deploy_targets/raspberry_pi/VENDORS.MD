# Raspberry Pi — parts and vendors

Sourcing notes for the Pi 3 build: what to buy, where, and what
shipping actually costs. Prices checked Dec 2026 — re-verify before
ordering.

## Parts checklist

| Part | Notes |
|---|---|
| Raspberry Pi 3 Model B | The target board (quad A53 @ 1.2 GHz, 1 GB) |
| microSD card | 16–32 GB, Class 10 / UHS-I minimum; 32 GB recommended |
| 5 V / 2.5 A micro-USB PSU | Underpowered supplies cause throttling/reboots |
| HDMI cable + monitor | For first boot and development |
| USB keyboard/mouse | Development input; a USB gamepad works too |
| Heatsinks | Stick-on aluminum kit; see [heatsinks/](heatsinks/) |
| 2× matched 18650 Li-ion cells | **Required for the GamePi43** — not included; cells must fit the <67 mm holders |
| Waveshare GamePi43 Accessories Kit | Recommended PSP-style handheld display/input accessory |
| Waveshare Game HAT | Smaller/cheaper handheld alternative; uses one 18650 cell |
| Half-size solderless breadboard | 400 tie points; DFRobot FIT0096 $4.65 |
| GPIO ribbon cable (40-pin IDC) | Adafruit 1988, `1528-2235-ND`, $4.38 |
| Jumper wire kit | Digilent 310-001 (~$7) or DigiKey Standard kits |
| 2×20 shrouded header (optional) | Würth `732-5401-ND` ~$1.15 — for custom PCB GPIO footprint |

## Vendors

### DigiKey — recommended for small parts

- Sells Adafruit #3083 (the 14 × 14 × 8 mm reference heatsink),
  18650 cells/holders, SD cards, M2.5 standoffs, and general
  components for the Game HAT input work.
- Shipping is **flat per shipment**, not per item — bundle all small
  parts into one order:
  - USPS Ground Advantage: **$4.99**
  - UPS/FedEx Ground: **$8.49**
  - 2nd Day Air: $13.99
- No free-shipping threshold for regular orders (the old
  mail-a-check program ended Dec 2025).
- <https://www.digikey.com>

Heatsink options stocked at DigiKey (all stick-on, thermal adhesive
included):

| Part | Size (mm) | Price | DigiKey PN |
|---|---|---|---|
| Adafruit 3084 — Mini | 13 × 13 × 3.3 | $0.95 | [digikey.com](https://www.digikey.com/en/products/detail/adafruit-industries-llc/3084/6058479) |
| Adafruit 3083 — Standard (reference) | 14 × 14 × 8 | $1.50 | 1528-1697-ND |
| Adafruit 3082 — Tall | 15 × 15 × 15 | ~$2.50 | 1528-1693-ND |
| DFRobot FIT0542 — 3-pc kit | 14×14×7 + 9×9×5 + copper 12×12×1 | kit | [datasheet](https://media.digikey.com/pdf/Data%20Sheets/DFRobot%20PDFs/FIT0542_Web.pdf) |
| Seeed 110991327 — Pi 4B kit | kit | $0.99 | 1597-110991327-ND |

The **3084 mini (3 mm tall)** is the low-profile pick for tight
enclosures like the Game HAT case; Adafruit's own testing showed it
still lifts sustained clocks ~6% over a bare SoC (vs ~14% for the
8 mm version). See [heatsinks/](heatsinks/).

### Adafruit

- **#3083 Aluminum Heat Sink for Raspberry Pi 3 — $1.50**
  (14.0 × 13.8 × 8.2 mm, thermal adhesive pre-applied). This is the
  sizing reference documented in [heatsinks/](heatsinks/).
- Free shipping on orders **$75+**; below that, USPS Ground is
  roughly $4–6 — fine if you're already ordering Pi accessories,
  poor value for a $1.50 part alone.
- <https://www.adafruit.com/product/3083>

### eBay — cheapest heatsinks, check seller location

- Generic "3PCS aluminum heatsink kit for Raspberry Pi" listings
  run **$1–13**; quality is the same stick-on aluminum.
- US-based sellers worth knowing (as of Dec 2026):
  - MarleySupply (Phoenix, AZ) — 30 pc kit, $12.99, free 2–4 day
    shipping: <https://www.ebay.com/itm/227264031518>
  - fiderom_79 (Irving, TX) — 30 pc kit, $15.59, free standard:
    <https://www.ebay.com/itm/407251825653>
  - Vilros (Lakewood, NJ) — Pi heatsink set, $6.99, marketed for
    Pi 4 but same footprint family; verify photos:
    <https://www.ebay.com/itm/313133067075>
- Listings churn fast; search `raspberry pi 3 heatsink kit adhesive`
  and filter to US shipping. Avoid no-name China shipments unless
  you don't mind a 2–4 week wait.

### Waveshare — GamePi43 handheld kit

- **GamePi43 Accessories Kit — $59.99**: 4.3" 800×480 HDMI IPS,
  onboard speaker/earphone jack, digital GPIO controls, acrylic case,
  charge circuit for two 18650 cells. Pi, SD card, and batteries are
  not included. Full recommendation/caveats: [gamepi43/](gamepi43/).
- Buy the **Accessories Kit**, not the full GamePi43 kit, because the
  full kit bundles another Raspberry Pi.
- <https://www.waveshare.com/gamepi43-acce-us.htm>

### PiShop.us — Game HAT and Pi accessories

- **Waveshare Game HAT — $44.95** (SKU 2149): 3.5" 480×320 IPS,
  GPIO buttons, speaker, 18650 charge circuit. Battery sold
  separately. Full build parts list: [game_hat/](game_hat/).
- Also stocks 18650 cells, cases, and Pi accessories.
- <https://www.pishop.us/product/game-hat-for-raspberry-pi>

### Amazon — convenience fallback

- LoveRPi Performance Heatsink Set (~$4.50, Pi 3 B/B+ footprint,
  CPU + LAN coverage): <https://www.amazon.com/dp/B018BGRDVS>
- Generic 3-piece kits ~$2–8 if you want everything in one shipment
  with other Amazon orders.

## Ordering strategy

1. **One DigiKey order** for all small parts (~$25–30 total + $4.99
   shipping) — heatsink, 18650 + holder, SD card, standoffs, plus
   the prototyping kit (breadboard, ribbon, jumpers) if starting
   GPIO work — see [hats/](hats/).
2. **Waveshare direct or RobotShop** for the GamePi43 Accessories
   Kit; use **PiShop or Amazon** for the Game HAT alternative and any
   bulky items where their shipping beats DigiKey's flat rate.
3. Keep the Adafruit #3083 link as the *spec reference* for heatsink
   footprint even if you buy generic — the dimension justification
   is documented in [heatsinks/](heatsinks/).
