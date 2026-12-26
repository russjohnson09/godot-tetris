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

## Honest assessment — confirmed too slow

lr-desmume is installed and boots real games without BIOS files, but
hands-on testing on this machine settled the question: **even a 2D game
(Rockman ZX Advent) runs very, very slowly.** The measured 74.5% CPU
average was misleading — CPU headroom existed, yet frame rate did not
follow, meaning the bottleneck is inside the core's emulation pipeline
rather than raw host throughput. This matches the RetroPie community data
point that lr-desmume "lags quite a bit even with an overclocked Pi 4".
It remains installed for curiosity/testing but is not a playable option.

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

- Nothing is playable via lr-desmume — confirmed too slow even for 2D.
- Any real DS gaming on this machine requires the DraStic multiarch work
  described above, and even that is unverified on this OS.
- Input caveat: DS games are designed around a touchscreen. Keyboard-only
  play works for games that use buttons exclusively; touch-heavy games
  are impractical regardless of speed.
- Rockman ZX Advent (Japan) is present in `~/Downloads` for testing.
