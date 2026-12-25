# Raspberry Pi deploy targets

Documentation for running `godot/board_games` (and its Rust
GDExtensions) on Raspberry Pi hardware. Pi targets are the most
involved of the deploy targets — OS choice, cross-compilation, RAM
budget, and input peripherals all need attention — so they get their
own folder.

| Doc | Contents |
|---|---|
| [RASPBERRY_PI_3.MD](RASPBERRY_PI_3.MD) | Pi 3 Model B feasibility, export/build path, constraints, Game HAT handheld option |
| [setup/README.MD](setup/README.MD) | Flashing the SD card and first boot |
| [HEATSINKS.MD](HEATSINKS.MD) | Which chips to cool, how to attach stick-on sinks, temp/throttle checks, video links |

Planned additions as the port progresses: OS comparison notes
(Raspberry Pi OS vs DietPi vs Armbian), GDExtension cross-compile
steps for `aarch64-unknown-linux-gnu`, low-resolution/UI-scale notes
for the Game HAT's 480×320 display, and GPIO→input bridge notes.
