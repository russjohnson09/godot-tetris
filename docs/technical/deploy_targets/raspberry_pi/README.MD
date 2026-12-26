# Raspberry Pi deploy targets

Documentation for running `godot/board_games` (and its Rust
GDExtensions) on Raspberry Pi hardware. Pi targets are the most
involved of the deploy targets — OS choice, cross-compilation, RAM
budget, and input peripherals all need attention — so they get their
own folder.

| Doc | Contents |
|---|---|
| [RASPBERRY_PI_3.MD](RASPBERRY_PI_3.MD) | Pi 3 Model B feasibility, export/build path, constraints, Game HAT handheld option |
| [gles3_vs_gles2/](gles3_vs_gles2/) | Why Godot 3's GLES2 backend can use the Pi 3 GPU but no Godot 4 renderer can |
| [GODOT4_GPU_INCOMPATIBILITY.MD](GODOT4_GPU_INCOMPATIBILITY.MD) | Measured Pi 3B GPU/API evidence and consequences for the Godot 4 port |
| [GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD](GODOT4_SOFTWARE_RENDERING_BENCHMARK.MD) | Real board-game FPS/CPU/RAM measurements under Mesa software rendering |
| [setup/README.MD](setup/README.MD) | First boot overview: hardware checklist, OS choice, verification |
| [os/](os/) | All OS options — Raspberry Pi OS, RetroPie, Lakka, Batocera, Recalbox |
| [heatsinks/](heatsinks/) | Which chips to cool, attach/remove instructions, temp/throttle checks, video links |
| [VENDORS.MD](VENDORS.MD) | Parts checklist and where to buy (DigiKey, Adafruit, eBay, PiShop) with shipping costs |
| [hats/](hats/) | What a HAT is, Pi 3B compatibility notes, candidate HATs (Game HAT, sensors, PoE) |
| [game_hat/](game_hat/) | Game HAT parts list — what's included, what to buy (18650, holder), DigiKey PNs |
| [devin_cli/](devin_cli/) | Installing/running Devin CLI on the Pi — aarch64 support, 1 GB RAM caveats |
| [retroarch/](retroarch/) | Standalone RetroArch on Pi OS Lite — install, Pi 3 config, cores, input |
| [SSH.MD](SSH.MD) | SSH access — finding the Pi's IP, Windows/macOS/Linux connect, key auth |

Planned additions as the port progresses: OS comparison notes
(Raspberry Pi OS vs DietPi vs Armbian), GDExtension cross-compile
steps for `aarch64-unknown-linux-gnu`, low-resolution/UI-scale notes
for the Game HAT's 480×320 display, and GPIO→input bridge notes.
