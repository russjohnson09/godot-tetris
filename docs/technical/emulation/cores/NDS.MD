# Nintendo DS — desmume_libretro (and the DraStic situation)

| | |
| --- | --- |
| System | Nintendo DS |
| Origin | libretro buildbot nightly, linux/aarch64 |
| Location | `~/.config/retroarch/cores/desmume_libretro.so` |
| Built locally | No — prebuilt download |
| BIOS needed | None required — DeSmuME has HLE BIOS/firmware emulation. Real `bios7.bin`/`bios9.bin`/`firmware.bin` can go in the system dir for edge cases. |
| ROM formats | `.nds` |
| Measured | ~74.5% CPU / 196 MB RSS booting Rockman ZX Advent (Japan) — boots and runs, but this is the heaviest core in the setup |

## Honest assessment

lr-desmume is installed and functional for testing — it boots real games
without BIOS files. But it is the weakest-performing core in this setup,
and the RetroPie community data point is that it "lags quite a bit even
with an overclocked Pi 4". The measured 74.5% CPU average (including
startup, on a 2D-heavy game) suggests it may sustain near-full speed in
2D games with luck, but 3D-heavy games will not. Treat it as experimental.

## Why DraStic is the real answer — and why it is awkward here

DraStic is a closed-source, proprietary-but-gratis standalone DS emulator
by Exophase with a hand-written ARM recompiler. On Pi hardware it is in a
different league — RetroPie reports near-perfect performance even on the
Pi 3B. The catch: the Raspberry Pi build is a **32-bit armhf binary** and
this machine runs a 64-bit aarch64 OS. It cannot be a libretro core;
integration would be a separate launcher outside RetroArch.

To run it here would require multiarch:

```bash
sudo dpkg --add-architecture armhf
sudo apt-get update
sudo apt-get install libc6:armhf libstdc++6:armhf libsdl2-2.0-0:armhf zlib1g:armhf
```

plus the DraStic binary itself (distributed via RetroPie/Retro-Arena
mirrors with the author's permission). This is documented as workable in
RetroPie issue trackers but has not been attempted on this machine.
melonDS (the other modern DS emulator) has an ARM64 JIT but is too heavy
for the Pi 3B regardless.

## Practical advice

- 2D or mostly-2D games: try lr-desmume first — it is already installed
  and may be adequate.
- 3D games or anything that stutters: not happening on this machine
  without DraStic multiarch work.
- Input caveat: DS games are designed around a touchscreen. Keyboard-only
  play works for games that use buttons exclusively; touch-heavy games
  are impractical regardless of speed.
- Rockman ZX Advent (Japan) is present in `~/Downloads` for testing.
