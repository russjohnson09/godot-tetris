# Mega Man X TAS with bsnes (Headless)

## Where to find the TAS

The official Mega Man X (SNES) Tool-Assisted Speedrun (TAS) is available on [TASVideos](https://tasvideos.org/games/megaman-x/).

- **TAS Movie Page**: https://tasvideos.org/games/megaman-x/
- **Available Movies**: On the TASVideos page, you'll find published TAS movies for Mega Man X. Look for the most recent or published movie.
- **Download**: Click on the movie publication to access the download links. Movie files are typically in `.tmk` or `.mov` format (text format for input sequences, movie format for actual playback).
- **ROM**: You need the Mega Man X SNES ROM (`MMX.sfc` or `MMX.snes`). These are copyrighted, so you must obtain them legally (e.g., from your own cartridge). The ROM filename should match what the movie expects, or you can patch the movie to work with your ROM.

### How to identify the correct TAS movie

On the TASVideos page for Mega Man X, look for:
- **Publisher**: The author who created the TAS
- **Publication date**: When the movie was published
- **Movie class**: Whether it's a "0.2.6" class or newer
- **Tags**: Any special conditions or categories

The default/most well-known Mega Man X TAS typically completes the game quickly with optimal routing and frame-perfect inputs.

## How to Run Headlessly with bsnes

### Prerequisites

1. **bsnes emulator** - Headless-focused SNES emulator focused on accuracy
2. **xvfb** (X Virtual Framebuffer) - to provide a virtual display without a GPU
3. **ffmpeg** - to process/convert video output if needed

### Step-by-Step Instructions

1. **Install Dependencies** (on a Linux host or inside Docker):
   ```bash
   sudo apt update
   sudo apt install -y bsnes xvfb ffmpeg
   ```

2. **Download Files**:
   - **TAS Movie**: Go to https://tasvideos.org/games/megaman-x/ and download the movie
   - **ROM**: Obtain Mega Man X SNES ROM legally (from your own cartridge)
   - Place both files in the same directory

3. **Run Headlessly**:
   ```bash
   xvfb-run -a bash -c '
   cd /path/to/your/files &&
   bsnes MMX.snes --movie MMX.tmkv --output-video out.mp4 --output-audio out.wav
   '
   ```

### Key bsnes Command-Line Flags

- `--movie <file>`: Specifies the TAS movie file to play back
- `--output-video <file>`: Saves the video output to the specified file
- `--output-audio <file>`: Saves the audio output to the specified file
- `xvfb-run -a`: Runs the emulator in a virtual framebuffer environment (headless)
- The emulator will read the movie inputs and generate video/audio output

## Docker Setup

This directory contains a complete Dockerfile that builds an image with:
- bsnes emulator installed from official nightly releases
- xvfb for headless display
- ffmpeg for media processing
- A run.sh script that orchestrates the TAS playback

### Building the Docker Image

```bash
cd misc/bsnes
docker build -t megaman-x-tas .
```

### Running the Docker Container

Before running, place the two required files in your current directory:
- `MMX.snes` — the Mega Man X SNES ROM (obtain legally from your own cartridge)
- `MMX.tmkv` — the Mega Man X TAS movie file from TASVideos

Then run:

```bash
docker run --rm -v $(pwd)/:/app megaman-x-tas
```

This will:
1. Start bsnes in a virtual framebuffer (headless)
2. Play back the TAS movie (`MMX.tmkv`) against the ROM (`MMX.snes`)
3. Output `out.mp4` (video) and `out.wav` (audio) to your current directory
4. Exit when playback completes