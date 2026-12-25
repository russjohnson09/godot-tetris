# Raspberry Pi 3 — first boot from SD card

Step-by-step guide to getting a Raspberry Pi 3 Model B running from a
microSD card. This covers OS install and first boot only; exporting and
running `godot/board_games` on the Pi is covered in
[`../RASPBERRY_PI_3.MD`](../RASPBERRY_PI_3.MD).

## Hardware checklist

- Raspberry Pi 3 Model B
- microSD card, **Class 10 / UHS-I or better, 16 GB minimum** (32 GB
  recommended — OS + Godot export + headroom)
- 5 V / 2.5 A micro-USB power supply (underpowered supplies cause
  throttling and random reboots — this is the #1 first-boot problem)
- Micro-USB cable and HDMI display/monitor (optional but recommended
  for the first boot)
- USB keyboard/mouse if using the desktop image
- Ethernet cable, or the Pi's onboard Wi-Fi (2.4 GHz only on Pi 3)

## 1. Pick the OS — this decides the Godot export arch

The architecture of the OS you flash determines whether you must export
Godot templates as `arm64` or `arm32`. Decide **before** flashing:

| OS image | `uname -m` on target | Godot export arch |
|---|---|---|
| Raspberry Pi OS **64-bit** (Bookworm, late-2023+ builds) | `aarch64` | `arm64` |
| Raspberry Pi OS **32-bit** | `armv7l` | `arm32` |
| Ubuntu Server/Desktop 23.10+ arm64 | `aarch64` | `arm64` |

When in doubt, choose the **32-bit** Raspberry Pi OS — it runs on every
Pi 3 and pairs with the `arm32` export, which the deploy-target doc
notes is the safer choice for this project's 1 GB RAM budget. If you
plan to build the Rust GDExtensions for the Pi, a 64-bit OS is easier
to cross-compile for (`aarch64-unknown-linux-gnu`), but both triples
work. Details and trade-offs: `../RASPBERRY_PI_3.MD`.

## 2. Flash the SD card

For the recommended OS — **Raspberry Pi OS Lite (64-bit)** — see
the dedicated guide: [`../os/raspberry_pi_os/README.MD`](../os/raspberry_pi_os/README.MD).
The short version:

1. On your dev machine, install **Raspberry Pi Imager**
   (<https://www.raspberrypi.com/software/>) — it runs on Windows,
   macOS, and Linux and handles OS + customization in one pass.
2. Insert the microSD card (use a USB adapter if needed).
3. In Imager:
   - **Device**: Raspberry Pi 3
   - **OS**: choose **Raspberry Pi OS (64-bit)** or
     **Raspberry Pi OS (32-bit)** per the table above — *not* the
     "with desktop and recommended software" variant unless you want
     the heavier image; the plain desktop or Lite image is smaller.
   - **Storage**: the microSD card. **Double-check this** — Imager
     will erase the whole device.
4. Before writing, click the **gear icon (OS customization)** and set:
   - **Hostname** (e.g. `pi3`) — makes it reachable as
     `pi3.local` / `pi3` on the network
   - **Username and password** (the default `pi`/`raspberry` login
     was removed in current images — you *must* set one)
   - **Wi-Fi** SSID/password + country (required for headless/Lite
     setups on 2.4 GHz)
   - **SSH**: enable, optionally "password authentication"
5. Write, wait for verify to finish, then **safely eject** the card.

Alternatives to Imager: `dd`/`Raspberry Pi OS Lite` image + manual
`userconf.txt`, or `rpi-imager` CLI. Imager is the least error-prone.

## 3. Boot the Pi

1. Insert the microSD into the slot on the **underside** of the board
   (contacts facing the board).
2. Connect Ethernet (easiest first boot) or rely on the preconfigured
   Wi-Fi.
3. Connect HDMI to a monitor and power via the micro-USB port.
4. First boot takes 1–3 minutes: the OS expands the filesystem to
   fill the card, applies OS customization, and reboots once.

## 4. Verify it works

- **With a monitor**: you should reach the desktop (desktop image) or
  a login prompt (Lite). Log in with the username/password you set in
  Imager.
- **Headless** (Lite image, no monitor): from another machine on the
  same network —

  ```bash
  ssh <user>@pi3.local        # or the IP shown by your router
  ```

- On the Pi, confirm the architecture matches what you planned:

  ```bash
  uname -m    # aarch64 -> export arm64, armv7l -> export arm32
  ```

## 5. Post-boot checklist

- [ ] `uname -m` recorded; Godot export arch chosen accordingly
- [ ] OS updated: `sudo apt update && sudo apt full-upgrade -y`
      (skip if you want a reproducible baseline — but update before
      reporting bugs)
- [ ] Enough free space: `df -h /` shows most of the card available
      (filesystem expansion ran on first boot)
- [ ] Memory baseline: `free -h` — expect ~700–800 MB available on a
      Lite install; the desktop image leaves noticeably less
- [ ] Audio output decided: `raspi-config` → System Options →
      Audio, or `aplay -l` to list devices (HDMI vs 3.5 mm jack)
- [ ] Hostname set: if skipped in Imager it defaults to
      `raspberrypi` — rename with `sudo hostnamectl set-hostname pi3`
      (takes effect after reboot) or raspi-config → System Options →
      Hostname
- [ ] Keyboard layout correct: `sudo raspi-config` → Localisation
      Options → Keyboard — a wrong layout makes characters like `|`
      type the wrong symbol, which breaks pasted shell commands
- [ ] Wi-Fi connected: `nmcli device status` shows `wlan0`
      connected — on Lite use `sudo nmcli device wifi connect
      "SSID" password "pass"` (the raspi-config wireless wizard
      errors out on Bookworm's NetworkManager stack; see
      Troubleshooting)
- [ ] Next step: follow `../RASPBERRY_PI_3.MD` for the
      Godot export and GDExtension cross-compile
- [ ] Optional: install Devin CLI — see
      [`../devin_cli/README.MD`](../devin_cli/README.MD)

## Troubleshooting

- **No video / no boot**: red PWR LED solid, ACT LED off → bad power
  supply or unseated card. ACT blinking patterns are documented in
  the official "ACT LED" docs.
- **Boot loops / random reboots**: almost always power — use a
  branded 5 V/2.5 A supply, not a phone charger.
- **Can't SSH in**: confirm SSH was enabled in OS customization;
  check the Pi's IP in your router's client list; try Ethernet first
  to rule out Wi-Fi config issues.
- **`ERROR RUNNING S1-WIRELESS LAN` in raspi-config**: the wizard
  expects the old wpa_supplicant/dhcpcd stack; Bookworm uses
  NetworkManager. Use `sudo nmcli device wifi connect "SSID"
  password "pass"` instead — it saves a persistent profile that
  auto-connects on boot. Set the regulatory domain if needed:
  `sudo nmcli general country US`.
- **Pi sees only a `-5G` SSID**: the Pi 3 has no 5 GHz radio —
  connect to the router's 2.4 GHz network (usually the same name
  without the suffix, possibly a different password).
- **Wrong characters when typing (e.g. `|` produces something
  else)**: keyboard layout mismatch — `sudo raspi-config` →
  Localisation Options → Keyboard, or
  `sudo dpkg-reconfigure keyboard-configuration`. Pasting
  multi-line commands can also mangle pipes; splitting commands
  into separate lines avoids the issue entirely.
- **Card won't re-flash**: on Windows, Imager's "erase" handles
  cards with odd partition tables; otherwise use SD Memory Card
  Formatter.
