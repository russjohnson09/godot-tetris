# Raspberry Pi custom scripts

Raspberry Pi convenience commands live in the repository-level `scripts/`
directory and use a `pi-` filename prefix. The prefix is part of both the
script filename and the shell command, which keeps these machine-local helpers
distinct from system commands and the repository's general automation scripts.

## Naming rule

Every custom Pi helper should be:

1. Stored in `scripts/`.
2. Marked executable.
3. Named `pi-<name>`.

For example:

```text
scripts/pi-localsend
```

is run as:

```bash
pi-localsend
```

Do not create unprefixed aliases for these helpers. If a script is specific to
the Pi rather than useful repository automation in general, its filename and
command should both keep the `pi-` prefix.

## Alias loading

`scripts/pi-aliases.sh` is sourced from `~/.bashrc` on the Pi. It scans
`scripts/` for executable files matching `pi-*` and creates one Bash alias per
script. The alias name is the same as the script filename.

The `.bashrc` hook is:

```bash
if [ -f "$HOME/godot-tetris/scripts/pi-aliases.sh" ]; then
    . "$HOME/godot-tetris/scripts/pi-aliases.sh"
fi
```

After adding a new executable `pi-*` script, either open a new shell or reload
the aliases:

```bash
source ~/.bashrc
```

These aliases are intended for interactive Bash shells. Automation should call
the script by its repository path instead of depending on an interactive
shell alias.

## Available commands

| Command | Script | Purpose |
| --- | --- | --- |
| `pi-localsend` | `scripts/pi-localsend` | Start the LocalSend receiver on demand, saving received files to `~/Downloads`. Press Ctrl+C to stop it. |
| `pi-test-sound` | `scripts/pi-test-sound` | Play a sine-wave test tone through the default, headphone, or HDMI audio output — both ears, then left, then right. |
| `pi-start-display` | `scripts/pi-start-display` | Start an X display on the local console via `startx`; optionally run a command inside the session. Reuses an existing X display if one is up. Run from a virtual console (tty1–tty6) login, or with `sudo` over SSH. |
| `pi-stop-display` | `scripts/pi-stop-display` | Stop the X display started by `pi-start-display` (use `sudo` if the display was started with `sudo`). |
| `pi-godot-os` | `scripts/pi-godot-os` | Run the Godot 3 OS info project (`godot/os_info_godot3`) fullscreen inside the display started by `pi-start-display`. Blocks until the game exits. Same console/`sudo` requirements as `pi-start-display`. |
| `pi-board-games` | `scripts/pi-board-games` | Run the Godot 3 board-games collection (`godot/board_games_godot3`) fullscreen inside the display started by `pi-start-display`. Blocks until the game exits. Requires the GDNative libs in `bin/` (run its `build.sh` first). To start it at boot with no login, run `sudo pi-boot-update`. |
| `pi-boot-update` | `scripts/pi-boot-update` | Install or update the `pi-board-games` systemd service so the display starts at boot with no login. Run with `sudo`; also (re)starts the service. When the program exits for any reason the service stops and the console returns to a login prompt (tty1). |
| `pi-display-client` | `scripts/pi-display-client` | Internal session client used by `pi-start-display`; not meant to be run directly. |

## Related docs

- `docs/pi/VIRTUAL_TERMINALS.MD` — VT basics and why `pi-start-display`
  needs a console login or `sudo`.
- `docs/pi/BOOTUP_SERVICES.MD` — the `pi-board-games` boot service installed by
  `pi-boot-update`, its lifecycle, and recovery options.
