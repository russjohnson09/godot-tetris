# Dockerfile: build and record a Godot Othello AI-vs-AI game.
#
# This Dockerfile builds the othello_godot GDExtension, imports the project
# under a virtual X display (Xvfb), and records an MP4 of the AI-vs-AI match
# using ffmpeg x11grab.  It sets OTHELLO_EXIT_ON_GAME_COMPLETION=true so Godot
# exits immediately after the game ends (configured in rust/othello/othello_godot/src/lib.rs).
#
# Build and run (from the repository root):
#  docker build -f rust/othello/Dockerfile -t othello-record:example .

#   docker build -f rust/othello/Dockerfile \
#     -t godot-tetris/othello-record :example
#   docker run --rm -v "$PWD/recordings:/out" \
#     -e RECORD_SECONDS=60 \
#     godot-tetris/othello-record:example
#   # -> ./recordings/godot_othello_gameplay.mp4
#
# The default INPUT_KEYS="1 2 Return" toggles both players to AI and starts
# the game.  Override with e.g. `-e INPUT_KEYS="Return"` if you only want to
# start from an already-configured AI state.
#

FROM ubuntu:24.04

ARG GODOT_VERSION=4.7.2
ARG RUST_TOOLCHAIN=stable


ENV DEBIAN_FRONTEND=noninteractive \
    LANG=C.UTF-8 \
    LC_ALL=C.UTF-8 \
    TZ=Etc/UTC \
    CARGO_HOME=/root/.cargo \
    RUSTUP_HOME=/root/.rustup \
    PATH=/root/.cargo/bin:/usr/local/bin:${PATH} \
    OTHELLO_EXIT_ON_GAME_COMPLETION=true \
    GODOT_PROJECT_DIR=/workspace/godot_othello \
    RECORD_OUTPUT=/out/godot_othello_gameplay.mp4 \
    RECORD_SECONDS=30 \
    INPUT_KEYS="1 2 Return" \
    WIDTH=1152 HEIGHT=648 FPS=30 \
    DISPLAY_NUM=99

SHELL ["/bin/bash", "-euo", "pipefail", "-c"]

# ----- System dependencies -----
# Base tools, Rust/C toolchain, native libs for ggez/SDL2/rodio, X11/Wayland
# + recording stack: xvfb, ffmpeg (x11grab), xdotool (keystroke injection),
#    x11-utils (display readiness), Mesa software DRI (llvmpipe rendering).
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
        ca-certificates curl wget file unzip xz-utils tar gzip \
        perl procps \
        build-essential pkg-config clang libclang-dev \
        libsdl2-dev libasound2-dev libpulse-dev libudev-dev \
        libx11-6 libxext6 libxrandr2 libxcursor1 libxfixes3 libxi6 \
        libxinerama1 libxkbcommon0 libfontconfig1 libdbus-1-3 \
        libgl1 libegl1 libgl1-mesa-dri libasound2t64 libpulse0 libudev1 \
        fonts-dejavu-core \
        xvfb x11-utils xdotool ffmpeg \
 && rm -rf /var/lib/apt/lists/*

# ----- Rust toolchain -----
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
        | sh -s -- -y --no-modify-path \
            --default-toolchain "${RUST_TOOLCHAIN}" \
            --profile minimal \
 && cargo --version && rustc --version

# ----- Godot editor -----
RUN set -eux; \
    base_url="https://github.com/godotengine/godot/releases/download/${GODOT_VERSION}-stable"; \
    tmp_dir="$(mktemp -d)"; \
    curl -fL -o "${tmp_dir}/godot.zip" \
        "${base_url}/Godot_v${GODOT_VERSION}-stable_linux.x86_64.zip"; \
    unzip -q "${tmp_dir}/godot.zip" -d "${tmp_dir}/godot"; \
    install -D -m 0755 \
        "${tmp_dir}/godot/Godot_v${GODOT_VERSION}-stable_linux.x86_64" \
        /usr/local/bin/godot; \
    ln -sf godot /usr/local/bin/godot-4; \
    rm -rf "${tmp_dir}"; \
    godot --version; \
    ffmpeg -version | head -n 1

WORKDIR /workspace

# ----- ALSA null audio device -----
# Containers have no sound card; point the default ALSA sink at null so
# the soundboard's rodio/cpal opens succeed and discard samples silently.
RUN printf '%s\n' \
        'pcm.!default { type null }' \
        'ctl.!default { type null }' \
        > /etc/asound.conf

# ----- Copy project sources + Rust crates -----
# godot_othello/ + rust/othello/ (othello_game + othello_godot) +
# rust/soundboard (dependency of othello_godot).
COPY godot_othello ./godot_othello
COPY rust/othello ./rust/othello
COPY rust/soundboard ./rust/soundboard

# ----- Build the GDExtension -----
# Build othello_godot cdylib so the editor can register its classes.
RUN cargo build -p othello_godot --manifest-path rust/othello/Cargo.toml

# ----- Import the project under Xvfb -----
# The headless import (`godot --headless --import`) aborts (SIGABRT) for
# this scene/extension; Xvfb + --rendering-driver opengl3 --audio-driver Dummy works.
RUN xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
        --import --path godot_othello

# ----- Copy recording script -----
# record-game-video.sh handles Xvfb start, ffmpeg x11grab launch, Godot
# launch + keystroke injection, and finalisation.
COPY build-scripts/record-game-video.sh /usr/local/bin/record-game-video.sh
RUN chmod +x /usr/local/bin/record-game-video.sh

# ----- Volume + entrypoint -----
# Mount a host directory at /out to collect the MP4, e.g.
#   docker run --rm -v "$PWD/recordings:/out" ...
VOLUME ["/out"]
ENV RECORD_OUTPUT=/out/godot_othello_gameplay.mp4

ENTRYPOINT ["/usr/local/bin/record-game-video.sh"]
