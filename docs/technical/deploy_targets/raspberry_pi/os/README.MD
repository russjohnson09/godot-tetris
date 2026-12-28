# OS options for the Raspberry Pi 3

Everything OS-related lives here — one folder per OS. For
`godot/board_games_godot3` itself the recommendation is still
[Raspberry Pi OS Lite 64-bit](raspberry_pi_os/) — the emulation
distros below are documented because they're the natural "console"
alternative if the goal is retro gaming on the same hardware.

## Comparison

| OS | Pi 3 image | Arch | Frontend | Best for |
|---|---|---|---|---|
| [Raspberry Pi OS Lite](raspberry_pi_os/) | Imager, Bookworm | **64-bit** (`aarch64`) | none (CLI/SSH) | Running `godot/board_games_godot3`; full Linux access |
| [RetroPie](retropie/) | Image or script on Pi OS | 32-bit image; 64-bit via script | EmulationStation | Retro gaming; huge community/docs |
| [Lakka](lakka/) | Dedicated image | **64-bit** (`RPi3.aarch64`) | RetroArch only | Minimalist retro image |
| [Batocera](batocera/) | Dedicated image (`bcm2837`) | **64-bit** | EmulationStation | Polished turnkey console |
| [Recalbox](recalbox/) | Dedicated image / Imager | 32-bit (`rpi3` image) | EmulationStation | Beginner-friendly console |

## Important framing

The emulation distros are **dedicated images on their own SD card**
— they are not a place to run your Godot export (no desktop, no
Rust toolchain, no GDNative build path). If the plan is "Pi 3
plays board games *and* emulated classics," the practical setup is
two SD cards you swap, or Raspberry Pi OS + RetroPie installed on
top of it (which keeps the `aarch64`/`arm64` export path intact).

## 64-bit vs 32-bit on Pi 3

For emulation this barely matters — every emulator core here is
32-bit-friendly and GPU-bound anyway. For **your Godot build it
decides everything**: `aarch64` → export `arm64`, `armv7l` →
export `arm32`. Lakka and Batocera ship real 64-bit Pi 3 images;
RetroPie's ready image and Recalbox's Pi 3 image are 32-bit. See
[../setup/README.MD](../setup/README.MD) for the arch table.
