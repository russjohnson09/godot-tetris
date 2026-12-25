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
