# snes9x_libretro — SNES

| | |
| --- | --- |
| System | Super Nintendo / Super Famicom |
| Origin | Debian package `libretro-snes9x` 1.63+dfsg-1 |
| Location | `/usr/lib/aarch64-linux-gnu/libretro/snes9x_libretro.so`, symlinked into `~/.config/retroarch/cores/` |
| Built locally | No — apt binary |
| BIOS needed | None |
| ROM formats | `.sfc` `.smc` `.fig` `.swc` `.bs` `.st` (uncompressed; extract zips first for direct loading) |
| Measured | ~55-65% CPU / 150 MB RSS, full 60 fps (Tetris Attack) |

## Notes

- The speed-oriented SNES emulator. Trades some accuracy for performance;
  virtually all mainstream games are indistinguishable. The accuracy-first
  alternatives (bsnes, higan) need several times the CPU and are not viable
  on a Pi 3B.
- The core reads raw ROM images only — it cannot open zip archives itself.
  Through the RetroArch menu the frontend decompresses transparently;
  direct `retroarch -L core game.zip` or BizHawk bridge loading does not,
  so `pi-play-snes-retroarch` extracts zips to
  `/tmp/pi-play-snes-retroarch-rom/` first.
  Copier headers (512-byte) are tolerated by the core.
- Same core serves both emulation paths on this machine: RetroArch for
  playing and BizHawk's Libretro bridge for `.bk2` input recording. The
  input recording is frame-accurate even though BizHawk/Mono can only run
  it at half speed on this hardware.
- Save RAM: `~/.config/retroarch/saves/Snes9x/`.

## Verified games

- Tetris Attack (U) — full speed.
