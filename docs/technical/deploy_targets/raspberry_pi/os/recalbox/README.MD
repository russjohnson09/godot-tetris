# Recalbox

Beginner-oriented retro distro — EmulationStation frontend,
curated emulator selection, simpler config than RetroPie.
Current stable: **10.1.2**.

## Pi 3 specifics

- Image: **`recalbox-rpi3.img.xz`** — the Pi 3 build (covers
  3B/3B+/3A+). Note it's the 32-bit image; Recalbox's 64-bit
  builds are for Pi 4/5.
- Easiest flash path: **Raspberry Pi Imager → Emulation and game
  OS → Recalbox → Raspberry Pi 3** — no manual download needed.
- Direct download: <https://www.recalbox.com/download/rpi/rpi3> ·
  wiki: <https://wiki.recalbox.com>
- ≥16 GB card recommended.

## Strengths

- Simplest setup of the dedicated distros — Imager picks the
  right image, first boot is nearly zero-config.
- Curated, stable emulator set: flawless 8/16-bit, PS1, partial
  N64 — same practical ceiling as the others on Pi 3.
- Still maintained (10.1.2 current) — unlike RetroPie's frozen
  images.

## Weaknesses

- 32-bit only on Pi 3.
- Smaller plugin/theme community than RetroPie or Batocera.
- Sealed image — no SSH/Linux workflow for development.

## Fit for this project

Same category as Batocera/Lakka: a dedicated retro card, not a
Godot host. If the goal is "handheld that plays classics," it's
the lowest-friction option — and worth testing *with* the Game
HAT before committing, since its GPIO controller support varies
by image version (check the wiki's compatibility page).
