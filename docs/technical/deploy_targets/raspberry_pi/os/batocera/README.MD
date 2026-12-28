# Batocera

Actively-developed retro-gaming distro (Batocera.linux) —
EmulationStation frontend, RetroArch cores, polished out-of-box
experience. Currently at version 44 stable.

## Pi 3 specifics

- **Build name: `bcm2837`** — the 64-bit image for Pi 3 (Model B,
  B+, A+ all listed).
- Download: <https://batocera.org/download> → Raspberry Pi → Pi 3
  Model B, or the
  [all-images table](https://batocera.org/download/table) ·
  flash with Raspberry Pi Imager's "Use custom" or balenaEtcher.
- ≥8 GB card recommended.

> **Known issue (Dec 2026)**: the download page was serving the
> `bcm2836` (32-bit, Pi 2-class) image for Pi 3, which fails to
> boot — see
> [batocera.linux#17620](https://github.com/batocera-linux/batocera.linux/issues/17620).
> If the default download doesn't boot, grab the `bcm2837` image
> directly from the all-images table or a mirror
> (`mirrors.o2switch.fr/batocera/bcm2837/stable/last/`).

## Strengths

- Most actively maintained of the dedicated distros.
- Best out-of-box experience: EmulationStation with game lists,
  artwork scraping, controller auto-config.
- Broad hardware support incl. GPIO controller HATs — the Waveshare
  Game HAT is on their supported-device list, which is directly
  relevant to this project's handheld plan.

## Weaknesses

- Heavier than Lakka; still fine on 1 GB for 8/16-bit.
- Same ceiling as everything on Pi 3: PS1/N64/DS are the practical
  top end, and even those are borderline.
- Sealed image — no normal Linux workflow.

## Fit for this project

Best turnkey choice *if* the card's job is pure emulation — and
the Game HAT support makes it the strongest pairing for the
handheld build. For running `godot/board_games_godot3`, use Raspberry Pi
OS; Batocera can't host the Godot export workflow.
