# RetroArch on Raspberry Pi OS Lite

Standalone RetroArch install for the Pi 3 — runs alongside
`godot/board_games_godot3` on the same Lite 64-bit card, unlike the
dedicated emulation distros in [os/](os/) which take over the whole
system.

## Install

```bash
sudo apt update && sudo apt install -y retroarch
```

If the distro package is missing or too old, RetroArch's buildbot
provides ARM Linux binaries:
<https://buildbot.libretro.com/stable/latest/apple/osx/arm64/> is
macOS — for Linux ARM use the latest stable tarball from
<https://www.libretro.com/platforms/console/raspberry-pi/> or the
generic ARMv8 build on the
[buildbot](https://buildbot.libretro.com/). Extract and run the
included `retroarch` binary — no installer needed.

First run: `retroarch` from the terminal, or add a desktop entry
later if you install a GUI.

## Pi 3 configuration

Defaults mostly work, but set these in
`~/.config/retroarch/retroarch.cfg` (or via the menu:
*Settings → Driver*):

| Setting | Value | Why |
|---|---|---|
| `video_driver` | `gl` | Pi 3 exposes GL 2.1/GLES 2.0-era APIs, enough for RetroArch; this is unrelated to Godot 4's GLES3 requirement |
| `audio_driver` | `alsathread` | Lite has no PulseAudio/PipeWire server by default; threaded ALSA avoids RetroArch audio stutter |
| `audio_device` | `plughw:CARD=vc4hdmi,DEV=0` | Select HDMI audio explicitly instead of the default headphone output |
| `aspect_ratio` | `4:3` | Correct for most retro content; use `core` option to auto-fit |
| `video_fullscreen` | `true` | Kiosk-style console use |
| `video_threaded` | `true` | Helps on the quad-core A53 |
| `runahead` | `1` or `2` | Frame-delay trade for input latency; optional |

The HDMI audio settings are tracked as the small overlay
[`hdmi-audio.cfg`](hdmi-audio.cfg). Apply them without copying the whole
mutable `retroarch.cfg` into the repo:

```bash
retroarch --appendconfig /home/pi/godot-tetris/docs/technical/deploy_targets/raspberry_pi/retroarch/hdmi-audio.cfg
```

On-screen keyboard / menu navigation: arrow keys + Enter +
Space/Shift work out of the box. For gamepad support plug in any
USB controller — RetroArch auto-detects most (DualShock, Xbox,
8BitDo, etc.).

## Cores

*Main Menu → Online Updater → Core Downloader* — pick per-system
cores. On Pi 3 stick to the light ones:

- **Flawless**: NES, SNES, GB/GBC/GBA, Genesis/Mega Drive, PS1
  (mostly), arcade (FBNeo/MAME 2003-Plus subset)
- **Borderline**: Nintendo 64 (some games), Dreamcast (a few 2D
  titles), PSP (2D only)
- **Skip**: GameCube, Wii, PS2, Saturn — not happening on 1 GB /
  VideoCore IV

BIOS files for PS1/N64/etc. go in
`~/.config/retroarch/system/` — you must own the games/consoles
to dump them; RetroArch doesn't ship them.

## Input — Game HAT note

The Game HAT's GPIO buttons are **not** seen by RetroArch
automatically — they need the GPIO→input bridge documented in
[RASPBERRY_PI_3.MD](../RASPBERRY_PI_3.MD) to appear as a joypad
device. Until that exists, a USB gamepad is the working path. If
using Batocera/Lakka/Recalbox instead (see [os/](os/)), several
have Game HAT support built in.

## RAM reality check

1 GB total: OS ~200 MB, RetroArch ~100–300 MB depending on core.
Close the Godot editor and other services before playing:
`sudo systemctl stop bluetooth` if unused, avoid running the
GDNative build at the same time.

## Verify

```bash
retroarch --version
retroarch -L /path/to/core.so /path/to/game.rom   # headless test
```
