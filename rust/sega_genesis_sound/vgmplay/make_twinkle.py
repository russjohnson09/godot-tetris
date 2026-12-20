import math
import struct

PSG_CLOCK = 3_579_545
SAMPLE_RATE = 44_100

# Twinkle Twinkle in C major: each note lasts half a second.
notes = [
    ("C4", 261.63), ("C4", 261.63), ("G4", 392.00), ("G4", 392.00),
    ("A4", 440.00), ("A4", 440.00), ("G4", 392.00),
    ("F4", 349.23), ("F4", 349.23), ("E4", 329.63), ("E4", 329.63),
    ("D4", 293.66), ("D4", 293.66), ("C4", 261.63),
]

samples_per_note = SAMPLE_RATE // 2
data = bytearray()

for _name, frequency in notes:
    period = round(PSG_CLOCK / (32 * frequency))
    period = max(1, min(period, 1023))

    # Set PSG channel 0 tone period and volume.
    data.extend((0x50, 0x80 | (period & 0x0F)))
    data.extend((0x50, (period >> 4) & 0x3F))
    data.extend((0x50, 0x90))  # Volume: 0 is loudest.

    # Wait half a second, then silence the channel.
    data.extend((0x61, samples_per_note & 0xFF, samples_per_note >> 8))
    data.extend((0x50, 0x9F))

data.append(0x66)  # End of VGM data.

header = bytearray(0x40)
header[0:4] = b"Vgm "
struct.pack_into("<I", header, 0x08, 0x00000150)  # VGM version 1.50
struct.pack_into("<I", header, 0x0C, PSG_CLOCK)   # SN76489 clock
struct.pack_into("<I", header, 0x18, len(notes) * samples_per_note)
struct.pack_into("<I", header, 0x34, 0)           # Data begins at 0x40
struct.pack_into("<I", header, 0x04, len(header) + len(data) - 4)

with open("twinkle.vgm", "wb") as f:
    f.write(header)
    f.write(data)

print("Created twinkle.vgm")