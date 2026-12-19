#!/bin/bash
# run.sh - Headless bsnes TAS playback script
# Plays a Mega Man X TAS movie and outputs video + audio

set -e

# Configuration - adjust these paths as needed
ROM_FILE="MMX.snes"        # Mega Man X SNES ROM
MOVIE_FILE="MMX.tmkv"      # TAS movie file
OUTPUT_VIDEO="out.mp4"     # Output video file
OUTPUT_AUDIO="out.wav"     # Output audio file

# Verify files exist
if [ ! -f "${BSNES_DIR}/bsnes" ]; then
    echo "ERROR: bsnes executable not found at ${BSNES_DIR}/bsnes"
    exit 1
fi

if [ ! -f "${ROM_FILE}" ]; then
    echo "ERROR: ROM file not found: ${ROM_FILE}"
    exit 1
fi

if [ ! -f "${MOVIE_FILE}" ]; then
    echo "ERROR: Movie file not found: ${MOVIE_FILE}"
    exit 1
fi

echo "Starting bsnes headless playback..."
echo "ROM: ${ROM_FILE}"
echo "Movie: ${MOVIE_FILE}"
echo "Output video: ${OUTPUT_VIDEO}"
echo "Output audio: ${OUTPUT_AUDIO}"

# Run bsnes with xvfb for headless operation
# --movie: play the TAS movie
# --output-video: capture video output
# --output-audio: capture audio output
# --power: set power-up state (optional)

xvfb-run -a "${BSNES_DIR}/bsnes" \
    --movie "${MOVIE_FILE}" \
    --output-video "${OUTPUT_VIDEO}" \
    --output-audio "${OUTPUT_AUDIO}" \
    "${ROM_FILE}"

echo "Playback complete!"
echo "Video saved to: ${OUTPUT_VIDEO}"
echo "Audio saved to: ${OUTPUT_AUDIO}"

# Verify outputs
if [ -f "${OUTPUT_VIDEO}" ]; then
    echo "Video file size: $(du -h "${OUTPUT_VIDEO}" | cut -f1)"
fi

if [ -f "${OUTPUT_AUDIO}" ]; then
    echo "Audio file size: $(du -h "${OUTPUT_AUDIO}" | cut -f1)"
fi