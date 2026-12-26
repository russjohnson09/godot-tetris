# Libretro cores — in use and researched

Per-core details for the emulation setup on the Raspberry Pi 3B. See
`docs/technical/emulation/README.MD` for the overall architecture
(how cores relate to RetroArch, KMS rendering, audio, hardware analysis).

## Installed cores

All cores live in `~/.config/retroarch/cores/` (RetroArch's configured
`libretro_directory`). None required compiling on the Pi — every one is
either a Debian package binary or a prebuilt aarch64 download from the
official libretro buildbot
(`https://buildbot.libretro.com/nightly/linux/aarch64/latest/`).
All verified loading with libretro API v1.

| Core | System | Origin | Measured on Pi 3B | Details |
| --- | --- | --- | --- | --- |
| `snes9x_libretro.so` | SNES | Debian `libretro-snes9x` (1.63+dfsg-1), symlinked from `/usr/lib/aarch64-linux-gnu/libretro/` | ~55-65% CPU / 150 MB, full speed | [SNES9X.MD](SNES9X.MD) |
| `pcsx_rearmed_libretro.so` | PSX | buildbot aarch64 nightly (r26) | ~34% CPU / 163 MB, full speed | [PCSX_REARMED.MD](PCSX_REARMED.MD) |
| `nestopia_libretro.so` | NES | buildbot aarch64 nightly | not yet measured — expected trivial | [NES.MD](NES.MD) |
| `desmume_libretro.so` | Nintendo DS | buildbot aarch64 nightly | ~74% CPU / 196 MB, but **confirmed very slow even in 2D** — not playable | [NDS.MD](NDS.MD) |
| `mgba_libretro.so` | Game Boy Advance (+ GB/GBC) | buildbot aarch64 nightly | not yet measured — expected light | [GBA.MD](GBA.MD) |
| `genesis_plus_gx_libretro.so` | Mega Drive/Genesis (+ Master System, Game Gear, Sega CD) | buildbot aarch64 nightly | not yet measured — expected light | [MEGADRIVE.MD](MEGADRIVE.MD) |

CPU percentages are of one core (the machine has 4); anything sustained
under ~100% with vsync blocking implies full speed with headroom. RSS
matters because Linux sees only ~904 MiB of RAM — see the hardware
section of the parent document.

## Researched but rejected / not viable here

| Core / emulator | System | Why not |
| --- | --- | --- |
| bsnes / bsnes-mercury / higan | SNES | Accuracy-first design; needs several times snes9x's CPU. Pointless on a 1.2 GHz A53. (Debian even packages `libretro-bsnes-mercury-*` — installing them would be a trap.) |
| BeetlePSX (Mednafen) | PSX | Accuracy-oriented, x86-oriented, no ARM dynarec. Far too heavy; pcsx_rearmed exists precisely because of this gap. |
| DuckStation | PSX | Fast on x86 but optimized for desktop CPUs; too heavy for Pi 3B. |
| lr-melonds | Nintendo DS | Has an ARM64 JIT in recent versions but is still much heavier than DraStic; marginal-to-no on Pi 3B. |
| DraStic (standalone) | Nintendo DS | The *only* fast DS option on Pi hardware (near full speed even on 3B per RetroPie reports) — but proprietary closed-source 32-bit armhf binary. This machine is aarch64, so it needs multiarch (`dpkg --add-architecture armhf` + armhf SDL2/alsa/zlib). Fiddly, outside RetroArch. See [NDS.MD](NDS.MD). |
| Dolphin | GameCube/Wii | Not practical. AArch64 JIT exists but needs ~Pi 5-class hardware even for light games at 1x. Pi 4 already struggles; 3B is several times too slow for playable emulation. Same practical verdict for PS2 and later systems of comparable or greater complexity. |
| PPSSPP | PSP | ARM JIT exists; a few light 2D games reach playable speed with frameskip on Pi 3, but it's the exception. Not worth setup time. |
| mupen64plus | N64 | Marginal: ARM dynarec + rice video runs *some* games in RetroPie on Pi 3, but it's game-by-game. Possible future experiment, not recommended. |

## What makes a core viable on this hardware

Distilled requirements, in priority order:

1. **ARM dynamic recompiler** — pcsx_rearmed's `ari64`, DraStic's dynarec.
   Interpreted cores and x86-tuned JITs are hopeless at 1.2 GHz.
2. **Speed-over-accuracy design** — snes9x-class, not bsnes-class.
   Accuracy-first emulation costs multiples of CPU for differences that
   are invisible in most games.
3. **Small memory footprint** — under ~200 MB RSS keeps zram inactive.
4. **No host-side overhead required** — the core is the cheap part of the
   pipeline; the frontend budget matters as much. A core that is fine in
   RetroArch can still be unusable inside BizHawk/Mono.
