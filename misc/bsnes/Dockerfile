# Dockerfile for Mega Man X TAS with bsnes (Headless)

# Use Ubuntu 22.04 as base
FROM ubuntu:22.04

# Set environment variables
ENV DEBIAN_FRONTEND=noninteractive
ENV BSNES_DIR=/opt/bsnes
ENV ROM_FILE=MMX.snes
ENV MOVIE_FILE=MMX.tmkv
ENV OUTPUT_VIDEO=out.mp4
ENV OUTPUT_AUDIO=out.wav

# Install dependencies
RUN apt-get update && \
    apt-get install -y --no-install-recommends \
        wget \
        unzip \
        xvfb \
        ffmpeg \
        ca-certificates && \
    rm -rf /var/lib/apt/lists/*

# Download and install bsnes (Linux version)
RUN wget -O /tmp/bsnes-ubuntu.zip https://github.com/bsnes-emu/bsnes/releases/download/nightly/bsnes-ubuntu.zip && \
    mkdir -p ${BSNES_DIR} && \
    unzip /tmp/bsnes-ubuntu.zip -d ${BSNES_DIR} && \
    rm /tmp/bsnes-ubuntu.zip && \
    chmod +x ${BSNES_DIR}/bsnes

# Set working directory
WORKDIR /app

# Copy files
COPY README.md .
COPY run.sh .

# Note: MMX.snes and MMX.tmkv are NOT copied here.
# They are copyrighted files you must provide yourself and mount at runtime.

# Make run script executable
RUN chmod +x run.sh

# Entry point
CMD ["/app/run.sh"]
