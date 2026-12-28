# Lakka

A minimalist retro-gaming Linux distro built around RetroArch —
boots straight into the RetroArch menu. No EmulationStation layer,
no desktop, no package manager workflow.

## Pi 3 specifics

- **Dedicated 64-bit image exists**: `Lakka-RPi3.aarch64-6.1` —
  one of the few emulation distros with a real `aarch64` build for
  the Pi 3.
- Current version: **6.1** (Feb 2026), ~900 MB image.
- Also offers `RPi3-Composite.aarch64` for composite-video displays
  (relevant if the Game HAT's HDMI ribbon or an old TV is the
  target).
- Download: <https://lakka.tv/get/linux/rpi/> → *"Raspberry Pi 3 /
  Zero 2 (aarch64)"* · images at
  <https://le-builds.lakka.tv/RPi3.aarch64/>

## Strengths

- Smallest, leanest footprint of the dedicated images.
- Native 64-bit on Pi 3 — rare in this category.
- RetroArch-only means fewer moving parts to configure.

## Weaknesses

- Plain interface — no game-list scraping/artwork frontend like
  EmulationStation; you're navigating RetroArch menus.
- RetroArch cores only — no standalone emulators.
- Smaller community than RetroPie/Batocera.

## Fit for this project

Not for running `godot/board_games_godot3` — it's a sealed gaming image.
Interesting only if you want the absolute smallest dedicated retro
card, or as a 64-bit reference point. For emulation + Godot on one
card, use Raspberry Pi OS + RetroPie instead.
