# Emulation on the Raspberry Pi 3B — technical notes

Complete notes on the emulation setup on this machine: what is installed,
how the pieces relate, why the graphics and audio stacks are configured
the way they are, and what other systems this hardware can and cannot
emulate.

For the BizHawk `.bk2` recording setup specifically, see
`docs/pi/emulation_setup/README.MD`. For the user-facing launcher, see
`scripts/pi-play-snes-retroarch` in this repository.

## Hardware in use

```text
Raspberry Pi 3 Model B Rev 1.2
  SoC:     Broadcom BCM2837, 4x Cortex-A53 @ 1.2 GHz (single-thread perf is weak by modern standards)
  RAM:     1 GiB LPDDR2 total; firmware split assigns 948 MiB to ARM (~904 MiB visible to Linux), rest to GPU
  GPU:     VideoCore IV, OpenGL ES 2.0, accessed through Mesa's vc4 driver
  Storage: 29 GB SD card, ~21 GB free at time of setup
  OS:      Debian 13-based Raspberry Pi OS, aarch64 (64-bit), kernel 6.x
  Swap:    904 MB zram (compressed RAM, costs CPU)
  Audio:   bcm2835 Headphones (3.5 mm jack) + vc4-hdmi, plain kernel ALSA, no sound server
```

Two hardware facts dominate every decision below:

1. **Single-core CPU throughput is the binding constraint.** Emulation is
   mostly single-threaded. Anything that adds host-side overhead (Mono
   runtime, compositors, software rendering, zram compression) directly
   subtracts from emulation speed.
2. **RAM is tight.** Linux sees only ~904 MiB after the firmware split and
   kernel reservations, and zram swap costs CPU when it activates,
   compounding problem 1.

## How RetroArch relates to libretro cores

RetroArch is only a **frontend** — it contains no emulation logic itself.
The actual emulators are **libretro cores**: shared libraries
(`*_libretro.so`) implementing the small libretro API
(`retro_init`, `retro_run`, `retro_load_game`, …, API version 1).

The division of labor:

- **Core** (e.g. snes9x): emulates the console — CPU, PPU/GPU, audio
  processors. Produces raw video frames and audio samples per emulated
  frame. It does not directly drive host display, audio, or input devices,
  though it can query frontend-mediated environment settings.
- **RetroArch frontend**: loads the core `.so` at runtime, feeds it input,
  and presents its output — video through a display driver (KMS/GL here),
  audio through an audio driver (ALSA here), input through an input driver
  (udev/evdev here). Also provides the menu (XMB), savestates, shaders,
  playlists, and core-specific options.

Practical consequences on this machine:

- A core conforming to libretro API v1 can usually drop into the same
  frontend setup, but firmware, supported content formats, core options, and
  hardware requirements remain core-specific. The SNES and PSX setups share
  the frontend configuration, while PSX additionally requires BIOS images.
- Core files live in the directory named by `libretro_directory` in
  `~/.config/retroarch/retroarch.cfg`. This machine uses
  `~/.config/retroarch/cores/` (user-writable, no root needed), with the
  Debian-packaged snes9x core symlinked in so both origins appear in one
  menu.
- BIOS/firmware files, when a core needs them, go in
  `~/.config/retroarch/system/`. Memory card / save RAM goes to
  `~/.config/retroarch/saves/<CoreName>/` automatically.
- The same core `.so` can also be hosted by *other* libretro frontends —
  which is exactly how the BizHawk path works (BizHawk's experimental
  Libretro bridge hosts `snes9x_libretro.so` inside a .NET application).

## What was set up, in order

1. **BizHawk recording path** (pre-existing, documented in
   `docs/pi/emulation_setup/`): BizHawk 2.11.1 under Mono,
   `libLibretroBridge.so` rebuilt for aarch64, hosting Debian's
   `snes9x_libretro.so`. Purpose: frame-accurate `.bk2` input movie
   recording. Works, but BizHawk/Mono measures ~330 MB RSS and maxes CPU
   at ~30-45 fps — half speed. Acceptable for recording (input is recorded
   per emulated frame regardless of wall-clock speed), unacceptable for
   playing.
2. **X11 experiment**: `xserver-xorg-core xserver-xorg-input-libinput
   xinit` installed, Xorg + openbox started manually. Proved BizHawk could
   display. The X server itself initialized VC4 acceleration (glamor, DRI3,
   and AIGLX in `Xorg.0.log`), but RetroArch's EGL client path reported
   `DRI3 error: Could not get DRI3 device`, apparently fell back to software
   rendering, and burned 250%+ CPU. That was a client/EGL-path failure rather
   than proof that X11 cannot use the GPU. X11 is now understood as a
   BizHawk-only requirement, not the preferred general solution.
3. **RetroArch interactive path** (the keeper): RetroArch was already on
   the system — never installed explicitly, it arrived 2026-12-25 21:05 as
   an automatic dependency of `libretro-snes9x` (visible in
   `/var/log/apt/history.log`). Configuration fixes in
   `~/.config/retroarch/retroarch.cfg`:

   ```text
   audio_driver = "alsathread"   # was "pulse" — no PulseAudio/PipeWire server runs on this machine
   input_driver = "udev"         # was "x"    — X input only works inside an X session
   video_driver = "gl"           # unchanged  — auto-selects the kms GL context outside X/Wayland
   libretro_directory = "~/.config/retroarch/cores/"
   ```

   Result: full-speed SNES at ~55% CPU / 150 MB RSS, rendering directly
   through KMS/DRM with no X server at all.
4. **PSX added**: `pcsx_rearmed_libretro.so` (aarch64) downloaded from the
   official libretro buildbot into `~/.config/retroarch/cores/`. BIOS
   images `scph5500/5501/5502.bin` (JP/US/EU, CRC32-verified genuine)
   placed in `~/.config/retroarch/system/`. Verified booting Crash
   Bandicoot at 34% CPU / 163 MB RSS.
5. **Launcher**: `scripts/pi-play-snes-retroarch` — bare invocation
   opens the full RetroArch XMB menu (Load Content browses the
   filesystem and handles zip decompression in the frontend); with a ROM
   argument it loads directly. The launcher extracts zips to
   `/tmp/pi-play-snes-retroarch-rom/` first so it can select the first
   SNES ROM deterministically and avoid multi-file archive ambiguity.
   RetroArch 1.20 can itself load a zip member in direct core-loading
   mode.

## Cores in use, and whether they required building

Per-core details — SNES, PSX, NES, Nintendo DS, Game Boy Advance, and
Mega Drive — are documented under [cores/](cores/README.MD), including
the research on cores that were rejected for this hardware.

| Core | Console | Origin | Built locally? |
| --- | --- | --- | --- |
| `snes9x_libretro.so` (1.63+dfsg-1) | SNES | Debian package `libretro-snes9x` | No — apt binary |
| `pcsx_rearmed_libretro.so` (r26) | PSX | libretro buildbot nightly, linux/aarch64 | No — prebuilt download |
| `nestopia_libretro.so` | NES | libretro buildbot nightly, linux/aarch64 | No — prebuilt download |
| `desmume_libretro.so` | Nintendo DS | libretro buildbot nightly, linux/aarch64 | No — prebuilt download |
| `mgba_libretro.so` | GBA / GB / GBC | libretro buildbot nightly, linux/aarch64 | No — prebuilt download |
| `genesis_plus_gx_libretro.so` | Mega Drive/Genesis, Master System, Game Gear, Sega CD | libretro buildbot nightly, linux/aarch64 | No — prebuilt download |
| (BizHawk host libs, not a core) | — | x86-64 release cannot run on arm64 | Yes — `libLibretroBridge.so` rebuilt from BizHawk source for aarch64; the only local build in the whole setup |

Note the pattern: **no emulator core had to be compiled on the Pi.**
Debian also packages several usable cores (`libretro-nestopia`,
`libretro-gambatte`, `libretro-genesisplusgx`, `libretro-mgba`, and
`libretro-desmume`), but the additional cores installed here came from the
libretro buildbot. Debian's `libretro-bsnes-mercury-*` packages are a
heavier SNES alternative — pointless on this hardware.

Buildbot cores are nightlies; if a buildbot core ever misbehaves, pin the
working `.so` by copying it aside — the cores directory is user-owned, so
nothing will overwrite it.

## X server vs KMS/DRM direct rendering

### X11 path (BizHawk only)

An X server was installed experimentally and started with
`Xorg :0 vt7 -noreset` plus openbox. Two problems for emulation:

1. **RetroArch's EGL path failed inside X** — although Xorg initialized
   VC4 acceleration (glamor, DRI3, and AIGLX), RetroArch reported
   `DRI3 error: Could not get DRI3 device` and apparently fell back to
   software rendering.
2. **Memory pressure** — Xorg + openbox + Mono pushed the ~904 MiB of
   Linux-visible RAM into active zram swapping, and zram compression steals
   CPU.

BizHawk is a WinForms application and cannot run without X11 (or Xvfb),
so this path remains necessary for recording only.

### DRM, KMS, and direct rendering (the RetroArch path)

- **DRM (Direct Rendering Manager)** is the kernel subsystem arbitrating
  GPU/display access. Devices: `/dev/dri/card0` (display controller, group
  `video`) and `/dev/dri/renderD128` (render node, group `render`). The
  `pi` user is in `video`, `render`, and `input` groups — no root needed.
- **KMS (Kernel Mode Setting)** is the DRM facility that owns display
  modes and scanout framebuffers. A program can open the device, become
  DRM master, and scan out frames directly — no X server, compositor, or
  intermediate compositor copies.
- **EGL + GBM** sit on top: RetroArch creates an OpenGL ES context
  (VideoCore IV via Mesa vc4) and GBM allocates scanout-capable buffers.
  Core-produced frames are uploaded to those buffers and scanned out without
  an X/compositor stage.

Debian's RetroArch build has KMS/EGL/OpenGLES compiled in
(`retroarch --features`). Outside any X/Wayland session it logs
`[GL]: Found GL context: "kms"` and takes over the display. Measured:
~55-65% of one core / 150 MB for SNES, 34% / 163 MB for PSX — versus
120%+ / 330 MB for BizHawk through X11. That gap is exactly the difference
between full speed and half speed on a Pi 3B.

Only one process can be DRM master at a time, and mastership follows the
active virtual terminal. RetroArch must run with its console active
(e.g. started on tty2 while tty2 is displayed). An X server on vt7 does
not block it — X drops DRM master while its VT is inactive — but the
cleanest setup is no X at all.

### Input at the same low level

With no X server there is nothing to deliver keyboard events either, so
RetroArch's `udev` input driver reads evdev (`/dev/input/event*`) directly
(group `input` required — already present). Side effect: the kernel
console *also* receives the keystrokes, so keys pressed during play are
buffered into the foreground tty and "replay" when RetroArch exits.
Press Ctrl+C once after quitting before typing real commands.

## PulseAudio (not) in the picture

RetroArch's default configuration shipped `audio_driver = "pulse"`, wrong
for this machine: no PulseAudio or PipeWire server process runs here — the
PipeWire libraries are installed only as package dependencies, and the
`[ALSOFT]/[PulseAudio]: Connection failed` errors in early logs were
exactly that. Running a sound server for a single application would waste
RAM and CPU this machine cannot spare.

The correct setting is `audio_driver = "alsathread"` (threaded ALSA),
talking straight to the kernel devices shown by `aplay -l`:
`card 0: Headphones [bcm2835 Headphones]` (3.5 mm jack) and vc4-hdmi
(HDMI audio).

## What else can this hardware emulate?

General rule: the Pi 3B's ceiling is roughly the 32-bit/64-bit console
generation, and only with ARM-optimized emulators. Accuracy-first
emulators are out regardless of system.

| System | Verdict | Details |
| --- | --- | --- |
| NES | **Yes, trivially** | `nestopia_libretro` is installed from the buildbot (also packaged in Debian as `libretro-nestopia`). NES emulation ran full speed even on the original Pi 1. No BIOS needed. |
| SNES | **Yes** (proven here) | snes9x at full speed. bsnes/higan-class accuracy cores would *not* be full speed. |
| Game Boy / Color | **Yes, trivially** | Covered by the installed `mgba_libretro`; Debian's `libretro-gambatte` is an even lighter GB/GBC specialist if ever needed. |
| Game Boy Advance | **Yes, expected** | `mgba_libretro` is installed from the buildbot. Not yet benchmarked here, but mGBA is fast by design and GBA is lighter than the already-working PSX core. |
| Mega Drive/Genesis | **Yes** | `genesis_plus_gx_libretro` is installed from the buildbot (also packaged in Debian as `libretro-genesisplusgx`); similar weight class to snes9x. |
| PSX | **Yes** (proven here) | pcsx_rearmed only. It has an ARM dynamic recompiler (`ari64`) and NEON GPU rasterizer — this is why it flies on ARM. Measured 34% CPU. Do *not* use BeetlePSX/Mednafen or DuckStation — accuracy-oriented, x86-optimized, far too heavy. |
| Nintendo 64 | **Marginal** | mupen64plus with ARM dynarec + rice video plugin runs some games on Pi 3 in RetroPie, but compatibility/speed is game-by-game. Not recommended as a first choice. |
| Nintendo DS | **Experimental / borderline** | `desmume_libretro` is installed and boots Rockman ZX Advent, but hands-on testing confirmed it runs very slowly even in this 2D game — not playable. The measured ~74.5% CPU / 196 MB RSS left headroom, so the bottleneck is inside the core, not raw host throughput. DraStic performs much better on Pi hardware but is proprietary, closed-source, distributed as a **32-bit armhf binary**, and needs multiarch on this 64-bit OS. melonDS has an ARM64 JIT but is too heavy for a Pi 3B. Touch-heavy games are impractical with keyboard-only input regardless of speed. |
| GameCube / Wii | **No** | Not practical. Dolphin's AArch64 JIT exists but needs roughly Pi 5-class hardware even for lightweight games at 1x internal resolution; a Pi 4 already struggles badly. The 3B's Cortex-A53 at 1.2 GHz is several times too slow for playable emulation. The same practical verdict applies to PS2 (PCSX2) and later systems of comparable or greater complexity. |
| PSP | **Mostly no** | PPSSPP has an ARM JIT and a few light 2D games can reach playable speed on Pi 3 with frameskip, but it is the exception, not the rule. Not worth the setup time here. |

Requirements for cores to run well on this hardware, distilled:

1. **An ARM dynamic recompiler** (pcsx_rearmed's ari64, DraStic's) —
   interpretive or x86-optimized dynarecs are hopeless at 1.2 GHz A53.
2. **Lightweight accuracy trade-offs** — speed-oriented emulators
   (snes9x, pcsx_rearmed) yes; accuracy-oriented (bsnes, Beetle,
   DuckStation, melonDS) no.
3. **No host-side overhead** — KMS direct rendering, udev input, ALSA
   audio, nothing else running. Every compositor, runtime (Mono), or
   sound server comes directly out of the emulation budget.
4. **Small memory footprint** — under ~200 MB RSS keeps zram quiet; once
   swapping activates, compression CPU cost compounds the slowdown.

## Practical summary

- Play: `pi-play-snes-retroarch` (menu) or
  `pi-play-snes-retroarch <rom>` from a text console — full speed, no
  X server. Quit with Esc.
- Record `.bk2` input movies: `snes-record` (BizHawk path, X11 required).
  Frame-accurate recordings despite slow wall-clock playback; movies play
  back at full speed on faster machines.
- Zipped ROMs: fine through the RetroArch menu (frontend decompresses).
  Direct `pi-play-snes-retroarch <zip>` extracts to
  `/tmp/pi-play-snes-retroarch-rom/` first so the launcher can
  deterministically choose a SNES ROM member; RetroArch 1.20 can also
  load zip members directly in simple single-ROM cases.
- Adding a new system usually means dropping one more `*_libretro.so`
  into `~/.config/retroarch/cores/` — no other integration needed.
