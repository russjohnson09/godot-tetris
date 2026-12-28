# Raspberry Pi SNES emulation and `.bk2` input recording

This document describes the SNES recording setup installed on the Raspberry Pi
3B. The goal is not local video playback or AVI capture; it is recording
BizHawk-compatible `.bk2` input movies that can be transferred to another
machine for playback and longplay production.

## Result

The Pi can run BizHawk 2.11.1 under Mono using BizHawk's experimental
Libretro bridge and a native ARM64 build of the `snes9x_libretro` core.

This path was verified end-to-end:

1. A SNES ROM loaded through the ARM64 libretro core.
2. BizHawk entered `.bk2` record mode automatically.
3. RetroPad input was recorded frame by frame.
4. Autosaves wrote the movie while recording.
5. F12 saved, stopped recording, and closed BizHawk cleanly.
6. The resulting file had the normal BizHawk `.bk2` ZIP structure and started
   from power-on rather than from a mid-game savestate.

The standard BizHawk Linux release is x86-64, and its normal waterbox SNES
cores are x86-64-only. They cannot run natively on this ARM64 Pi. The working
setup therefore uses the Libretro bridge plus Debian's ARM64
`libretro-snes9x` core instead.

## Installed layout

The installation lives outside this repository at:

```text
/home/pi/snes-emulation/
├── bin/
│   └── snes-record                  # main user-facing launcher
├── bizhawk/                         # BizHawk 2.11.1 plus ARM64 library fixes
├── cores/
│   └── snes9x_libretro.so           # native ARM64 libretro core copy
├── movies/                          # default output directory for recordings
├── scripts/
│   └── bootstrap-record.lua         # autosave and F11/F12 handling
└── share/
    └── libretro-input-template.txt  # input-log template for seed movies
```

The launcher is also symlinked into the user's PATH:

```text
/home/pi/.local/bin/snes-record -> /home/pi/snes-emulation/bin/snes-record
```

Relevant system packages are:

```bash
sudo apt install mono-complete libretro-snes9x lua5.4 liblua5.4-0
```

`openbox`, `xvfb`, and `xdotool` are only needed for headless smoke tests and
automated input injection, not for normal interactive recording.

## Recording a movie

Run the launcher from a terminal in the Pi's graphical desktop session:

```bash
snes-record /path/to/game.sfc
```

To choose the output file explicitly:

```bash
AUTHOR=pi snes-record /path/to/game.sfc ~/game-longplay.bk2
```

If no output path is supplied, the launcher creates a timestamped file in:

```text
/home/pi/snes-emulation/movies/
```

The launcher refuses to overwrite an existing `.bk2` file. Choose a new output
name or move the older file first.

When running over SSH while the Pi desktop is active, the X display usually
has to be selected explicitly:

```bash
DISPLAY=:0 snes-record /path/to/game.sfc
```

For launcher help:

```bash
snes-record --help
```

## Controls

Keyboard defaults:

| SNES input | Keyboard |
| --- | --- |
| D-pad | Arrow keys |
| B | `Z` |
| A | `X` |
| Y | `A` |
| X | `S` |
| L | `W` |
| R | `E` |
| Select | `Space` |
| Start | `Enter` |

Recording controls:

| Key | Action |
| --- | --- |
| `F11` | Save the recording immediately |
| `F12` | Save, stop recording, and exit BizHawk |

Keep the **Lua Console** window open while recording. It performs autosaves
and handles F11/F12. It can be minimized or left behind the game window, but
closing it stops those safety functions.

USB/gamepad bindings for common SDL/XInput-style controllers are preseeded in
the BizHawk controller configuration, but they were not physically verified
because no controller hardware was available during setup. If a controller
does not match the defaults, rebind it in BizHawk under **Config →
Controllers**.

## Autosave behavior

The Lua script saves the movie every 1,800 emulated frames by default. At full
NTSC speed this is about 30 seconds of gameplay. If the Pi runs below full
speed, the wall-clock interval is correspondingly longer because the interval
is based on emulated frames.

To use a different interval:

```bash
BK2_AUTOSAVE_FRAMES=3600 snes-record /path/to/game.sfc
```

F11 can be used at any time for an additional manual save. F12 should be used
at the end of a recording so the final input log is flushed and BizHawk exits
cleanly.

## Transferring recordings

From another computer, copy finished movies with `scp`:

```bash
scp pi@PI_HOSTNAME:/home/pi/snes-emulation/movies/your-movie.bk2 .
```

Replace `PI_HOSTNAME` with the Pi's hostname or IP address.

Before recording a multi-hour longplay, record a short test movie and verify
that it plays correctly on the target playback machine. These movies use
BizHawk's experimental `Libretro` platform rather than one of BizHawk's normal
SNES waterbox cores. Playback requires a BizHawk setup with compatible
Libretro support and a compatible `snes9x_libretro` core. Cross-architecture
playback is expected to be possible but should be proven with the actual
target machine before relying on it for a long recording.

## Performance expectations on the Pi 3B

This setup works, but the Pi 3B is marginal for BizHawk. During tests,
Mono/BizHawk used hundreds of megabytes of RAM and heavy CPU. The Pi has only
about 904 MiB of usable RAM, so other applications should be closed before a
long recording.

If emulation runs below full speed, the `.bk2` input is still recorded by
emulated frame rather than by wall-clock time. The movie remains frame-based,
but gameplay becomes slower and quick input timing is harder for the player.

For best results:

- close browsers, editors, Godot, and other large programs first;
- keep the BizHawk window small;
- avoid running other emulator or capture software at the same time;
- use short test recordings to confirm acceptable speed before a longplay.

## Display backend fallback

If the default display backend fails or produces graphics errors, try the
GDI+ fallback:

```bash
BIZHAWK_GDI=1 snes-record /path/to/game.sfc
```

This fallback was used for the automated Xvfb verification runs. It may not be
the fastest option on the real desktop, so it is not enabled by default.

## Troubleshooting

### `Refusing to overwrite existing movie`

The output file already exists. Pick a new filename or move the old recording.
The launcher intentionally does not overwrite recordings.

### `Gtk not found ... using built-in colorscheme`

This is a cosmetic Mono theming warning. It did not prevent emulation or movie
recording in verification tests.

### PipeWire or OpenAL errors under Xvfb

These are expected in a minimal headless test environment without the normal
desktop audio session. They are not relevant to input-movie recording. On the
real desktop, audio behavior depends on the normal Pi audio configuration.

### Nothing appears when starting over SSH

The program needs an X11-compatible display. Either run it in the Pi desktop
or select the desktop display, usually with `DISPLAY=:0`.

### F11/F12 do not respond

Make sure the Lua Console is still open. It may be behind the main BizHawk
window. Do not close it during recording.

### Controller input does not match the gamepad

Open **Config → Controllers** in BizHawk and rebind the LibRetro Controls.
Keyboard input was verified; physical controller hardware was not available
for verification.

## See also

- [PSX_CHD.MD](PSX_CHD.MD) — converting PS1 disc images to CHD to save space,
  with the batch converter `scripts/pi/convert-to-chd.sh`.

## Maintenance notes

Do not overwrite these ARM64-native files in `bizhawk/dll/` with files from an
x86-64 BizHawk release:

- `libLibretroBridge.so`
- `libSDL2.so`
- `libblip_buf.so`
- `libcimgui.so`
- `libe_sqlite3.so`

`libLibretroBridge.so` was rebuilt for aarch64 from the BizHawk source tree.
The other ARM64 support libraries came from the upstream source tree's ARM64
distribution files or appropriate system library symlinks.

The launcher creates a one-frame, power-on `.bk2` seed using the Libretro
input template. BizHawk is configured with `MovieEndAction` set to `Record`,
so playback of that one empty frame immediately rolls into normal recording.
This avoids needing a savestate-anchored movie.

Additional machine-local notes are stored in:

```text
/home/pi/snes-emulation/AGENTS.md
```
