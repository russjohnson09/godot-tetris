# Tailscale: SSH Access from Outside the LAN

> **Note — autostarts on boot**: Tailscale is currently the **first and only
> service installed on this Pi's Lite OS that automatically starts on boot**
> (via systemd, `tailscaled.service` is `enabled`). It needs no user session
> or manual intervention — the tailnet connection comes up by itself after
> every reboot/power-cycle. Resource cost is minimal (~27 MB RAM, ~0% CPU idle).
> Keep this in mind when auditing what runs on the device:
> `systemctl list-unit-files --state=enabled`.

## What is Tailscale?

Tailscale is a mesh VPN built on the WireGuard protocol. Every device
you install it on gets a stable private IP address in the `100.x.x.x`
range (a "tailnet"), and devices connect to each other directly —
peer-to-peer when possible, or relayed through Tailscale's DERP servers
when NAT traversal fails.

Because connections are established **outbound** from each device, it
works through NAT, carrier-grade NAT (CGNAT), and firewalls with **no
port forwarding or router configuration required**. All traffic is
end-to-end encrypted; Tailscale (the company) cannot read it.

Free tier: up to 100 devices and 3 users — plenty for personal use.

## How it helps with SSH

Normally, SSHing to a home machine (like a Raspberry Pi) from outside
your Wi-Fi network requires:

- Port forwarding on the router, which exposes SSH to the open internet
  (constant brute-force scans), or
- A manually maintained jump box / reverse tunnel, or
- Being on the same LAN.

With Tailscale installed on both the Pi and the client device
(laptop/phone), you simply:

```sh
ssh pi@100.x.x.x        # the Pi's Tailscale IP
ssh pi@pi.tailnet-name.ts.net   # or its MagicDNS name
```

Benefits:

- **Nothing exposed to the internet** — SSH is only reachable inside
  your private tailnet.
- **Works behind CGNAT** — common on mobile hotspots and some ISPs,
  where port forwarding is impossible.
- **Stable address** — the Tailscale IP doesn't change when the Pi's
  LAN IP changes.
- **Tailscale SSH** (optional) can even replace key management with
  tailnet ACL-based auth: `sudo tailscale up --ssh`.

## Setup summary (as done on this Pi)

```sh
# Install (Debian/Raspberry Pi OS)
curl -fsSL https://tailscale.com/install.sh | sudo sh

# Connect to your tailnet — prints a login URL to authenticate
sudo tailscale up

# Check status / get this device's Tailscale IP
tailscale status
tailscale ip -4
```

The login URL is per-device and must be opened once in a browser to
approve the machine. On a headless Pi you can't easily copy the URL —
this is where `qrencode` helps (see below).

Install the Tailscale app on your other devices (laptop, phone) signed
into the same account, and you can SSH to the Pi from anywhere.

## qrencode: turning a link into a scannable QR code

`qrencode` is a small CLI tool that renders QR codes — handy for moving
a URL from a headless machine to your phone.

```sh
sudo apt-get install qrencode

# Render in the terminal (UTF-8 block characters)
qrencode -t ANSIUTF8 "https://example.com/some-link"

# Save as a PNG image instead
qrencode -o link.png "https://example.com/some-link"
```

Useful options:

| Option | Effect |
|---|---|
| `-t ANSIUTF8` | Render in terminal using Unicode blocks (default type is PNG) |
| `-t UTF8` | Render in terminal without ANSI color escape codes |
| `-o FILE` | Write output to a file (PNG by default) |
| `-s N` | Scale — pixel size of each QR module for images |
| `-l L/M/Q/H` | Error correction level (default `L`) |

See `scripts/qrencode-example.sh` for a ready-to-use example that QR-codes
this machine's Tailscale status/login link.
