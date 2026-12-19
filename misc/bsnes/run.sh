#!/bin/bash
# run.sh - Headless bsnes TAS playback script
# Plays a Mega Man X TAS movie and outputs video + audio

set -e

# Configuration (environment variables override the defaults)
BSNES_DIR="${BSNES_DIR:-/opt/bsnes}"
ROM_FILE="${ROM_FILE:-MMX.snes}"
MOVIE_FILE="${MOVIE_FILE:-MMX.tmkv}"
OUTPUT_VIDEO="${OUTPUT_VIDEO:-out.mp4}"
OUTPUT_AUDIO="${OUTPUT_AUDIO:-out.wav}"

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
