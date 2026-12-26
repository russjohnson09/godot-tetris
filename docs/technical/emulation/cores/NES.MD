# nestopia_libretro — NES

| | |
| --- | --- |
| System | Nintendo Entertainment System / Famicom |
| Origin | libretro buildbot nightly, linux/aarch64 |
| Location | `~/.config/retroarch/cores/nestopia_libretro.so` |
| Built locally | No — prebuilt download. (Also available as Debian package `libretro-nestopia` — either source is fine; buildbot version is newer.) |
| BIOS needed | None (Famicom Disk System games need `disksys.rom` in the system dir — rarely used) |
| ROM formats | `.nes` (iNES), `.unf`/`.unif`, `.fds` |
| Measured | Not yet benchmarked — expected trivial. NES emulation ran at full speed even on the original single-core Pi 1; on the 3B it will idle. |

## Notes

- Nestopia is the accuracy-respecting NES emulator, yet NES is so light
  that even the accurate option costs almost nothing on this machine —
  the one system where no speed/accuracy trade-off is needed.
- Lighter alternatives if ever needed: `fceumm`, `quicknes` (both on the
  buildbot). There is no scenario on this hardware where they are needed.
- No game ROMs on the machine yet — set up for testing but unverified in
  practice. Any `.nes` file dropped into `~/Downloads` can be loaded
  through the RetroArch menu.
- Save RAM: `~/.config/retroarch/saves/Nestopia/`.
