# tmpfs and `/run` — how it works and when to use it

Notes on the memory-backed filesystems on this machine, focused on `/run`
and its role as the right place for small, volatile inter-process files —
including the file-based IPC planned in
`docs/pi/gpio_device_id/README.MD`.

## What tmpfs is

`tmpfs` is a filesystem that lives in memory instead of on disk. Key
properties:

- **RAM-backed, lazily allocated.** The "size" of a tmpfs mount is only a
  *cap*. A 181 MiB tmpfs with one small file in it uses a few kilobytes
  of RAM, not 181 MiB. Memory is consumed page by page as data is written
  and reclaimed when files are deleted.
- **Volatile.** Contents vanish completely on reboot or unmount. Nothing
  is ever written to the SD card. This is a feature: no wear, no cleanup,
  no stale state surviving a crash.
- **Fast.** Reads and writes are plain memory copies — no SD card latency,
  no filesystem journal, no flush behavior to reason about.
- **Swappable.** tmpfs pages can be pushed to swap under memory pressure
  (here: zram, which compresses them in RAM). So heavy use is not free on
  a memory-tight machine — see the caveats section.

## The tmpfs layout on this machine

Measured 2026-12-25:

```text
/run            tmpfs  181M cap   nosuid,nodev,noexec   system runtime state
/run/lock       tmpfs    5M cap   nosuid,nodev,noexec   lock files
/run/user/1000  tmpfs   91M cap   nosuid,nodev, 0700    pi user's runtime dir (XDG_RUNTIME_DIR)
/dev/shm        tmpfs  453M cap   nosuid,nodev          POSIX shared memory
/tmp            tmpfs  463M cap   nosuid,nodev          temporary files (this OS mounts /tmp as tmpfs too)
```

Important details visible in that table:

- **/run is `noexec`.** Nothing under `/run` can be executed. Scripts and
  binaries do not belong there — data files only.
- **/run/user/1000** is a per-user tmpfs created by systemd-logind when
  `pi` logs in, owned by and private to that user (mode 0700). It exists
  only while at least one session is active, and systemd is free to clean
  it up at logout. User-session services and sockets belong here.
- **/tmp is also tmpfs** on this OS — so even "disk temp files" never
  touch the SD card. Anything in `/tmp` is just as volatile as `/run`.
- Size caps follow RAM proportions: `/run` ~20%, `/run/user` ~10%,
  `/dev/shm` and `/tmp` ~50% of the 904 MiB total. They are independent
  caps competing for the same physical RAM.

## What lives in /run normally

Runtime state that is meaningless after a reboot: PID files
(`crond.pid`), sockets (`/run/dbus`), lock files, per-boot configuration
generated at startup, systemd credentials. If a file's correct fate is
"gone at reboot," it is a `/run` candidate. If losing it would lose
anything — configuration, saves, logs you care about — it does not
belong there.

## When to use it — and when not to

Good uses:

- **Small IPC files and sockets between local processes** — exactly the
  Godot ↔ hardware-daemon text-display channel. A few lines of text
  rewritten many times per second costs nothing, never touches the SD
  card, and needs no cleanup.
- **Frequently rewritten state** — status files, sensor snapshots,
  anything updated more often than a few times per minute. This is the
  SD-card-wear argument: flash memory has finite write cycles, and small
  constant writes are the worst pattern for it.
- **PID/lock files and one-boot state.**
- **Secrets-in-memory** — credentials that should never persist on disk.

Bad uses:

- **Anything large.** Every megabyte in tmpfs is a megabyte subtracted
  from the same 904 MiB RAM budget the emulators and the OS need.
  Ballpark ceiling on this machine: keep total tmpfs usage in the tens of
  megabytes, not hundreds.
- **Anything that must survive reboot** — obvious, but worth stating:
  there is no "flush to disk" fallback, the data is simply gone.
- **Logs you care about.** If the daemon's logs matter, journald or a
  real log file — not a tmpfs file.
- **Executables on /run** — impossible anyway due to `noexec`.

## Which tmpfs for which job

| Need | Right place | Why |
| --- | --- | --- |
| System service (daemon) IPC files | `/run/<name>/` | system-level, created at boot, before user login |
| User-session sockets/state | `/run/user/1000/` (i.e. `$XDG_RUNTIME_DIR`) | auto-managed per-user, correct permissions for free |
| Throwaway scratch bigger than trivial | `/tmp` | larger cap, world-visible, volatile here anyway |
| POSIX shared memory segments | `/dev/shm` | only for actual `shm_open`-style IPC |

## Creating a persistent-per-boot directory under /run

`/run` is root-owned mode 755, so a plain user process cannot just mkdir
there. The systemd-native way for the planned daemon:

```ini
# in the daemon's .service unit
[Service]
RuntimeDirectory=gpio-hardware
# creates /run/gpio-hardware at service start, owned by the service user,
# removed automatically when the service stops
```

`RuntimeDirectory=` is exactly designed for this: no root setup scripts,
correct ownership, automatic cleanup — matching the daemon lifecycle the
GPIO design already specifies. For anything not run under systemd,
`systemd-tmpfiles` (`/etc/tmpfiles.d/`) is the declarative alternative;
manual mkdir in a boot script is the fallback.

## IPC pattern notes for the Godot ↔ daemon channel

- Use `RuntimeDirectory=gpio-hardware` and a path like
  `/run/gpio-hardware/display-text` for the Godot-to-screen channel.
- Godot writes atomically: write to a sibling temp name, then rename over
  the target. Readers never see a half-written file, and rename is atomic
  on tmpfs same as any filesystem.
- The daemon can watch with `inotifywait` (installed on this machine) or
  poll at its display refresh rate — for a text display, polling every
  100-200 ms is usually simpler and cheap enough.
- Size is a non-issue at this scale: a screen full of text is tens of
  bytes. Even rewritten 5 times per second for a year, the SD card sees
  nothing because it is all in RAM.

## Caveats specific to this Pi

- **RAM is the same budget as everything else.** 904 MiB total is shared
  between applications, zram swap, and all tmpfs mounts combined. tmpfs
  caps are not reservations, but a tmpfs filling toward its cap *is* real
  memory pressure.
- **Swapped tmpfs defeats itself slowly.** Under pressure, tmpfs pages go
  to zram — still memory, just compressed, at CPU cost. For the small
  files described here this is irrelevant; for anything big, use the SD
  card instead.
- **Do not relocate emulator or game data into tmpfs** hoping for speed —
  the data was already effectively cached in RAM by the kernel page cache
  when read from SD, without the double memory cost.

## Quick reference

```bash
df -h /run              # usage vs cap
mount | grep ' /run '   # mount flags
ls /run/user/$(id -u)   # your per-user runtime dir
echo $XDG_RUNTIME_DIR   # same, the standard way
```
