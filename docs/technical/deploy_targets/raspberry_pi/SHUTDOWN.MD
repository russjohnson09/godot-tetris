# Shut down the Raspberry Pi safely

Always shut down the Pi with an OS-level shutdown — **do not just
pull the power**. A hard power-off can corrupt the SD card's
filesystem (journaling helps but is not a guarantee) and loses any
unpushed work.

## On the Pi itself

```bash
sudo shutdown -h now    # power off immediately (halts services first)
sudo shutdown -h +5     # power off in 5 minutes — lets an SSH session finish
sudo reboot             # reboot instead of powering off
```

`shutdown -h` (or `poweroff`) flushes writes, stops services, and
unmounts filesystems before cutting power. `sudo poweroff` is
equivalent.

## Over SSH (remote)

Same command through an SSH session:

```bash
ssh <user>@<pi-ip> "sudo shutdown -h now"
```

Notes:

- The command returns immediately; the Pi drops off the network
  within ~30 seconds. Verify with `ping <pi-ip>` — no reply means
  it's down (LEDs off / red PWR only).
- **The Pi will NOT power back on by itself** after `shutdown -h`
  unless your OS is configured for auto-boot. To power it back on,
  either press the power button / toggle power, or (if your Pi has
  one) send a Wake-on-LAN magic packet:
  `wakeonlan <pi-mac>` — only works on Ethernet on the Pi 3, and
  only after a clean shutdown or reboot (not after pulling power).
- `sudo reboot` comes back on its own after ~30–60 seconds.

## Abort a scheduled shutdown

If you used `shutdown -h +5` and changed your mind:

```bash
sudo shutdown -c
```

## If the Pi is unresponsive

For a frozen Pi where SSH won't connect, you have no choice but to
power-cycle it. On Pi 3 that means unplugging power — try a clean
`reboot` via the physical reset isn't available on Pi 3 Model B
(no reset button; only Pi 4 has one). After power-cycling, it's worth
running `sudo fsck` isn't possible on the live SD easily — instead
just check it booted cleanly (`journalctl -b -1 -e` for the previous
boot's tail) and be aware the SD may have taken the hit.

## Avoid

- `sudo halt` without `-p` — on some systemd setups `halt` doesn't
  power off the board; `shutdown -h now` / `poweroff` is explicit.
- Killing the SSH session while `apt`/`cargo`/any write-heavy job
  runs — let it finish first.
- Editing files directly on the SD card from a PC and then
  hot-unplugging the reader.
