# Raspberry Pi 3 — first boot from SD card

Step-by-step guide to getting a Raspberry Pi 3 Model B running from a
microSD card. This covers OS install and first boot only; exporting and
running `godot/board_games_godot3` on the Pi is covered in
[`../RASPBERRY_PI_3.MD`](../RASPBERRY_PI_3.MD).

## Hardware checklist

- Raspberry Pi 3 Model B
- microSD card, **Class 10 / UHS-I or better, 16 GB minimum** (32 GB
  recommended — OS + Godot export + headroom). The Pi 3 also supports
  64 GB and larger SDXC cards; higher capacity does not increase the
  Pi 3's card-interface speed, so prioritize a reputable A1-rated card
  over expensive high-speed UHS-II marketing.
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
plan to build the Rust GDNative extensions for the Pi, a 64-bit OS is easier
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
      Godot export and GDNative extension cross-compile
- [ ] Building/running the Godot 3 GDNative games on-device? See
      [`godot3/README.MD`](godot3/README.MD) — Godot 3.6 binary +
      `godot`/`godot3` symlinks, cargo on PATH, and the libclang
      setup needed to build the GDNative crates
- [ ] Optional: install Devin CLI — see
      [`../devin_cli/README.MD`](../devin_cli/README.MD)

## Migrating an existing card to a larger card

A raw image clone is the simplest way to move a configured system to a
larger card. It preserves the OS, user accounts, installed packages,
SSH keys, emulator configuration, game saves, and project files exactly
as they were. Cloning from 32 GB to 64 GB is straightforward because
the target has more capacity than the source.

### Before cloning

- **Do not clone the card while the Pi is running from it.** Shut down
  the Pi and move the card to another computer. Copying a mounted,
  actively changing root filesystem can produce an inconsistent image.
- A raw image copies the whole card, including unallocated space. Expect
  an uncompressed 32 GB card image to require up to 32 GB of free storage,
  even if the filesystem contains much less data.
- If storing the image on a removable drive, avoid FAT32 because its
  4 GB maximum file size is too small. Use ext4, exFAT, NTFS, or another
  filesystem that supports large files.
- Confirm the target card is at least as large as the source in actual
  sectors. Different nominally "32 GB" cards can vary slightly. Moving
  from 32 GB to 64 GB avoids this edge case.
- Keep the original card unchanged until the clone has booted and been
  verified. It is the rollback copy.

### GUI method

On Linux, **GNOME Disks** can create and restore disk images:

1. Insert the source card and open GNOME Disks.
2. Select the whole card device in the left pane — not one of its
   partitions.
3. Use the disk menu → **Create Disk Image**. Save the image somewhere
   with enough free space.
4. Remove the source card, insert the target card, and select it in
   GNOME Disks.
5. Use the disk menu → **Restore Disk Image**, choose the saved image,
   and write it to the target.
6. Safely eject the target card.

On Windows, **Win32 Disk Imager** can perform the equivalent read/write
operation:

1. Insert the source card, choose its drive letter, enter a destination
   `.img` filename, and click **Read**.
2. Remove the source card and insert the larger target card.
3. Select the saved `.img`, confirm the target device letter carefully,
   and click **Write**.

Raspberry Pi Imager can also write an existing image through its **Use
custom** OS selection, but it is primarily a writer rather than a backup
tool; use another utility to read the source card first.

### Linux command-line method

`dd` is effective but unforgiving: selecting the wrong output device can
erase the computer's system disk. Replace `/dev/sdX` and `/dev/sdY` with
the actual **whole-disk** devices. Do not use partition names such as
`/dev/sdX1`.

1. Before inserting the card, list existing storage:

   ```bash
   lsblk -o NAME,SIZE,MODEL,TRAN,MOUNTPOINTS
   ```

2. Insert the card and run the same command again. The new entry is the
   card. USB card readers normally appear as `/dev/sdX`; internal readers
   may appear as `/dev/mmcblkN`.

3. Unmount any automatically mounted partitions from the source card:

   ```bash
   lsblk -lnpo NAME /dev/sdX | tail -n +2 | xargs -r sudo umount
   ```

4. Read the source card into a compressed image:

   ```bash
   sudo dd if=/dev/sdX bs=4M status=progress | gzip -c > pi-32gb.img.gz
   sync
   ```

5. Remove the source card, insert the target card, identify it as
   `/dev/sdY`, and write the image:

   ```bash
   gunzip -c pi-32gb.img.gz | sudo dd of=/dev/sdY bs=4M status=progress conv=fsync
   sync
   ```

6. Safely eject the target card. Retain `pi-32gb.img.gz` as a backup if
   storage space permits.

The commands above copy every sector of the source device. This is why
selecting the whole disk correctly matters, and why a 32 GB source takes
time to read even when only a few gigabytes contain files.

### Expand the cloned filesystem

The cloned card initially keeps the source card's 32 GB partition layout;
the extra capacity on a 64 GB card is unallocated. Unlike a fresh
Raspberry Pi OS image, a clone normally does not automatically expand on
first boot because the original installation already performed that
one-time expansion.

Boot the Pi from the target card, then run:

```bash
sudo raspi-config --expand-rootfs
sudo reboot
```

After the reboot, verify that the root filesystem uses the additional
space:

```bash
df -h /
lsblk -o NAME,SIZE,FSTYPE,MOUNTPOINTS
```

On non-Raspberry Pi OS images, the equivalent operation is usually:

```bash
sudo growpart /dev/mmcblk0 2
sudo resize2fs /dev/mmcblk0p2
```

Adjust the partition numbers if the operating system uses a different
layout. Do not erase or reuse the original card until the expanded clone
has booted successfully and important files have been checked.

### Copying directly from the Pi

Raspberry Pi OS Desktop includes **SD Card Copier** (`piclone`), which
can copy the running system to a second card in a USB reader. It is
convenient when no other computer is available, but the offline image
method above is safer for archival because the source filesystem is not
changing during the copy. If using SD Card Copier, close applications,
let the copy finish without interruption, and test the target card before
relying on it.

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
