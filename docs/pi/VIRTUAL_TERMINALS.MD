# Virtual Terminals (VTs)

How the Linux console multiplexes many independent sessions onto one physical
display — and why VT permissions decide whether a graphical app can start
without root. Last verified: December 2026, Debian 13 (Trixie),
Linux 6.18, Raspberry Pi 3B.

## What a VT is

A virtual terminal (`/dev/tty1` … `/dev/tty63`) is an independent text/graphical
session on the physical display. Only one VT is shown at a time; switching
replaces the whole screen while the others keep running in the background.

By convention on Raspberry Pi OS Lite:

- `tty1`–`tty6` run gettys (login prompts).
- `tty7`+ are conventionally used by graphical sessions (X, Wayland
  compositors).

## Switching

| Action | Keys / command |
|---|---|
| Switch to console N (from a text console) | `Alt`+`F1` … `Alt`+`F6` |
| Switch to console N (from inside X) | `Ctrl`+`Alt`+`F1` … `Ctrl`+`Alt`+`F6` |
| Switch programmatically | `sudo chvt N` |
| Show the active VT | `fgconsole` or `cat /sys/class/tty/tty0/active` |

## `/dev/tty0` is not a real terminal

`/dev/tty0` is an alias for whichever VT is currently displayed — there is no
"console 0" to switch to. It exists so programs can address "the screen right
now." It is owned `root:tty` mode `600`, which matters because tools like Xorg
use it to discover a free VT (`VT_OPENQRY`), and only root can open it.

## Sessions, logind, and tty ownership

Each console login creates a **logind session** bound to that VT
(`loginctl list-sessions`; a process's own session is in
`/proc/self/sessionid`). Two rules follow from this:

1. **tty device ownership.** A normal getty login chowns `/dev/ttyN` to the
   user. Sessions created another way (e.g. `login -- pi` started as root)
   leave the device `root`-owned — the user then cannot open their own VT.
2. **VT switching rights.** `VT_ACTIVATE` only works for a process whose
   logind session is bound to the target VT (or for root).

Together these explain the failure modes seen with `startx`:

- Run from SSH or a non-tty shell with no session VT → Xorg probes
  `/dev/tty0` → *"Cannot open /dev/tty0 (Permission denied)"*.
- Process bound to vt2 but trying `vt1` → *"VT_ACTIVATE failed"*.
- Session's own VT is root-owned → *"cannot open /dev/ttyN"*.

`pi-start-display` handles this by resolving the VT from the logind session
and passing `vtN -keeptty` to the X server explicitly, and by checking
`/dev/ttyN` is user-writable first. `sudo` bypasses all of it.

## Graphical apps on a VT

An X or Wayland session takes over a whole VT: it allocates a free one (or a
specific `vtN`), switches to it, and restores the previously active VT on
exit. The other consoles (tty1–tty6) remain usable the whole time — a running
graphical app never locks you out of a text login on another VT.

## Related docs

- `docs/pi/TERMINAL_SESSIONS.MD` — practical console switching and tmux.
- `docs/pi/BOOTUP_SERVICES.MD` — starting a graphical display at boot on a VT.
- `docs/pi/CUSTOM_SCRIPTS.MD` — `pi-start-display`, `pi-godot-os`,
  `pi-stop-display`.
