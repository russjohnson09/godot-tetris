# Pi Terminal Sessions

Options for running multiple terminal sessions on the Raspberry Pi (3 Model B)
without a desktop environment. Last verified: December 2026, Debian 13 (Trixie),
Linux 6.18.

## Virtual consoles (built-in)

The system runs six virtual consoles (`tty1`–`tty6`), each an independent
login session. No packages required.

| Action | Keys |
|---|---|
| Switch to console N | `Ctrl`+`Alt`+`F1` … `Ctrl`+`Alt`+`F6` |
| Switch programmatically | `sudo chvt N` |

Notes:

- `tty7` is conventionally reserved for a graphical session if one is
  installed.
- Each console is a separate login — switching blanks the others, and there is
  no shared scrollback or copy/paste between consoles.

## tmux (optional, recommended)

Terminal multiplexer: windows and split panes inside one console, scrollback,
and sessions that survive detach/reattach (including SSH disconnects). Not
installed by default but very light on a Pi 3B (~600 KB download, ~3 MB disk
with `libevent-core` and `libjemalloc` dependencies):

```bash
sudo apt-get install tmux
```

Common usage (prefix is `Ctrl`+`b`):

| Command | Effect |
|---|---|
| `tmux` / `tmux new` | Start a session |
| prefix `c` | New window |
| prefix `%` / `"` | Split pane vertically / horizontally |
| prefix `d` | Detach (session keeps running) |
| `tmux attach` | Reattach to the session |
| `tmux ls` | List sessions |

## Choosing

- Quick occasional switching, zero install: virtual consoles.
- Regular multi-session work, remote access, or keeping jobs running: tmux.

## Related docs

- `docs/pi/VIRTUAL_TERMINALS.MD` — how VTs, `/dev/tty0`, and logind sessions
  work, and why graphical apps need a console login or root.
- `docs/pi/BOOTUP_SERVICES.MD` — starting the display service at boot.
- `docs/pi/CUSTOM_SCRIPTS.MD` — Pi helper-script conventions (`pi-*` prefix).
- `docs/technical/deploy_targets/raspberry_pi/SSH.MD` — remote access to the
  Pi (tmux sessions persist across SSH disconnects).
