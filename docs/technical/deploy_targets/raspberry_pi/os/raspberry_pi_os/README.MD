# Flashing Raspberry Pi OS Lite (64-bit)

Step-by-step for putting **Raspberry Pi OS Lite 64-bit** (Bookworm)
on a microSD card and booting a Pi 3 headless. This is the
recommended OS for a dedicated game-console build — smallest
footprint, `aarch64` for the `arm64` Godot export. For the general
first-boot overview see [../../setup/README.MD](../../setup/README.MD).
For other OS options (emulation distros etc.) see
[../README.MD](../README.MD).

## What you're downloading

- **OS**: Raspberry Pi OS Lite (64-bit) — no desktop, console only.
  Bookworm is the current release.
- **Why Lite**: frees ~300+ MB of RAM vs the desktop image — the
  single biggest performance lever on a 1 GB Pi 3. You manage it
  over SSH anyway.
- **Why 64-bit**: `uname -m` → `aarch64`, matching the `arm64`
  Godot export template and Rust `aarch64-unknown-linux-gnu` target.

Get it via **Raspberry Pi Imager** (recommended — it writes the
image *and* applies your customization in one pass) or direct image
download from
<https://www.raspberrypi.com/software/operating-systems/>.

## Method 1: Raspberry Pi Imager (recommended)

1. Install Imager on your dev machine
   (<https://www.raspberrypi.com/software/>).
2. Insert the microSD card.
3. **Device**: Raspberry Pi 3 · **OS**: *Raspberry Pi OS Lite
   (64-bit)* · **Storage**: the card (double-check — it erases
   everything).
4. Click the **gear icon** *before* writing and set:
   - **Hostname**: e.g. `pi3`
   - **Username + password**: required — the old `pi`/`raspberry`
     login no longer exists
   - **Wi-Fi**: SSID, password, **country** (required — the Pi
     won't join Wi-Fi without it; Pi 3 is 2.4 GHz only)
   - **SSH**: enable "SSH" (password auth is fine to start)
   - Locale/timezone optional
5. Write → verify → safely eject.

## Method 2: Manual flash (no Imager)

1. Download the Lite 64-bit `.img.xz` and flash it with
   **balenaEtcher**, **Rufus** (DD mode), or `dd`/`Raspberry Pi
   Imager CLI`.
2. After flashing, the card has a `boot` (FAT32) partition —
   Imager isn't there to customize it, so do it by hand:
   - **User**: create `userconf.txt` on the FAT32 boot partition
     (shows as `bootfs`/`boot` on Windows) containing
     `username:encrypted-password` — generate the hash on any
     Linux box with `openssl passwd -6 'yourpassword'`.
   - **SSH**: `touch ssh` on the same partition (empty file named
     `ssh`).
   - **Wi-Fi** (headless, no ethernet): Bookworm uses
     NetworkManager, so the reliable manual path is to boot once
     on Ethernet and configure Wi-Fi afterwards
     (`sudo raspi-config` → Localisation and Network, or `nmcli`).
     If you must go fully headless, use Imager's Wi-Fi
     customization — hand-writing NM keyfiles onto the boot
     partition is release-dependent and error-prone.
   - Easiest reliable path: **flash once with Ethernet attached**,
     SSH in, then `sudo raspi-config` → Localisation/Network to
     set Wi-Fi. Avoids guessing config file locations across
     releases.
3. Safely eject, insert into the Pi 3, power on.

## First boot (headless)

1. Ethernet first if possible; otherwise rely on the preconfigured
   Wi-Fi.
2. Wait 1–3 minutes — first boot expands the filesystem and applies
   OS customization.
3. Find the Pi: `ping pi3.local` (mDNS) or check your router's
   client list for the hostname/IP.
4. `ssh <user>@pi3.local` (or the IP).

## Post-flash checklist

```bash
uname -m                 # must print aarch64
free -h                  # Lite idles with ~700+ MB available
df -h /                  # filesystem expanded to full card
vcgencmd measure_temp    # baseline temp
sudo apt update && sudo apt full-upgrade -y
```

- [ ] `aarch64` confirmed → `arm64` export path is correct
- [ ] SSH working; password auth or set up keys
- [ ] Decide Wi-Fi vs Ethernet (`sudo raspi-config` or `nmcli`)
- [ ] Audio: `sudo apt install alsa-utils`, then
      `sudo raspi-config` → System Options → Audio (HDMI vs jack)
- [ ] Enable interfaces the project needs later:
      `sudo raspi-config` → Interface Options (I2C/SPI/UART for
      HATs and the GPIO input bridge)
- [ ] Optional RAM trim: `gpu_mem=128` in `/boot/firmware/config.txt`
      frees memory for the CPU. This is especially relevant if testing
      Mesa software rendering, but it does not make the Pi 3 GPU
      compatible with Godot 4.

## Troubleshooting

- **No SSH / no ping**: Ethernet first to isolate Wi-Fi config;
  confirm `ssh` file / OS customization was applied.
- **Won't boot at all**: red PWR LED solid + ACT off → power supply
  or unseated card. Use a real 5 V/2.5 A supply.
- **Boot loops**: almost always power — phone chargers cause this.
- **Card won't reflash on Windows**: Imager's erase handles odd
  partition tables; otherwise SD Memory Card Formatter.
- **Wi-Fi won't join**: country unset is the usual cause; Pi 3 is
  2.4 GHz only — a 5 GHz-only network will never connect.

## Next step

Once SSH'd in and `uname -m` says `aarch64`, use the Linux arm64 CI
artifact or follow
[../../RASPBERRY_PI_3.MD](../../RASPBERRY_PI_3.MD) for the Godot
`arm64` export path.
