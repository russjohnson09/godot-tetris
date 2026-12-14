# How It Works: Building a GBA ROM from Rust Source

This document provides an in-depth breakdown of the complete build pipeline that transforms `src/main.rs` (Rust source code) into a fully functional `gba_pong.gba` binary playable in the mGBA emulator.

---

## Table of Contents

1. [Overview](#overview)
2. [Source Code Structure](#source-code-structure)
3. [Toolchain Configuration](#toolchain-configuration)
4. [Cargo Configuration (`.cargo/config.toml`)](#cargo-configuration-cargoconfigtoml)
5. [Linker Script (`linker_scripts/mono_boot.ld`)](#linker-script-linker_scriptsmono_bootld)
6. [Build Process (`build-rom.sh`)](#build-process-build-romsh)
7. [ROM Boxing with `agb-gbafix`](#rom-boxing-with-agb-gbafix)
8. [Running in mGBA](#running-in-mgba)
9. [Key Concepts Explained](#key-concepts-explained)
10. [References & Documentation Links](#references--documentation-links)

---

## Overview

The pipeline consists of these stages:

```
src/main.rs (Rust, #![no_std] + #![no_main])
       │
       ▼
rust-toolchain.toml → nightly + rust-src
       │
       ▼
.cargo/config.toml → thumbv4t-none-eabi, build-std=["core"], custom linker
       │
       ▼
cargo build --release → ELF binary (target/thumbv4t-none-eabi/release/gba_pong)
       │
       ▼
agb-gbafix → gba_pong.gba (Nintendo header + logo + checksum)
       │
       ▼
mGBA emulator → playable game
```

---

## Source Code Structure

### `src/main.rs` — The Game Logic (~300 lines)

Key attributes:

```rust
#![no_std]     // No standard library — we run on bare metal
#![no_main]    // No standard `main` entry point; we define our own
```

#### Entry Point

```rust
#[no_mangle]
extern "C" fn main() -> ! { ... }
```

- **`#[no_mangle]`**: Prevents name mangling so the symbol is exactly `main`.
- **`extern "C"`**: Uses the C calling convention expected by the startup code.
- **`-> !`**: Never returns (infinite loop).

The `gba` crate provides a minimal CRT0 (C runtime startup) in its `start.s` assembly file that:
1. Sets up the stack pointer
2. Zeroes `.bss`
3. Copies `.data` from ROM to IWRAM
4. Calls `main`

**Documentation**: [rust-console/gba — start.s](https://github.com/rust-console/gba/blob/main/crt0/start.s)

#### Panic Handler

```rust
#[panic_handler]
fn panic_handler(info: &core::panic::PanicInfo) -> ! { ... }
```

Required for `no_std` binaries. In debug builds, logs to mGBA's debug console via `MgbaBufferedLogger`.

**Documentation**: [Panic handler in Rust](https://doc.rust-lang.org/nomicon/panic-handler.html)

#### VBlank Interrupt Handler

```rust
#[link_section = ".iwram.draw_sprites"]
extern "C" fn on_vblank(_bits: IrqBits) { ... }
```

- **`#[link_section = ".iwram.draw_sprites"]`**: Places this function in IWRAM (Internal Work RAM, 32 KB, fast access) for low-latency execution during VBlank.
- Registered via `RUST_IRQ_HANDLER.write(Some(on_vblank))`.

**Documentation**: [gba crate — Interrupts](https://docs.rs/gba/latest/gba/interrupt/index.html)

#### Memory Sections (GBA-Specific)

```rust
#[link_section = ".ewram"]
static P1_Y: GbaCell<i32> = ...;  // 256 KB External Work RAM (general data)

#[link_section = ".iwram"]
static ...;  // 32 KB Internal Work RAM (fast code/data)
```

**GBA Memory Map**:
| Region | Address | Size | Purpose |
|--------|---------|------|---------|
| BIOS   | 0x0000000 | 32 KB | Boot ROM (not accessible after boot) |
| EWRAM  | 0x02000000 | 256 KB | General-purpose work RAM |
| IWRAM  | 0x03000000 | 32 KB  | Fast RAM (code + critical data) |
| IO     | 0x04000000 | 1 KB   | Hardware registers |
| VRAM   | 0x06000000 | 96 KB  | Video RAM (framebuffer in Mode 3) |
| ROM    | 0x08000000 | 32 MB  | Game cartridge |

**Documentation**: [GBATEK — Memory Map](https://problemkaputt.de/gbatek.htm#gbamemorymap)

---

## Toolchain Configuration

### `rust-toolchain.toml`

```toml
[toolchain]
channel = "nightly"
components = ["rust-src"]
profile = "minimal"
```

| Setting | Purpose |
|---------|---------|
| `channel = "nightly"` | `build-std` and `thumbv4t-none-eabi` require nightly features |
| `components = ["rust-src"]` | Provides the `core` library source so `build-std` can recompile it for the target |
| `profile = "minimal"` | Installs only `rustc`, `cargo`, `rust-std`, `rust-src` (no `rustfmt`, `clippy`, etc.) |

**Why nightly?**
- `build-std` is an unstable feature (`-Z build-std`)
- The `thumbv4t-none-eabi` target is not shipped as a precompiled `rust-std` component for stable/nightly; it must be built from source

**Documentation**:
- [rust-toolchain.toml](https://rust-lang.github.io/rustup/overrides.html#toolchain-file)
- [rust-src component](https://rust-lang.github.io/rustup/components.html#rust-src)
- [build-std](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#build-std)

---

## Cargo Configuration (`.cargo/config.toml`)

```toml
[build]
target = "thumbv4t-none-eabi"

[unstable]
build-std = ["core"]

[target.thumbv4t-none-eabi]
rustflags = ["-Clink-arg=-Tlinker_scripts/mono_boot.ld"]
runner = ["mgba-qt", "-C", "logToStdout=1", "-C", "logLevel.gba.debug=127"]
```

### Section-by-Section Breakdown

#### `[build] target = "thumbv4t-none-eabi"`

- **Target triple**: `thumbv4t-none-eabi`
  - `thumb` = Thumb instruction set (16-bit opcodes, code density)
  - `v4t` = ARMv4T architecture (ARM7TDMI core used in GBA)
  - `none` = No OS / bare metal
  - `eabi` = Embedded ABI
- This is a **Tier 3** target (no prebuilt std, community maintained)

**Documentation**:
- [ARMv4T / thumbv4t](https://developer.arm.com/architectures/instruction-sets/armv4t)
- [Rust target tier policy](https://rust-lang.github.io/rustc/platform-support.html)

#### `[unstable] build-std = ["core"]`

- **`-Z build-std=core`**: Rebuilds the `core` library from source for `thumbv4t-none-eabi`
- Without this, Cargo would try to download a precompiled `core` for this target, which doesn't exist
- Only `core` is needed (not `alloc` or `std`) because the game uses `no_std`

**Documentation**: [build-std documentation](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#build-std)

#### `[target.thumbv4t-none-eabi] rustflags`

```toml
rustflags = ["-Clink-arg=-Tlinker_scripts/mono_boot.ld"]
```

- **`-Clink-arg=...`**: Passes arguments to the linker (`rust-lld`)
- **`-Tlinker_scripts/mono_boot.ld`**: Uses our custom linker script instead of the default
- This script defines the GBA memory layout (ROM, EWRAM, IWRAM) and section placement

**Documentation**: [rustc link-arg](https://doc.rust-lang.org/rustc/codegen-options/index.html#link-arg), [LLD linker script](https://lld.llvm.org/ELF/linker_script.html)

#### `[target.thumbv4t-none-eabi] runner`

```toml
runner = ["mgba-qt", "-C", "logToStdout=1", "-C", "logLevel.gba.debug=127"]
```

- **`cargo run`** will:
  1. Build the ELF binary
  2. Launch `mgba-qt` with the ELF as argument
  3. Forward mGBA's debug log to stdout (visible in terminal)
- Arguments:
  - `-C logToStdout=1` — Enable stdout logging
  - `-C logLevel.gba.debug=127` — Maximum verbosity for `gba` debug category

**Documentation**: [Cargo runner](https://doc.rust-lang.org/cargo/reference/config.html#targettriplerunner), [mGBA config](https://mgba.io/docs/config.html)

---

## Linker Script (`linker_scripts/mono_boot.ld`)

Vendored from [rust-console/gba](https://github.com/rust-console/gba/tree/main/linker_scripts) (CC0-1.0).

### Memory Layout Definition

```ld
MEMORY {
  ewram (w!x) : ORIGIN = 0x2000000, LENGTH = 256K
  iwram (w!x) : ORIGIN = 0x3000000, LENGTH = 32K
  rom (rx)    : ORIGIN = 0x8000000, LENGTH = 32M
}
```

| Region | Origin | Length | Permissions | Purpose |
|--------|--------|--------|-------------|---------|
| `ewram` | 0x02000000 | 256 KB | Read/Write | `.data`, `.ewram`, `.bss` |
| `iwram` | 0x03000000 | 32 KB  | Read/Write | `.iwram` (fast code/data), `.bss` |
| `rom`   | 0x08000000 | 32 MB  | Read/Execute | `.text`, `.rodata`, `.data` (LMA) |

### Section Placement

```ld
SECTIONS {
  .text : {
    *(.text.gba_rom_header);   /* Nintendo header at 0x08000000 */
    *(.text .text.*);
  } >rom = 0x00

  .rodata : { *(.rodata .rodata.*); } >rom

  .data : {
    __iwram_start = ABSOLUTE(.);
    *(.data .data.*);
    *(.iwram .iwram.*);
    __iwram_end = ABSOLUTE(.);
  } >iwram AT>rom   /* VMA=IWRAM, LMA=ROM (copied at startup) */

  .ewram : {
    __ewram_start = ABSOLUTE(.);
    *(.ewram .ewram.*);
    __ewram_end = ABSOLUTE(.);
  } >ewram AT>rom   /* VMA=EWRAM, LMA=ROM */

  .bss : {
    __bss_start = ABSOLUTE(.);
    *(.bss .bss.*);
    __bss_end = ABSOLUTE(.);
  } >iwram          /* Zero-initialized in IWRAM */
}
```

#### Key Concepts: VMA vs LMA

- **VMA (Virtual Memory Address)**: Where the section lives at runtime
- **LMA (Load Memory Address)**: Where the section is stored in the ROM image

| Section | VMA | LMA | Startup Action |
|---------|-----|-----|----------------|
| `.text` | ROM | ROM | Execute in place (XIP) |
| `.rodata` | ROM | ROM | Read-only, execute in place |
| `.data` | IWRAM | ROM | **Copied** from ROM → IWRAM by CRT0 |
| `.iwram` | IWRAM | ROM | **Copied** from ROM → IWRAM by CRT0 |
| `.ewram` | EWRAM | ROM | **Copied** from ROM → EWRAM by CRT0 |
| `.bss` | IWRAM | (none) | **Zeroed** by CRT0 |

**Documentation**:
- [Linker Scripts — VMA/LMA](https://sourceware.org/binutils/docs/ld/VMA-and-LMA.html)
- [GBA Memory Map](https://problemkaputt.de/gbatek.htm#gbamemorymap)
- [rust-console/gba linker scripts](https://github.com/rust-console/gba/tree/main/linker_scripts)

---

## Build Process (`build-rom.sh`)

```bash
#!/bin/sh
set -eu
cd "$(dirname "$0")"

# Ensure agb-gbafix is available
if ! command -v agb-gbafix >/dev/null 2>&1; then
    echo "error: agb-gbafix not found in PATH" >&2
    exit 1
fi

# Force nightly toolchain (rust-toolchain.toml would be shadowed by RUSTUP_TOOLCHAIN)
export RUSTUP_TOOLCHAIN=nightly

# Compile to ELF
cargo build --release

# Box ELF → GBA ROM
agb-gbafix target/thumbv4t-none-eabi/release/gba_pong \
    -o gba_pong.gba \
    -t "GBA PONG" \
    -c GPNG \
    -p
```

### Step-by-Step

#### 1. `cargo build --release`

- Reads `rust-toolchain.toml` → uses nightly + rust-src
- Reads `.cargo/config.toml` → targets `thumbv4t-none-eabi`, enables `build-std`, applies linker script
- Compiles `src/main.rs` + `gba` crate + `core` (rebuilt) → `target/thumbv4t-none-eabi/release/gba_pong` (ELF)

**Output**: An ELF binary containing:
- `.text` (code + Nintendo ROM header from `gba` crate's `start.s`)
- `.rodata` (read-only data)
- `.data` / `.iwram` / `.ewram` (initialized data, stored in ROM, copied at runtime)
- `.bss` (zero-initialized, not stored in ROM)

#### 2. `agb-gbafix` — ROM Boxing

The ELF from Cargo is **not** a valid GBA cartridge image. It lacks:
- The **Nintendo logo** (156 bytes at 0x0004–0x00A3, required by BIOS)
- Correct **header checksum** (at 0x00BD)
- **Complement check** (at 0x00BE)

`agb-gbafix` (from the `agb` project) patches the ELF:
- Injects the Nintendo logo
- Calculates and writes the header checksum
- Calculates and writes the complement check
- Sets the game title (`-t`), game code (`-c`), and pads the ROM (`-p`)

```bash
agb-gbafix target/thumbv4t-none-eabi/release/gba_pong \
    -o gba_pong.gba \
    -t "GBA PONG"    # Game title (12 chars max, at 0x00A0)
    -c GPNG          # Game code (4 chars, at 0x00AC)
    -p               # Pad ROM to power of 2 (here: 4 MB)
```

**Result**: `gba_pong.gba` — a valid GBA ROM image.

**Documentation**:
- [agb-gbafix](https://github.com/agbrs/agb/tree/main/agb-gbafix)
- [GBA ROM Header Format](https://problemkaputt.de/gbatek.htm#dsromheader)
- [Nintendo Logo Requirement](https://problemkaputt.de/gbatek.htm#gbabiosnintendologo)

---

## ROM Boxing with `agb-gbafix`

### Why Is This Necessary?

The GBA BIOS performs these checks on boot:
1. **Nintendo Logo Check**: Compares bytes 0x0004–0x00A3 against a hardcoded logo in BIOS. Mismatch → hang.
2. **Header Checksum**: Sum of bytes 0x00A0–0x00BC (mod 256) must equal 0x00BD value.
3. **Complement Check**: Sum of bytes 0x00A0–0x00BD + 0x19 must equal 0.

The `gba` crate's `start.s` includes a placeholder header, but:
- The logo is all zeros (not the real logo)
- Checksums are not computed

`agb-gbafix` fixes all of this.

### Header Fields Set

| Offset | Size | Field | Value (from build-rom.sh) |
|--------|------|-------|---------------------------|
| 0x00A0 | 12 bytes | Game Title | `"GBA PONG    "` |
| 0x00AC | 4 bytes  | Game Code | `"GPNG"` |
| 0x00B0 | 2 bytes  | Maker Code | `"00"` (default) |
| 0x00B2 | 1 byte   | Fixed Value | `0x96` |
| 0x00B3 | 1 byte   | Unit Code | `0x00` |
| 0x00B4 | 1 byte   | Device Type | `0x00` |
| 0x00B5 | 1 byte   | Reserved | `0x00` |
| 0x00B6 | 1 byte   | Version | `0x00` |
| 0x00B7 | 1 byte   | Complement | Computed |
| 0x00B8 | 4 bytes  | Reserved | `0x00` |
| 0x00BC | 1 byte   | Checksum | Computed |

**Documentation**: [GBATEK — Cartridge Header](https://problemkaputt.de/gbatek.htm#dsromheader)

---

## Running in mGBA

### Via `cargo run`

```bash
cargo run
```

Uses the `runner` from `.cargo/config.toml`:
```toml
runner = ["mgba-qt", "-C", "logToStdout=1", "-C", "logLevel.gba.debug=127"]
```

Launches the Qt GUI with debug logging to stdout.

### Directly

```bash
mgba-qt gba_pong.gba      # Qt GUI
mgba gba_pong.gba         # SDL GUI
```

### Headless (CI / Screenshots)

```bash
# Uses tools/mgba-capture.c + libmgba
./capture-screenshot.sh
```

**Documentation**: [mGBA](https://mgba.io/), [mGBA config](https://mgba.io/docs/config.html)

---

## Key Concepts Explained

### `#![no_std]`

Disables implicit linking of `std`. Only `core` is available.
- No heap allocation (unless `alloc` is added)
- No threads, files, networking, etc.
- Required for bare-metal targets

**Documentation**: [no_std](https://doc.rust-lang.org/nomicon/no-std.html)

### `#![no_main]`

Disables the normal `main` entry point generation. You must provide your own entry point (usually `#[no_mangle] extern "C" fn main() -> !`).

**Documentation**: [no_main](https://doc.rust-lang.org/unstable-book/language-features/no-main.html)

### `build-std`

Cargo feature that compiles the standard library crates (`core`, `alloc`, `std`) from source for the target.

Required because:
- `thumbv4t-none-eabi` is Tier 3 (no prebuilt std)
- Nightly `rust-std` component doesn't include it

**Documentation**: [build-std](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#build-std)

### `thumbv4t-none-eabi`

The target triple for ARM7TDMI (GBA CPU):
- `thumb`: Thumb-1 instruction set (16-bit)
- `v4t`: ARMv4T architecture
- `none`: No OS
- `eabi`: Embedded ABI

**Documentation**: [ARMv4T](https://developer.arm.com/architectures/instruction-sets/armv4t)

### Linker Script

Controls how sections are laid out in memory (VMA) and in the output file (LMA). Essential for:
- Placing the ROM header at 0x08000000
- Mapping `.data`/`.iwram`/`.ewram` to correct RAM regions
- Defining symbols (`__iwram_start`, etc.) used by CRT0

**Documentation**: [LD Linker Scripts](https://sourceware.org/binutils/docs/ld/Scripts.html)

### CRT0 (C Runtime Startup)

Minimal assembly (`start.s` from `gba` crate) that runs before `main`:
1. Sets stack pointer (end of EWRAM)
2. Copies `.data`/`.iwram`/`.ewram` from ROM (LMA) → RAM (VMA)
3. Zeroes `.bss`
4. Branches to `main`

**Documentation**: [rust-console/gba crt0](https://github.com/rust-console/gba/blob/main/crt0/start.s)

### `agb-gbafix`

Post-link tool that patches the ELF into a valid GBA ROM:
- Injects Nintendo logo
- Computes header checksum
- Computes complement check
- Sets title/game code
- Pads to power-of-2 size

**Documentation**: [agb-gbafix](https://github.com/agbrs/agb/tree/main/agb-gbafix)

---

## References & Documentation Links

### Rust & Cargo
- [rust-toolchain.toml](https://rust-lang.github.io/rustup/overrides.html#toolchain-file)
- [.cargo/config.toml](https://doc.rust-lang.org/cargo/reference/config.html)
- [build-std](https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#build-std)
- [Target specification](https://doc.rust-lang.org/nightly/rustc/targets/index.html)
- [Linker arguments](https://doc.rust-lang.org/rustc/codegen-options/index.html#link-arg)
- [no_std](https://doc.rust-lang.org/nomicon/no-std.html)
- [Panic handler](https://doc.rust-lang.org/nomicon/panic-handler.html)

### GBA Hardware
- [GBATEK — Complete GBA/DS Technical Reference](https://problemkaputt.de/gbatek.htm)
  - [Memory Map](https://problemkaputt.de/gbatek.htm#gbamemorymap)
  - [Cartridge Header](https://problemkaputt.de/gbatek.htm#dsromheader)
  - [BIOS & Nintendo Logo](https://problemkaputt.de/gbatek.htm#gbabiosnintendologo)
  - [Video Modes (Mode 3)](https://problemkaputt.de/gbatek.htm#lcdctrl)
- [ARM7TDMI Technical Reference](https://developer.arm.com/documentation/ddi0210/c)

### Tooling
- [rust-console/gba crate](https://github.com/rust-console/gba)
  - [crates.io](https://crates.io/crates/gba)
  - [docs.rs](https://docs.rs/gba)
  - [mode3_pong_example_game](https://github.com/rust-console/gba/tree/main/examples/mode3_pong_example_game)
  - [linker_scripts](https://github.com/rust-console/gba/tree/main/linker_scripts)
  - [crt0/start.s](https://github.com/rust-console/gba/blob/main/crt0/start.s)
- [agb crate](https://github.com/agbrs/agb)
  - [agb-gbafix](https://github.com/agbrs/agb/tree/main/agb-gbafix)
  - [agb template](https://github.com/agbrs/template)
- [mGBA Emulator](https://mgba.io/)
  - [Config/CLI](https://mgba.io/docs/config.html)
  - [libmgba](https://mgba.io/docs/libmgba.html)

### Linker & Binary Formats
- [LD Linker Scripts](https://sourceware.org/binutils/docs/ld/Scripts.html)
- [VMA vs LMA](https://sourceware.org/binutils/docs/ld/VMA-and-LMA.html)
- [ELF Format](https://refspecs.linuxfoundation.org/elf/)
- [LLD (LLVM Linker)](https://lld.llvm.org/ELF/linker_script.html)

---

## Summary: The Complete Flow

```
┌─────────────────────────────────────────────────────────────────┐
│ src/main.rs (Rust, #![no_std] + #![no_main])                   │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│ rust-toolchain.toml → nightly + rust-src                        │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│ .cargo/config.toml                                               │
│   target = thumbv4t-none-eabi                                    │
│   build-std = ["core"]                                           │
│   rustflags = [-Clink-arg=-Tlinker_scripts/mono_boot.ld]        │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│ cargo build --release                                            │
│   • Compiles gba crate + core (from source) + main.rs           │
│   • Links with mono_boot.ld (memory map, sections)              │
│   • CRT0 (start.s) provides startup code                        │
│   • Output: target/thumbv4t-none-eabi/release/gba_pong (ELF)    │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│ agb-gbafix                                                       │
│   • Injects Nintendo logo (required by BIOS)                    │
│   • Computes header checksum                                     │
│   • Computes complement check                                    │
│   • Sets game title "GBA PONG", code "GPNG"                     │
│   • Pads ROM to 4 MB                                             │
│   • Output: gba_pong.gba (valid GBA ROM)                        │
└─────────────────────────┬───────────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────────┐
│ mGBA Emulator                                                    │
│   • Loads gba_pong.gba                                           │
│   • BIOS validates header → passes                               │
│   • Executes CRT0 → main() → game loop                          │
│   • Renders Mode 3 bitmap at 60 FPS                              │
└─────────────────────────────────────────────────────────────────┘
```

---

*This document was created to satisfy BOT_TASKS.MD item 33: "rust\gba_rust\.cargo\config.toml I don't really understand all the steps being taken here. Give a more in depth breakdown of what is being done to get from the rust code to a fully functional gba_pong.gba binary. Include links to documentation and put findings under HOW_IT_WORKS.MD"*