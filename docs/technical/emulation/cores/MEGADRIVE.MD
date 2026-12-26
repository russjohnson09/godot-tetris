# genesis_plus_gx_libretro — Mega Drive / Genesis

| | |
| --- | --- |
| System | Sega Mega Drive/Genesis, plus Master System, Game Gear, and Sega CD/Mega-CD |
| Origin | libretro buildbot nightly, linux/aarch64 |
| Location | `~/.config/retroarch/cores/genesis_plus_gx_libretro.so` |
| Built locally | No — prebuilt download. (Also in Debian as `libretro-genesisplusgx`.) |
| BIOS needed | None for Mega Drive / Master System / Game Gear. **Sega CD games need BIOS**: `bios_CD_U.bin`, `bios_CD_E.bin`, `bios_CD_J.bin` in the system dir. |
| ROM formats | `.md` `.bin` `.gen` `.smd` (Mega Drive), `.sms` (Master System), `.gg` (Game Gear), `.cue`+`.bin`/`.chd` (Sega CD) |
| Measured | Not yet benchmarked — expected light, similar class to snes9x. The console is a contemporary of the SNES and Genesis Plus GX is speed-oriented. |

## Notes

- Despite the name, one core covers Sega's entire 8/16-bit line: Master
  System, Game Gear, Mega Drive/Genesis, and Sega CD. No need for
  picodrive or other Sega cores — Genesis Plus GX is both the most
  accurate practical option and fast.
- The unusually large 12 MB binary is normal — it includes emulation for
  all four systems plus Sega CD hardware.
- No ROMs on the machine yet — installed for testing.
- Saves: `~/.config/retroarch/saves/Genesis Plus GX/`. Sega CD uses
  internal backup RAM plus optional per-game BRAM carts, all handled as
  `.srm` automatically.
