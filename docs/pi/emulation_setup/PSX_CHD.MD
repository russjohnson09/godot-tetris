# PSX → CHD for RetroArch (Raspberry Pi)

Tools and notes for converting PlayStation 1 disc images (`.cue` + `.bin`) to
**CHD** to save space on your 32 GB SD card, including automatic handling of
multi-disc games.

## What is CHD?

CHD ("Compressed Hunks of Data") is MAME's lossless container format for disc
images. RetroArch's PlayStation cores — **PCSX-ReARMed** and **Beetle PSX** —
read `.chd` files **natively**, sector by sector, straight off the card.

That's the key difference from `.zip`/`.7z`: those are extracted to a temp
directory (or RAM) on every launch, then re-extracted next time. CHD needs no
extraction at all — you just point the core at the file and it plays. The tiny
per-sector decompression during gameplay is invisible even on a Pi's CPU.

CHD is **lossless**: a `.chd` can always be converted back to the exact
original `.bin`/`.img`. It is also **verified** (`chdman verify`) — a checksum
pass that confirms the conversion is a faithful copy.

### Expected savings

| Content                      | Typical CHD size vs original |
| ---------------------------- | ---------------------------- |
| Audio-heavy discs (CDDA)     | 40–55% smaller               |
| Typical PSX game             | 35–50% smaller               |
| Data-only discs              | 10–30% smaller               |

A 650 MB disc usually lands around 300–400 MB. The script prints the actual
savings for every game.

## Requirements

- `chdman` (converter + verifier):

  ```bash
  sudo apt install mame-tools
  ```

  (Confirmed available on this Pi: `mame-tools 0.276`.)
- A PS1 BIOS in RetroArch's system directory (`~/.config/retroarch/system/`):
  `scph5500.bin`, `scph5501.bin`, `scph5502.bin` (NTSC-J / NTSC-U / PAL).
- The core: `pcsx_rearmed_libretro.so` (already installed on this system).

## The converter script: `convert-to-chd.sh`

Batch-converts every `.cue` in a folder tree, groups multi-disc games, writes
`.m3u` playlists, verifies each result, and (only if you ask) deletes the
originals.

### Usage

```bash
# Preview what would happen (no chdman needed, converts nothing)
scripts/pi/convert-to-chd.sh --dir ~/roms/psx --dry-run

# Convert everything
scripts/pi/convert-to-chd.sh --dir ~/roms/psx

# Convert, then delete originals ONLY after each chdman verify passes
scripts/pi/convert-to-chd.sh --dir ~/roms/psx --delete

# Reconvert files that already have a .chd
scripts/pi/convert-to-chd.sh --dir ~/roms/psx --force
```

| Option          | Meaning                                                          |
| --------------- | ---------------------------------------------------------------- |
| `-d, --dir DIR` | Games directory to scan recursively (default: current directory) |
| `--delete`      | Delete original `.cue`/`.bin` after successful verify            |
| `-f, --force`   | Reconvert even if the `.chd` already exists                      |
| `-n, --dry-run` | Print the plan without converting or deleting anything           |
| `-h, --help`    | Help                                                             |

Without `--delete` nothing is ever removed — run once, check the output, then
re-run with `--delete` when you're satisfied.

### Multi-disc games

Files sharing a base name and differing only in a trailing disc marker are
treated as one game. Recognized markers (case-insensitive):

```
Final Fantasy VII (USA) (Disc 1).cue      ← (Disc N)
Resident Evil 2 - Disc 1.cue              ← - Disc N
Chrono Cross (USA) (Disc 1 of 2).cue      ← (Disc N of M)
Alundra (USA) (Disk II).cue               ← Roman numerals (I–X)
Metal Gear Solid (USA).CUE                ← uppercase extension ok
```

The marker must be at the **end** of the filename. For every multi-disc game
the script writes a `<base>.m3u` playlist listing the `.chd` files in disc
order (numeric, not alphabetical — Disc 10 sorts after Disc 2). RetroArch and
PCSX-ReARMed read the `.m3u` and use it for in-game disc swapping.

Example result for `Final Fantasy VII (USA) (Disc 1).cue` + `(Disc 2)` + `(Disc 3)`:

```
Final Fantasy VII (USA) (Disc 1).chd
Final Fantasy VII (USA) (Disc 2).chd
Final Fantasy VII (USA) (Disc 3).chd
Final Fantasy VII (USA).m3u        ← contains the three .chd filenames
```

### Safety model

1. `chdman createcd` converts the disc.
2. `chdman verify` checks the `.chd` is intact.
3. Only then, and only with `--delete`, are the `.bin`/`.cue` removed.
4. If `createcd` or `verify` fails, the originals are left untouched, the
   broken `.chd` is removed, and the failure is reported in the summary.

## Manual conversion (without the script)

```bash
chdman createcd -i "Final Fantasy VII (USA) (Disc 1).cue" -o "Final Fantasy VII (USA) (Disc 1).chd"
chdman verify -i "Final Fantasy VII (USA) (Disc 1).chd"
```

Point `-i` at the `.cue`, never the `.bin`.

## RetroArch / PCSX-ReARMed notes

- **Loading**: Load Content → browse to the `.chd` (or `.m3u` for multi-disc),
  or scan the directory. PCSX-ReARMed detects the disc automatically.
- **No temp files**: unlike zipped ROMs, `.chd`/`.m3u` files are read in place;
  nothing is extracted on launch.
- **Performance**: PCSX-ReARMed's dynarec reads CHD at full speed on a Pi —
  no measurable difference vs raw `.bin`. It's the recommended PSX core for
  Raspberry Pi hardware.
- **Multi-disc**: load the `.m3u`. During play, open the Quick Menu →
  Disc Control → Eject / insert next disc.
- **Other cores**: Beetle PSX (HW) also accepts `.chd`. PBP (`.pbp`) is the
  other direct-play format — useful as a single file per game, but generally
  larger than CHD and only worth it if you prefer one file per multi-disc game.

## Format comparison

| Format | Played directly? | Extracts every launch? | Compression | Lossless | Multi-disc |
| ------ | ---------------- | ---------------------- | ----------- | -------- | ---------- |
| `.bin`/`.cue` | yes | no | none | — | via `.m3u` |
| `.zip`/`.7z`  | no | **yes** (temp/RAM)     | good | yes | awkward |
| `.chd`        | yes | **no**                 | best        | yes      | via `.m3u` |
| `.pbp`        | yes | no                     | good        | yes      | one file per game |

## Other systems that accept CHD

Same trick applies if you add more disc-based cores: Sega CD (Genesis Plus GX,
PicoDrive), Saturn (Beetle Saturn, Kronos), Dreamcast (Flycast), TurboGrafx-CD
(Beetle PCE). The script converts any `.cue`, so it works for those too — the
disc-numbering logic is generic.

## Troubleshooting

- **`chdman: command not found`** → `sudo apt install mame-tools`.
- **`FAILED: chdman createcd`** → the `.cue` references a `.bin` that is
  missing (or was already moved). Check the tail of the error, restore the
  `.bin`, re-run.
- **A multi-disc game wasn't grouped** → the disc marker must be the last
  thing in the filename (e.g. `Game (Disc 1).cue` groups, `Game (Disc 1) (Rev 1).cue` does not).
- **RetroArch scan doesn't find the games** → the content database matches by
  hash; some titles aren't listed. Use Load Content → browse to the `.chd`
  instead, or add it to a playlist manually.
- **Want the original disc back later** → `chdman extractcd -i game.chd -o game.cue` regenerates the `.bin`/`.cue` losslessly.