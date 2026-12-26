# mgba_libretro — Game Boy Advance

| | |
| --- | --- |
| System | Game Boy Advance (also Game Boy / Game Boy Color) |
| Origin | libretro buildbot nightly, linux/aarch64 |
| Location | `~/.config/retroarch/cores/mgba_libretro.so` |
| Built locally | No — prebuilt download |
| BIOS needed | Optional — mGBA has high-level BIOS emulation that covers most games. A real `gba_bios.bin` in the system dir improves edge-case compatibility. |
| ROM formats | `.gba`, `.agb`; also `.gb`/`.gbc` |
| Measured | Not yet benchmarked — expected light. mGBA is fast by design (written for efficiency, runs well even on much weaker ARM boards), and GBA is a generation below PSX in complexity. |

## Notes

- mGBA is the right default: accurate enough for essentially the whole
  library while remaining one of the fastest GBA emulators in existence.
  The alternatives (`vba-next`, `vbam`/`libretro-vbam` line) are older and
  less accurate with no meaningful speed advantage on ARM.
- One core covers three handheld generations: GB, GBC, and GBA all load
  through mgba. (For GB/GBC-only purists, Debian's `libretro-gambatte` is
  the even-lighter specialist — unnecessary but available.)
- No GBA ROMs on the machine yet — installed for testing. Load any
  `.gba` file through the RetroArch menu.
- Save types are auto-detected per game (SRAM/Flash/EEPROM); saves land in
  `~/.config/retroarch/saves/mGBA/`.
