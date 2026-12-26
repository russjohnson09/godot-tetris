# pcsx_rearmed_libretro — PlayStation

| | |
| --- | --- |
| System | Sony PlayStation (PSX/PS1) |
| Origin | libretro buildbot nightly, linux/aarch64 (r26l-178-ge18c574) |
| Location | `~/.config/retroarch/cores/pcsx_rearmed_libretro.so` |
| Built locally | No — prebuilt download |
| BIOS needed | Optional but recommended: `scph5500/5501/5502.bin` in `~/.config/retroarch/system/` (installed, CRC32-verified genuine). Has HLE BIOS fallback with reduced compatibility. |
| ROM formats | `.cue`+`.bin` (preferred), `.chd`, `.pbp`, `.iso` |
| Measured | ~34% CPU / 163 MB RSS booting Crash Bandicoot — lightest core in the setup relative to system complexity |

## Notes

- The reason PSX works on this hardware: ARM-native dynamic recompiler
  (`ari64`) plus a NEON GPU rasterizer — the log line at boot reads
  `cc 12.4.0 64bit pic arm64v8 neon ari64 gpu=neon`. This is the same core
  RetroPie uses; the Pi 3B is a known-good target and most of the PS1
  library runs full speed.
- BIOS region auto-selection works: the core picks scph5500/5501/5502
  (JP/US/EU) per game region automatically. BIOS files are copyrighted
  Sony firmware — must be dumped from your own console, not distributed.
- PS1 images are large (300-700 MB per game) — watch SD card space.
- `.cue`+`.bin` is the reliable format. The `.cue` sheet is a small text
  file that must sit next to the `.bin` and reference its exact filename.
- Memory card saves: `~/.config/retroarch/saves/PCSX-ReARMed/` (`.srm`).
- Do not substitute BeetlePSX/Mednafen or DuckStation — both are far too
  heavy for this machine; pcsx_rearmed exists precisely because accurate
  PSX emulation and ARM do not mix at this price point.

## Verified games

- Crash Bandicoot (USA) — boots, 34% CPU.
