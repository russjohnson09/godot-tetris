# Build scripts

All Godot projects in this repo are Godot 3.6 (the `godot/*_godot3`
projects; the Godot 4 projects were removed after the migration
finished). The Docker images below reflect that: the recorder ships a
Godot 3.6 editor, and the ggez image is engine-agnostic.

## `Dockerfile.record` — generic headless Godot 3 video recorder

`Dockerfile.record` is the standard way to record videos of the
Godot 3 projects in this repo: a toolchain-only image (Godot 3 editor +
Xvfb + ffmpeg + xdotool + PulseAudio + Mesa llvmpipe, no Rust, no
baked-in project sources) that records whatever repo is mounted at
`/workspace` at run time. It is what
[`.github/workflows/record-assets.yml`](../.github/workflows/record-assets.yml)
uses to produce per-project MP4 artifacts on every push to main.

```bash
docker build -f build-scripts/Dockerfile.record -t godot-tetris/record:latest .
docker run --rm \
  -v "$PWD:/workspace" -v "$PWD/recordings:/out" \
  -e GODOT_PROJECT_DIR=/workspace/godot/os_info_godot3 \
  -e WIDTH=800 -e HEIGHT=480 \
  -e RECORD_OUTPUT=/out/os_info_godot3.mp4 \
  -e RECORD_SECONDS=15 \
  godot-tetris/record:latest
# -> ./recordings/os_info_godot3.mp4  (H.264 800x480 + AAC audio track)
```

On Git Bash (Windows), prefix `docker run` arguments containing
container paths with `MSYS_NO_PATHCONV=1`, or Git Bash rewrites
`/workspace` and `/out` into Windows paths.

### How it works

- **No sources baked in** — the repo is mounted at `/workspace`, so a
  single image records any project. `record-game-video.sh` runs
  `godot --editor --quit` first (`IMPORT=1`, the default) so a fresh
  checkout is runnable; Godot 3 has no `--import` flag — the
  `--editor --quit` scan is what regenerates the `.import/` sidecars
  (gitignored for the Godot 3 projects).
- **Audio is recorded.** When `AUDIO=1` (default) and `pulseaudio` is
  installed, the script starts a PulseAudio daemon with a `null` sink
  (no sound card needed), makes it the default sink, and captures its
  monitor with ffmpeg's `pulse` input alongside the `x11grab` video.
  Godot runs with its normal PulseAudio driver, so in-engine sounds
  are audible in the MP4. `/etc/asound.conf` additionally routes ALSA
  clients through PulseAudio for extensions that use ALSA directly.
- **Window lookup by PID.** The game window is found via
  `xdotool search --pid` on the Godot process, so window titles with
  suffixes like `(DEBUG)` can't break focus; `GODOT_WINDOW_TITLE`
  remains as a fallback.
- **No input needed by default.** `INPUT_KEYS` defaults to empty —
  projects that play themselves (os_info_godot3's live info display,
  the board_games_godot3 game-select menu) need nothing; set
  `INPUT_KEYS` for interactive ones.

`godot/board_games_godot3` needs its `*_godot3` GDNative libraries
built for the Linux host and staged into `godot/board_games_godot3/bin/`
before recording — `./build.sh` in that project or the
`build-board-games-godot3-gdextensions` composite action does this.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `GODOT_VERSION` | `3.6` | Godot 3 `<major.minor>` stable release (`github.com/godotengine/godot/releases`; Linux asset uses `x11.64` naming) |

All other recorder settings (`GODOT_PROJECT_DIR`, `WIDTH`/`HEIGHT`,
`RECORD_SECONDS`, `INPUT_KEYS`, `AUDIO`, `IMPORT`, …) are run-time
environment variables — see the `record-game-video.sh` header.

### Container gotchas found while testing

- **Import under Xvfb.** Godot 3 has no `--headless` flag; run the
  `--editor --quit` import scan on the Xvfb display instead.
- **Verify keyboard focus before every key.** Keystrokes sent with a
  fixed startup sleep alone were silently lost: Godot (re)maps/grabs
  focus a few seconds after launch under llvmpipe, and Xvfb has no
  window manager to keep focus on the game. The script calls
  `xdotool windowfocus --sync` and checks `getwindowfocus` before each
  key, parking the pointer over the window as well.
- **Runs as root by default.** Files the builds create in the mounted
  repository (`target/`, `.import/`, `bin/`) are therefore owned by
  root on the host.
- **Caching between runs:** with `--rm` the container's
  `/root/.cargo` registry downloads are discarded each run; keep the
  crate cache with a named volume, e.g.
  `-v godot-tetris-cargo-cache:/root/.cargo/registry`.

## `Dockerfile.ggez-media` — ggez screenshots and videos, headlessly

`Dockerfile.ggez-media` is the Rust-side counterpart of
`Dockerfile.record`: a toolchain-only image (Rust + the
`setup-native-deps` package set + Xvfb/xdotool/ffmpeg/Mesa llvmpipe)
that runs the repo's own capture scripts against whatever checkout is
mounted at `/workspace`. It exists so local screenshot/video runs use
the same toolchain and dependencies as the `rust-assets` job in
[`.github/workflows/record-assets.yml`](../.github/workflows/record-assets.yml)
— same scripts, same packages, same Xvfb/ffmpeg stack — instead of
requiring a Linux/WSL host setup that can drift from CI.

```bash
docker build -f build-scripts/Dockerfile.ggez-media \
  -t godot-tetris/ggez-media:latest .

# Screenshots -> rust/<game>/screenshots/<game>.png
docker run --rm -v "$PWD:/workspace" godot-tetris/ggez-media:latest \
  bash build-scripts/capture-ggez-screenshots.sh

# Videos -> recordings/rust/<game>.mp4
docker run --rm -v "$PWD:/workspace" godot-tetris/ggez-media:latest \
  bash build-scripts/record-ggez-videos.sh
```

On Git Bash (Windows), prefix `docker run` arguments containing
container paths with `MSYS_NO_PATHCONV=1`, or Git Bash rewrites
`/workspace` into a Windows path.

To refresh the committed `docs/screenshots/rust_<game>.png` copies
after a capture run, use the same mapping the workflow's staging step
uses:

```bash
for png in rust/*/screenshots/*.png; do
  game="$(basename "$(dirname "$(dirname "$png")")")"
  cp "$png" "docs/screenshots/rust_${game}.png"
done
```

Caveats:

- `cargo build` writes Linux binaries into the mounted repo's
  `target/` directories; on a Windows host checkout that mixes ELF
  artifacts into the dirs native builds use (cargo rebuilds on
  platform-fingerprint change; `cargo-clean-all.sh` reclaims space).
- `rust/othello`'s sprites/sounds are Git LFS — `git lfs pull` on the
  host first, or the othello capture fails its LFS-pointer check.
- First run compiles the whole `rust/` workspace; keep the crate cache
  with `-v godot-tetris-cargo-cache:/root/.cargo/registry`.
- The image has no entrypoint — pass the script to `bash` as shown.
  `RECORD_SECONDS`, `SCREENSHOT_TIMEOUT`, etc. are the scripts' own
  environment variables.

| Build arg | Default | Meaning |
| --- | --- | --- |
| `RUST_TOOLCHAIN` | `stable` | rustup toolchain channel (matches `rust/rust-toolchain.toml`) |

## `cargo-clean-all.sh` — `cargo clean` for every project under `rust/`

The repo has dozens of independent Cargo projects under `rust/`, each
with its own `target/` directory, so building everything duplicates
dependencies many times over (see
[`../docs/REDUCE_DUPLICATE_DEPS.MD`](../docs/REDUCE_DUPLICATE_DEPS.MD)).
`cargo-clean-all.sh` is the manual escape hatch for reclaiming that
disk:

```bash
build-scripts/cargo-clean-all.sh --dry-run   # list workspaces + sizes; delete nothing
build-scripts/cargo-clean-all.sh             # actually run cargo clean
build-scripts/cargo-clean-all.sh --dry-run path/to/other/tree   # scan a different tree
```

It scans for `Cargo.toml` files, resolves each one's workspace root
and target directory with `cargo metadata --offline --no-deps`
(falling back to the nearest ancestor declaring `[workspace]`), and
runs `cargo clean` **once per distinct workspace root** — member
crates (`core/`, `app/`, `gui/`, …) share the root's `target/`, so
per-crate cleaning would be redundant. Workspaces whose `target/`
directory does not exist are skipped ("where necessary"); a failure
cleaning one project is reported, the rest are still attempted, and
the script exits non-zero at the end if anything failed. The summary
line reports how many workspaces were cleaned/skipped and the total
space reclaimed.
