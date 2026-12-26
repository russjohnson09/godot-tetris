# SNES emulation on the Raspberry Pi 3B — technical notes

Low-level notes on how SNES emulation is wired up on this machine (Raspberry
Pi 3B, aarch64, Debian 13-based Raspberry Pi OS), why the graphics stack is
configured the way it is, and what was measured while setting it up.

For the BizHawk `.bk2` recording setup specifically, see
`docs/pi/emulation_setup/README.MD`. For the user-facing launcher, see
`scripts/pi-play-snes` in this repository.

## Component overview

There are two independent emulation paths installed:

| | BizHawk path | RetroArch path |
| --- | --- | --- |
| Frontend | BizHawk 2.11.1 under Mono | RetroArch 1.20 (native ARM64) |
| Core | `snes9x_libretro` via experimental Libretro bridge | `snes9x_libretro` directly |
| Display | X11 (needs an X server) | KMS/DRM directly, no X server |
| Input | SDL2 | udev/evdev |
| Measured speed | ~30-45 fps (half speed) | full 60 fps |
| Measured RSS | ~330 MB | ~150 MB |
| Use case | `.bk2` input movie recording | interactive play |

Both use the exact same emulator core binary, Debian's
`/usr/lib/aarch64-linux-gnu/libretro/snes9x_libretro.so` from the
`libretro-snes9x` package. The large performance difference is entirely in
the frontend: BizHawk is a .NET application running under the Mono runtime
with a C#-to-C interop layer in front of the core, while RetroArch is a
native C application.

## How RetroArch was installed on this machine

RetroArch was never installed explicitly. The apt history shows:

```text
2026-12-25 21:00  apt-get install -y -qq mono-complete libopenal1 lua5.4 lsb-release unzip tar curl ca-certificates
2026-12-25 21:05  apt-get install -y -qq libretro-snes9x libsdl2-dev zip
2026-12-25 21:11  apt-get install -y -qq xvfb x11-utils
```

These were part of the BizHawk recording setup. The `libretro-snes9x`
package pulls in `retroarch` (1.20.0+dfsg-2+b1), `retroarch-assets`, and
`libretro-core-info` automatically as dependencies. RetroArch therefore
already existed on the system when interactive play became a requirement;
only its configuration needed fixing.

## X server vs KMS/DRM direct rendering

### X11 path (not used for playing, but relevant to BizHawk)

An X server (`xserver-xorg-core`, `xserver-xorg-input-libinput`, `xinit`)
was installed experimentally and started with:

```bash
Xorg :0 vt7 -noreset
```

plus `openbox` as a minimal window manager. This works — BizHawk is a
Windows Forms application and needs a traditional X11 display — but two
problems appeared for emulation:

1. **No GPU acceleration inside X.** MESA/EGL reported
   `DRI3 error: Could not get DRI3 device` and everything fell back to
   llvmpipe software rendering. RetroArch inside X burned over 250% CPU
   just compositing frames in software.
2. **Extra memory.** Xorg + openbox + BizHawk's Mono runtime together
   pressured the Pi's 904 MB of RAM into active zram swapping, which costs
   additional CPU on compression.

BizHawk has no alternative to X11 (it is a WinForms app), so this path
remains necessary for recording, but it is part of why interactive play
under BizHawk is hopeless on this hardware.

### DRM, KMS, and direct rendering (the RetroArch path)

The kernel driver stack on the Pi:

- **DRM (Direct Rendering Manager)** is the Linux kernel subsystem that
  arbitrates access to the GPU/display hardware. Devices appear as
  `/dev/dri/card0` (the display controller, group `video`) and
  `/dev/dri/renderD128` (the render node, group `render`). The `pi` user
  is in both groups, plus `input`, so no root or extra permission setup is
  needed.
- **KMS (Kernel Mode Setting)** is the part of DRM that controls display
  modes — resolution, timings, framebuffers. A userspace program can open
  `/dev/dri/card0`, become DRM master, allocate a framebuffer-backed scanout
  buffer, and display it directly with zero intermediaries.
- **EGL + GBM** sit on top: RetroArch creates an EGL context (OpenGL ES on
  the Pi's VideoCore IV, via Mesa's vc4 driver) with GBM allocating buffers
  that KMS can scan out. Frames go GPU → scanout with no copying and no
  compositor.

RetroArch's Debian build has KMS/EGL/OpenGLES support compiled in
(verifiable with `retroarch --features`). When it starts outside an X or
Wayland session it logs:

```text
[GL]: Found GL context: "kms".
[EGL]: EGL version: 1.5
[KMS]: New FB: 2048x1152 (stride: 8192).
```

and takes over the screen directly. Measured in this mode: ~55-65% of one
CPU core and ~150 MB RSS while emulating, versus ~120% CPU and ~330 MB RSS
for BizHawk/Mono displaying through X11 — the difference between full 60 fps
and half speed on a Pi 3B. Emulation is single-threaded enough that CPU
headroom is what determines whether 60 fps is sustainable.

VT switching details: only one process can be DRM master at a time, and
master is bound to the active virtual terminal. RetroArch must run with
its own console active (e.g. started from tty2 while tty2 is displayed).
An X server squatting on vt7 does not prevent RetroArch from using KMS on
tty2, because X relinquishes DRM master while its VT is inactive — but the
cleanest setup is to not run X at all.

### Input at the same low level

KMS bypass means there is no X server to deliver keyboard events either.
RetroArch's `udev` input driver reads evdev devices (`/dev/input/event*`)
directly, which is why the `pi` user needs the `input` group (already
present). Side effect: the kernel console *also* receives the keystrokes,
so anything typed during play lands in the foreground tty session and
"replays" when RetroArch exits. Press Ctrl+C once after quitting before
typing real commands.

## PulseAudio (not) in the picture

The default `~/.config/retroarch/retroarch.cfg` shipped with
`audio_driver = "pulse"` and `input_driver = "x"`, both wrong for this
machine:

- There is no desktop session, so there is no PulseAudio or PipeWire
  daemon running. PipeWire libraries are installed (pulled in as
  dependencies), but no `pipewire`/`pulseaudio` server process exists, and
  the `[ALSOFT]/[PulseAudio]: Connection failed` errors in early logs were
  exactly that. PipeWire could in principle be run as a user service, but
  there is no reason to add a sound server for a single application.
- The correct setting is `audio_driver = "alsathread"` (threaded ALSA),
  which talks straight to the kernel ALSA devices visible in
  `aplay -l` — on this Pi `card 0: Headphones [bcm2835 Headphones]` for the
  3.5 mm jack and the vc4-hdmi device for HDMI audio.
- `input_driver = "x"` only works inside an X session; it was changed to
  `udev` for the KMS console path (see above).

Final configuration diff in `~/.config/retroarch/retroarch.cfg`:

```text
audio_driver = "alsathread"   # was "pulse"
input_driver = "udev"         # was "x"
video_driver = "gl"           # unchanged; picks the kms GL context automatically
```

## Practical summary

- Play: `pi-play-snes [rom]` from a text console — RetroArch + snes9x over
  KMS/DRM, full speed, no X server involved. Quit with Esc.
- Record `.bk2` input movies: `snes-record` (BizHawk path, X11 required).
  BizHawk records input per emulated frame, so the recording is
  frame-accurate even though the Pi cannot run it at full wall-clock
  speed. The movie files play back at full speed on faster machines.
- Zipped ROMs (`.zip` containing `.smc`/`.sfc`) must be extracted before
  loading: the snes9x libretro core reads raw ROM images only. Both
  launchers handle this by extracting to `/tmp/pi-play-snes-rom/`.
