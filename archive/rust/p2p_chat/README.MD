# p2p_chat

Peer-to-peer chat between two machines over one direct TCP
connection — **with no server dependencies at all**: no signalling
server, no STUN/TURN, no relay, no bootstrap node, no directory. Each
peer runs the same binary; there is nothing else to install, host, or
keep online (references checked December 2026; see links below).

## How peers find each other

| Situation | How it works | Server involved |
|---|---|---|
| **Shared Wi-Fi / LAN** | The listening peer announces itself with multicast DNS (mDNS, RFC 6762/6763) under the `_p2pchat._tcp.local.` service type via the [`mdns-sd`](https://crates.io/crates/mdns-sd) crate. The other peer runs `discover`, which browses the same service type, or dials the announced address directly. mDNS is link-local multicast: peers answer each other on the local network itself. | None |
| **Across the internet** | The listening peer prints the port/address to share. It sends its address to the other peer **out-of-band** (spoken, messaged, written down — how humans already exchange addresses), and the other peer dials it directly with `dial ADDRESS`. Works when the listener has a public IPv4 address with a router port-forward to the printed port, or a global IPv6 address (no port-forward needed; bind with `--bind ::`). | None |

## Honest limitations (no-server means no NAT magic)

Without any coordination server there is nobody to exchange
rendezvous hints with, and no way to learn a peer's NAT-mapped
address or poke a hole through carrier-grade NAT (CGNAT) or
symmetric NAT. So across the internet this project connects directly
only when the listening side is actually reachable at its advertised
address (public IPv4 + port-forward, global IPv6, or a VPN overlay
the users already have). Behind CGNAT on both sides, two peers
simply cannot reach each other without *some* third party — see the
alternatives below, which is exactly the trade-off they make.

Also note the transport is plaintext TCP with no authentication:
anyone who can reach the port can connect and chat. Fine for a LAN
demo between people who trust the network; not private. Encryption and
peer authentication (e.g. TLS with a shared passphrase, or Noise) are
the obvious next step and deliberately out of scope here.

## Why not iroh / libp2p / WebRTC?

These are the usual Rust P2P answers, and all of them reintroduce a
server dependency for the hard cases:

- **[iroh](https://docs.rs/iroh/latest/iroh/)** (1.x) establishes
  direct QUIC connections with hole punching *"complemented by relay
  servers under the hood"*: by default endpoints connect to the
  number-0 relay servers (`presets::N0`, `RelayMode::Default`), and
  address lookup publishes relay/direct addresses through a DNS
  service (`DnsAddressLookup`). Direct-address-only connections are
  possible, but the turnkey path depends on operated relays and DNS —
  servers.
- **[libp2p](https://libp2p.io/)** discovers peers across the internet
  via bootstrap peers and DHT crawlers — other people's running
  nodes acting as rendezvous infrastructure.
- **WebRTC** needs a signalling server to exchange SDP/ICE
  candidates and typically STUN (and TURN when symmetric NAT wins) —
  servers by design.

This project instead chooses the small, fully serverless subset:
mDNS on the LAN (where discovery genuinely needs no server) and
direct dialing by a human-shared address across the internet. The
price — no CGNAT traversal — is documented above rather than hidden.

## Usage

Execute cargo commands from the repository root. Two terminals:

```sh
# Terminal A — listen; prints the address/port to share:
cargo run --manifest-path rust/p2p_chat/Cargo.toml -- listen --name Alice --port 4700

# Terminal B — same Wi-Fi: see who is listening, then dial:
cargo run --manifest-path rust/p2p_chat/Cargo.toml -- discover
cargo run --manifest-path rust/p2p_chat/Cargo.toml -- dial 192.168.1.20:4700
# (or combine: discover --connect 0 dials the first peer found)

# Terminal B — across the internet (A shared its public address out-of-band):
cargo run --manifest-path rust/p2p_chat/Cargo.toml -- dial 203.0.113.7:4700
```

Type lines to chat. `/quit` or Ctrl-D ends the chat. Options:
`listen --bind <IP>` (default `0.0.0.0`; use `::` for IPv6),
`listen --no-mdns` (skip the LAN announcement), `discover --timeout
<secs>` (default 3).

## GUI

[`gui/`](gui/README.MD) (`p2p_chat_gui`) is a windowed egui front end
for the same library — the counterpart of the CLI demo above with
Listen / Discover / Dial controls, a chat transcript, and a message
box. It runs all blocking network work on background threads so the
window never freezes:

```sh
# From the repository root:
cargo run --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui             # egui window
cargo run --manifest-path rust/p2p_chat/Cargo.toml -p p2p_chat_gui -- --check  # brief mDNS browse once; exit 1 if browsing fails
```

See [`gui/README.MD`](gui/README.MD) for the window layout, system
(windowing/GL) library requirements, and testing.

## Library API

```rust
use p2p_chat::{connect, discover, listen};

// Listen and learn the address to share:
let (listener, addr) = listen("0.0.0.0:0")?;
let mut peer = p2p_chat::accept(&listener)?;
peer.send_line("hello")?;
let _their_line = peer.recv_line()?;

// Dial a known address (LAN IP, public IPv4, or IPv6):
let mut peer = connect("203.0.113.7:4700")?;

// Or find LAN peers first (mDNS), then dial one:
for found in discover(std::time::Duration::from_secs(3))? {
    println!("{} at {}", found.name, found.address);
}
```

`PeerLink::split()` hands the reading and writing halves to two
threads, which is how the demo binary chats interactively.

## Testing

```sh
cargo test --manifest-path rust/p2p_chat/Cargo.toml
```

Tests run over loopback TCP (line framing, newline rejection, split
halves on threads, EOF handling, mDNS instance-name sanitising) and
need no network beyond loopback; the mDNS browse test tolerates
sandboxes with no multicast.
