# SSH into the Raspberry Pi

Remote access to the Pi 3 once it's on the network. Works from
Windows (built-in OpenSSH client), macOS, and Linux.

## Prerequisites

- Pi booted, Wi-Fi connected (`nmcli device status` → `wlan0`
  connected) or Ethernet plugged in
- SSH enabled — on Lite images it's normally on by default, but if
  `systemctl is-enabled ssh` prints `disabled`, enable it on the
  Pi's console first:

  ```bash
  sudo systemctl enable --now ssh
  ```

  (or `sudo raspi-config` → Interface Options → SSH → Yes)
- The username and password set during Imager OS customization
  (the old `pi`/`raspberry` login doesn't exist)

## Find the Pi's address

On the Pi itself (local console):

```bash
hostname -I        # prints e.g. "192.168.1.42 ..." — first IPv4 is yours
```

Or check your router's client list for the hostname you set in
Imager (e.g. `pi3`). mDNS also works on most networks:
`ping pi3.local`.

If you **didn't set a hostname in Imager**, the default is
`raspberrypi` — so try `raspberrypi.local` or just use the IP.
Set a proper name later on the Pi console:

```bash
sudo raspi-config                    # System Options → Hostname
# or directly:
sudo hostnamectl set-hostname pi3    # takes effect after reboot
```

## Connect from Windows

PowerShell or CMD — OpenSSH is built in:

```powershell
ssh <user>@<pi-ip>
# e.g. ssh russ@192.168.1.42
```

First connection prompts:

```
Are you sure you want to continue connecting (yes/no)?
```

Type `yes`, then enter the Pi password when asked. Subsequent
connects skip both prompts if you set up keys (below).

## Connect from macOS / Linux

Same command:

```bash
ssh <user>@<pi-ip>
```

## Passwordless login (optional)

Generate a key on your dev machine if you don't have one:

```bash
ssh-keygen -t ed25519
```

Copy it to the Pi:

```bash
ssh-copy-id <user>@<pi-ip>        # macOS/Linux
# Windows (PowerShell, no ssh-copy-id):
#   type $env:USERPROFILE\.ssh\id_ed25519.pub | ssh <user>@<pi-ip> "mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys"
```

Then `ssh <user>@<pi-ip>` logs in without a password. Keep password
auth enabled as a fallback — it's already on by default.

## Useful once connected

```bash
uname -m                 # confirm aarch64 (64-bit export path)
free -h                  # memory baseline
vcgencmd measure_temp    # SoC temperature
sudo raspi-config        # audio, interfaces, etc.
```

To power the Pi off or reboot it once you're connected, see
[`SHUTDOWN.MD`](SHUTDOWN.MD).

## Troubleshooting

- **`ssh: connect to host ... port 22: timed out`** — wrong IP, or
  SSH not enabled (`systemctl is-enabled ssh` → `disabled`; fix
  with `sudo systemctl enable --now ssh` on the Pi console). Check
  `hostname -I` on the Pi and `systemctl status ssh`.
- **`Permission denied`** — wrong username/password; it's whatever
  you set in Imager, not `pi`/`raspberry`.
- **Can't find the Pi on the network** — `ping <ip>` first; if it
  fails, the Pi may have dropped off Wi-Fi — check
  `nmcli device status` on its console.
- **Works on Ethernet, not Wi-Fi** — 2.4 GHz only, country code may
  be unset: `sudo nmcli general country US`.
- **Windows can't resolve `pi3.local`** — mDNS is flaky on Windows;
  just use the IP address.
