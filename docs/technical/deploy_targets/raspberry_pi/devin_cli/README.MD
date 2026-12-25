# Devin CLI on the Raspberry Pi 3

Running the [Devin CLI](https://devin.ai/cli) local coding agent on
the Pi 3 target. Official docs:
<https://docs.devin.ai/work-with-devin/devin-cli>

## Compatibility

The install script detects `aarch64-unknown-linux` and ships a
native ARM64 build — so this **requires the 64-bit OS**
(`uname -m` → `aarch64`). On 32-bit Raspberry Pi OS the installer
fails with "unsupported platform."

Requirements (from the Linux download page):

- glibc ≥ 2.28, glibcxx ≥ 3.4.25 — Raspberry Pi OS Bookworm has
  glibc 2.36, fine.
- Works over SSH or the local HDMI/keyboard console — Lite's
  text-only console is all it needs.

## Install

```bash
sudo apt update && sudo apt install -y git curl
curl -fsSL https://cli.devin.ai/install.sh | bash
```

If piping fails — e.g. a keyboard layout issue mangles the `|` when
typing on the local console — split it into two commands:

```bash
curl -fsSLO https://cli.devin.ai/install.sh
bash install.sh
```

Then restart the shell (or `source ~/.bashrc`) so `devin` lands on
PATH, and authenticate when prompted.

Alternative: `npm install -g devin` — not recommended on 1 GB RAM;
the curl install is lighter.

## Using it

```bash
devin                           # start a session
devin -- fix the failing test   # start with a prompt
devin --continue                # continue last session
devin --resume                  # pick a session to resume
```

`/model` switches frontier models mid-session; sessions can hand
off to Devin Cloud.

## Pi 3 caveats

- **1 GB RAM is tight.** The CLI itself is fine, but don't run it
  alongside a Godot editor session or emulator — close heavy
  processes first. `free -h` before starting if in doubt.
- **No GPU acceleration needed** — it's a terminal agent, all work
  is CPU/API-bound.
- **Cross-compiling Rust/Godot from the Pi is possible but slow** —
  realistic workflow is develop on the dev machine, use the Pi as
  the deploy/test target. If you do build on-device, expect long
  `cargo build` times on the A53 cores.
- Keep the OS Lite (no desktop) — every MB of RAM counts.

## Uninstall

Remove the binary/symlink the installer placed (typically under
`~/.local/share/devin` or similar — check the install script output)
and delete `~/.config/devin` for settings/sessions.
