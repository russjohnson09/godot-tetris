# gba_pong — Rust → Game Boy Advance

A functional Pong game for the Game Boy Advance, written entirely in
Rust (`src/main.rs`, `#![no_std]` / `#![no_main]`) and compiled with a
stock nightly Rust toolchain. The resulting `gba_pong.gba` runs in the
existing open-source emulator [mGBA](https://mgba.io/) (SDL/Qt front-ends,
or headlessly via libmgba — see below).

This project is the deliverable for the BOT_TASKS.MD item *"find any
projects that can use rust as source code to compile functional game
boy, Gameboy color, game boy advance games. the compiled game should
be runnable on an existing emulator"*.

![GBA Pong running in mGBA: cyan player paddle parked at the bottom-left, orange AI paddle at the top-right, yellow ball mid-flight, one orange score pip](screenshots/gba_pong.png)

## The game

Mode 3 bitmap Pong on the 240×160 GBA screen, following the
`mode3_pong_example_game` pattern from the upstream `gba` crate: the
main loop updates the game once per VBlank (`VBlankIntrWait`), and a
VBlank interrupt handler in IWRAM redraws the whole framebuffer.

- **Player paddle** (cyan, left): D-pad **Up/Down**.
- **AI paddle** (orange, right): tracks the ball when it approaches,
  drifts back to centre otherwise.
- **Ball** (yellow): rebounds off walls and paddles; the rebound angle
  depends on where it hits the paddle, and it speeds up by 1 px/frame
  every 4 paddle hits (capped at 4 px/frame).
- **Scoring**: one pip per point, drawn either side of the dashed
  centre line. First to 5 takes the match, then both scores reset and
  play continues.
- On boot the game logs `gba_pong: boot — Rust game running on the GBA`
  through mGBA's debug logger (visible when running mGBA with
  `logToStdout` enabled, as in `cargo run`'s runner config).

## Research: Rust → GB / GBC / GBA toolchains

| Project | Target | What it is | Status / notes |
|---|---|---|---|
| [`gba`](https://crates.io/crates/gba) 0.15.0 (rust-console/gba) | **GBA** | Low-level `#![no_std]` crate: typed volatile registers, BIOS calls, DMA, interrupt handlers, Mode 0–5 video. | **Chosen.** Mature, documented, works with stock nightly + `rust-lld`; no asset pipeline needed for a Mode 3 bitmap game. |
| [`agb`](https://crates.io/crates/agb) 0.25.0 (agbrs/agb) | **GBA** | Managed framework on top of the same bare-metal approach: sprite/tile builders, asset conversion, sound mixer, `agb-gbafix` ROM boxing. Template: https://github.com/agbrs/template | Recommended starting point for larger games needing sprites/audio. Heavier than this demo needs; its `agb-gbafix` tool is used here to box the ROM. MPL-2.0. |
| [`rust-gb`](https://github.com/zlfn/rust-gb) | **GB / GBC** | Rust→SM83 (Game Boy CPU) via a custom rustc fork (rust-z80) + llvm-z80 backend. | Alpha/demo-stage: requires building a patched rustc from source. Documented only, not built here — the GBA route above satisfies the task with a maintained, stock toolchain. |
| GBDK-2020 | GB / GBC | C/ASM SDK. | Not Rust — rejected. |

**Decision:** build the proof game for the **GBA** with the `gba` crate.
It is the only route that compiles a complete, playable game from Rust
source with a stock toolchain today, and the ROM runs unchanged in
mGBA, an existing emulator.

## Build

Prerequisites:

- Nightly Rust with the `rust-src` component (`rust-toolchain.toml`
  pins `nightly` + `rust-src`; `core` is rebuilt via
  `build-std = ["core"]` because the stock `thumbv4t-none-eabi`
  component is not always published for nightly). `rustup component
  add rust-src --toolchain nightly` if it is missing.
- `agb-gbafix`: `cargo install agb-gbafix`

```bash
cd rust/gba_rust
./build-rom.sh        # cargo build --release + agb-gbafix → gba_pong.gba
```

`build-rom.sh` forces `RUSTUP_TOOLCHAIN=nightly` (an ambient pin would
otherwise shadow `rust-toolchain.toml`) and must run inside this
directory so `.cargo/config.toml` applies (target
`thumbv4t-none-eabi`, vendored `linker_scripts/mono_boot.ld`, mGBA
runner). No `arm-none-eabi-ld` is needed — Rust's default `rust-lld`
links the script fine. Debug and release builds both succeed this way.

## Run in mGBA

Any recent mGBA works:

```bash
mgba gba_pong.gba        # SDL front-end
mgba-qt gba_pong.gba     # Qt front-end
# or: cargo run          # builds the ELF and launches mgba-qt via the runner config
```

## Headless screenshot (libmgba)

`tools/mgba-capture.c` uses libmgba directly (no window/GPU needed):
it loads the ROM, runs a fixed number of frames — optionally holding
keypad bits — and writes a PNG of the last frame, forwarding the
emulator log (including this game's boot line) to stdout.

```bash
sudo apt install libmgba-dev        # Debian/Ubuntu
./capture-screenshot.sh             # rebuilds ROM+capture tool if needed
```

The committed screenshot was captured with 500 frames while holding
D-pad Down (`0x80`) for the first 400: the player paddle parks at the
bottom, the AI scores, and its pip is visible. Note the capture tool
must use a 32-bit colour buffer — it is built against the distro
libmgba, which is compiled without `COLOR_16_BIT`; a 16-bit harness
segfaults in `mCoreTakeScreenshotVF` against that build.

## Verification

Performed in the build environment (Ubuntu, mGBA 0.10.5):

- `file gba_pong.gba` → `Game Boy Advance ROM image: "GBA PONG" (GPNG, Rev.00)`; 4096 bytes, padded; Nintendo logo present.
- Headless libmgba run logs the DMA/BIOS startup and
  `GBA Debug: gba_pong: boot — Rust game running on the GBA`.
- Frame captures at 150, 500 and 900 frames show the expected scene
  with the ball/paddles in motion; the 500-frame capture above also
  shows the AI score pip after conceding a point.
- A minimal red-screen test ROM built the same way rendered correctly
  in mGBA, confirming the build→emulator pipeline independently of
  game logic.

Note: GUI captures under Xvfb (mgba-sdl/mgba-qt screenshots via
`scrot`) came out black/partially painted without a window manager,
which is why verification uses the deterministic libmgba harness
instead.

## Layout

| Path | What |
|---|---|
| `src/main.rs` | The game (~300 lines): state, update logic, IWRAM draw handler. |
| `Cargo.toml` | Package `gba_pong`, dep `gba = "0.15.0"`; profiles copied from the upstream crate. |
| `rust-toolchain.toml` | Nightly + `rust-src`. |
| `.cargo/config.toml` | `thumbv4t-none-eabi` target, `build-std`, linker script, `mgba-qt` runner. |
| `linker_scripts/mono_boot.ld` | Vendored from rust-console/gba (CC0) with attribution header. |
| `build-rom.sh` | Release build + `agb-gbafix` boxing (`-t "GBA PONG" -c GPNG -p`). |
| `tools/mgba-capture.c` | Headless libmgba frame-capture harness. |
| `capture-screenshot.sh` | Regenerates `screenshots/gba_pong.png`. |
| `gba_pong.gba` | Generated ROM (git-ignored; run `./build-rom.sh`). |

## Credits

- Game code adapted from the upstream `gba` crate's
  `mode3_pong_example_game` pattern (rust-console/gba). The
  `mono_boot.ld` linker script is theirs, released CC0.
- ROM boxing by the `agb` project's `agb-gbafix` (agbrs/agb).
- Emulation/screenshots by [mGBA](https://mgba.io/).
