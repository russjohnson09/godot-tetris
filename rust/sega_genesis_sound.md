# Sega Genesis Sound

This document describes how the Sega Genesis (Mega Drive) produces sound,
the sound chips it contains, emulators that implement it, and the VGM/VGZ
file formats used to record Genesis audio.

## How the Sega Genesis Produces Sound

The Sega Genesis produces sound through two dedicated sound chips that run
in parallel and mix their outputs together before sending the result to the
console's headphone jack / RF modulator audio line:

| Chip | Role | Notes |
|------|------|-------|
| Yamaha YM2612 | FM synthesis | Six channels of FM synthesis, each with its own 4-operator voice. Can also play PCM samples via the DAC. |
| Texas Instruments SN76489 | PSG (Programmable Sound Generator) | Four channels: three square-wave tone channels and one noise channel. |

The main 68000 CPU and the Z80 sound CPU write to the YM2612 and SN76489
registers through the I/O address space. The Z80 is typically responsible
for driving music and sound effects while the 68000 handles game logic, but
either processor can write to either chip.

The mixed analog output of both chips is sent through an internal mixer and
then to the AV connector / headphone output.

### Sound Chips in Detail

#### Yamaha YM2612 (OPN2)

- Six FM channels, each a 4-operator voice with configurable algorithms.
- Each operator has an envelope generator (ADSR-style), frequency multiplier,
  detune, and key scaling.
- A built-in DAC allows 8-bit PCM sample playback on channel 6 (or via the
  LFO DAC mode).
- Registers are accessed through an address/data port pair.
- Clocked at roughly 3.58 MHz (NTSC) / 3.55 MHz (PAL), derived from the
  master clock.
- Used for most Genesis music (bass, leads, pads, percussion via PCM).

#### Texas Instruments SN76489 (PSG)

- Three square-wave tone channels with independent frequency and volume.
- One noise channel with programmable noise mode (periodic / white) and volume.
- Simple volume attenuation (0-15 dB steps) rather than a full envelope.
- Clocked at roughly 3.58 MHz (NTSC) / 3.55 MHz (PAL).
- Used for simple sound effects, percussion, and basic melodies.

## Existing Emulators

The following emulators implement Sega Genesis sound (YM2612 + SN76489):

- **Genesis Plus GX** – High-accuracy core used in many frontends (RetroArch,
  Mini vMac, etc.). Includes cycle-accurate YM2612 and SN76489 emulation.
- **Gens / Gens GS** – Classic Windows emulator with sound chip emulation.
- **Kega Fusion** – Popular Windows emulator; includes YM2612 and SN76489.
- **BlastEm** – Accuracy-focused emulator with detailed YM2612 emulation.
- **MAME / MESS** – Includes Genesis/Mega Drive drivers with YM2612 and
  SN76489 emulation.
- **Mednafen** – Multi-system emulator with Genesis sound support.

## VGM and VGZ Formats

### VGM (Video Game Music)

VGM is a format that logs the raw register writes sent to sound chips
(including the YM2612 and SN76489) during playback. A VGM file is essentially
a timestamped stream of commands:

- Wait for a given number of samples (timing).
- Write a value to a sound chip register.
- Reset the chips, loop, or end playback.

Because VGM records register writes rather than synthesized audio, it can
reproduce music and sound effects accurately on any emulator or player that
emulates the same chips.

Typical VGM structure:

```
VGM header (identifies format, version, chip clock rates, loop points, etc.)
Data block:
  0x4F - wait N samples (SN76489)
  0x50 - write to YM2612 address port
  0x51 - write to YM2612 data port
  0x52 - write to SN76489
  0x61 - wait 735 samples (1/60th second NTSC)
  0x62 - wait 882 samples (1/50th second PAL)
  0x63 - wait 882 samples (1/50th second PAL) [alternate]
  0x66 - end of data
  ...
```

VGM files can be very large because they log every register write, but they
are the de facto standard for ripping and preserving Genesis game music.

### VGZ (Compressed VGM)

VGZ is simply a VGM file compressed with gzip. It uses the `.vgz` extension
and is decompressed on the fly by players. The compression is transparent:
the internal format is identical to VGM after decompression.

- File extension: `.vgz`
- Compression: gzip (deflate)
- Players: any VGM player (e.g., vgmplay, foobar2000 vgmstream, etc.)

## References

- Sega Genesis / Mega Drive hardware documentation (YM2612, SN76489)
- VGM format specification: https://www.vgmrips.net/wiki/VGM_format
- MAME source: YM2612 and SN76489 device implementations
- Genesis Plus GX source: sound core (ym2612.c, sn76496.c)
