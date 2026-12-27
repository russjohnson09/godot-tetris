# Bootup services

Running things automatically at boot on the Pi — focused on the
`pi-board-games` display service shipped in `scripts/`. Last verified:
December 2026, Debian 13 (Trixie), Linux 6.18, Raspberry Pi 3B.

## The display service

`scripts/pi-board-games.service` is a systemd unit that starts the Godot 3
board-games collection on a free VT at boot, with no login required. It runs as root
because allocating/activating a VT and opening `/dev/tty0` are privileged
(see `docs/pi/VIRTUAL_TERMINALS.MD`).

```ini
[Service]
Type=simple
ExecStart=/home/pi/godot-tetris/scripts/pi-board-games
ExecStop=/home/pi/godot-tetris/scripts/pi-stop-display
Restart=no
```

- `Type=simple` works because `pi-board-games` blocks in the foreground
  (`PI_DISPLAY_FOREGROUND=1`) for the life of the session.
- `ExecStop` tears the display down cleanly via `pi-stop-display`'s pid
  files; systemd's default `KillMode=control-group` cleans up anything left.
- `Restart=no` means one attempt only: when the program exits — cleanly or
  by crashing — the service stays stopped and the console returns to the
  previously active VT (tty1's login prompt).

## Install / update

```bash
sudo pi-boot-update
```

Copies the unit into `/etc/systemd/system/`, runs `daemon-reload`, enables it
for `multi-user.target`, and (re)starts it. Idempotent — re-run after editing
`pi-board-games.service` or the scripts.

## Everyday commands

```bash
systemctl status pi-board-games          # is it running?
sudo systemctl stop pi-board-games       # stop now (returns to tty1 login)
sudo systemctl start pi-board-games      # start again without rebooting
sudo systemctl disable pi-board-games    # remove from boot
journalctl -u pi-board-games -b          # this boot's logs
```

## Boot-time behavior

1. Kernel messages and gettys come up on tty1 (`console=tty1` in the kernel
   command line).
2. `multi-user.target` starts the service → `pi-board-games` → `startx` → Xorg
   takes the first free VT (normally vt7, since gettys hold tty1–tty6) and
   activates it.
3. Text consoles stay reachable at `Ctrl`+`Alt`+`F1`–`F6`; the display at
   `Ctrl`+`Alt`+`F7`.
4. When the program exits, Xorg restores the VT it started from (tty1) —
   you land on its getty login prompt.

## Recovery, if something goes wrong

You cannot be locked out by the service:

- **Another VT:** `Ctrl`+`Alt`+`F2` → login → `sudo systemctl stop pi-board-games`.
  During a crash loop the screen flips back to the X VT each cycle, but the
  stop command still lands.
- **SSH:** `sudo systemctl stop pi-board-games` — unaffected by the display.
- **SD card:** on any other machine, delete
  `etc/systemd/system/multi-user.target.wants/pi-board-games.service`
  (a symlink) to un-enable it.
- **Prevent without uninstalling:** `sudo systemctl mask pi-board-games`
  (`unmask` to undo).

## Restart policy trade-offs

| Setting | Effect |
| --- | --- |
| `Restart=no` (current) | One attempt at boot; any exit → back to a login prompt. |
| `Restart=on-failure` | Crashes respawn; clean exits land on a login prompt. |
| `Restart=always` | Always respawns — kiosk mode; pair it with `StartLimitBurst=5`/`StartLimitIntervalSec=30` in `[Unit]` so a crash loop gives up instead of trapping the console. |
