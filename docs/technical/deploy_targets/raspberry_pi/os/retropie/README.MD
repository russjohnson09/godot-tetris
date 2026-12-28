# RetroPie

The original Pi retro-gaming setup — EmulationStation frontend +
RetroArch/libretro cores + optional standalone emulators, installed
on top of Raspberry Pi OS (or flashed as a ready image).

## Pi 3 specifics

- **Ready-made image**: last tagged release is **4.8 (March 2022)**.
  It covers Pi 1/Zero/2/3/4 — the Pi 3 image is **32-bit (armv7)**.
  No official 64-bit image for Pi 3.
- **64-bit option**: install the RetroPie-Setup script manually on
  **Raspberry Pi OS Lite 64-bit** — you get `aarch64` plus full
  Linux (SSH, apt, your Godot export). More setup work, but it's
  the only way to have emulation *and* aarch64 on one card.
- Download images: <https://retropie.org.uk/download/> ·
  docs: <https://retropie.org.uk/docs/> ·
  GitHub: <https://github.com/RetroPie/RetroPie-Setup>

## Strengths

- Deepest community and documentation of any option — every Pi
  quirk has a forum thread.
- Emulator variety: RetroArch cores *and* standalone emulators,
  so you can swap cores that underperform.
- Keeps a normal Raspberry Pi OS underneath — SSH, package manager,
  custom software all work.

## Weaknesses

- Development has slowed; newest ready image is from 2022.
- More assembly than turnkey distros (package installs, config).
- 8/16-bit flawless on Pi 3; PS1 good; N64/DS spotty — same ceiling
  as every option on this hardware.

## Fit for this project

If the Pi's job is `godot/board_games_godot3`, install RetroPie on top of
Lite 64-bit via the setup script rather than flashing the 32-bit
image — you keep the `arm64` export path and get emulation as a
bonus. For a dedicated retro-only card, Lakka or Batocera are
less work.
