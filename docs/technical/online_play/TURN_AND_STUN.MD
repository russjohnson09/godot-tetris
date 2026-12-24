# TURN / STUN and NAT traversal for P2P play

Why online play works between some peers and silently fails
between others, what it would take to fix that, and what we
currently ship. Companion to `P2P_ONLINE_PLAY.MD`.

## The problem in one paragraph

WebRTC peers find each other through **ICE** (Interactive
Connectivity Establishment): each side gathers candidate addresses
and the pair tries them until one works. **STUN** helps by asking a
public server "what is my public address?", producing a
*server-reflexive* candidate. That is enough for most home
networks — cone NATs let an outbound-initiated packet create a
pinhole the peer can reply through.

It is **not** enough when both sides sit behind **symmetric NAT or
CGNAT** (very common on mobile carriers and some ISPs): each
outbound packet gets a *different* external port, so the
server-reflexive address the peer tries is already stale. No
combination of host/srflx candidates can connect — ICE fails, the
data channel never opens, and from the user's side it looks like
the game hangs at "waiting for opponent…".

The fix is **TURN** (Traversal Using Relays around NAT): a public
server both peers can always reach, which forwards their traffic.
The connection still works; it just takes a detour through the
relay, adding latency and server bandwidth cost.

## Where we are today

- `checkers_network` configures exactly one ICE server:
  `stun:stun.l.google.com:19302` (`DEFAULT_STUN`), overridable
  with `--stun URL` (repeatable) on the CLI.
- `webrtc_firebase`'s CLI exposes the same `--stun` flag.
- **No TURN credentials are ever set.** `build_peer_connection`
  builds `RTCIceServer { urls, ..Default::default() }` — urls only.
  `webrtc_firebase`'s README already flags this: "a TURN URL with
  credentials needs config support — not wired up."
- Consequence: online play works peer-to-peer on the same LAN,
  over VPNs, or when at most one side is behind symmetric NAT.
  Two symmetric-NAT/CGNAT peers (e.g. two phones on cellular)
  cannot connect, period.

## What the code already supports

webrtc-rs 0.21 has the full API surface — nothing is missing at
the library level:

- `RTCIceServer` has `urls`, `username`, and `credential` fields
  (TURN auth is just long-lived username/password or a token —
  see coturn's REST API below).
- `RTCConfigurationBuilder::with_ice_transport_policy(
  RTCIceTransportPolicy::Relay)` forces relay-only candidates —
  useful for *testing* TURN without needing a symmetric NAT.

What is missing is plumbing: CLI flags / env vars / Firebase
config fields for TURN URLs + credentials, and passing them into
`RTCIceServer` instead of `..Default::default()`.

## What it costs

TURN bills per GB relayed (Cloudflare bills egress only;
Metered counts ingress + egress). Board-game traffic is tiny:

| Scenario | Per-session traffic | Sessions per GB |
|---|---|---|
| Board game, 30 min (~200 envelope messages) | <0.1 MB | ~10,000+ |
| Platformer, 30 min (30 Hz position updates, 2 players) | ~20 MB | ~50 |

Current pricing (checked 2026-12):

- **Cloudflare Realtime TURN** — $0.05/GB egress, **first
  1,000 GB/month free**; `stun.cloudflare.com` STUN is free and
  unlimited. Free tier ≈ 10k board-game or ~50 platformer
  sessions/month — effectively free at hobby scale.
- **Metered Open Relay** — **20 GB/month free** TURN (free
  account + API key, ports 80/443, `turns` supported); STUN
  unlimited. Paid plans start at $99/mo — more than we need.
- **Self-hosted coturn** — ~$5/mo VPS (e.g. Hetzner, ~20 TB
  included traffic): flat rate, bandwidth a non-issue at our
  scale; cost is ops time, not money.

The real costs are not bandwidth: credential management
(expiring credentials want a minting backend or coturn's
`use-auth-secret` HMAC scheme) and the extra latency of a relay
hop versus direct P2P.

## Options for a TURN server

| Option | Cost | Ops burden | Notes |
|---|---|---|---|
| **coturn self-hosted** on a cheap VPS | ~$5/mo VPS + bandwidth; TURN relays *all* session bytes, so bandwidth is the real cost (a board-game session is tiny — KB/s — platformers are heavier) | You run it: TLS cert, credentials, monitoring | Simplest to control; `use-auth-secret` gives REST-credential support so no static passwords ship in clients |
| **Managed TURN** (Cloudflare Calls/TURN, Metered, Twilio NTS, Xirsys) | Free tiers exist (Cloudflare ~1 TB/mo free-ish; Metered has a free tier); paid scales with GB relayed | None | Credentials are usually per-session REST-issued — needs a small backend or Firebase Function to mint them |
| **Keep STUN-only** | $0 | None | Fine for same-LAN/dev/VPN play and most home connections; fails for the symmetric-NAT pair case |

Board-game traffic is so small that even a self-hosted VPS's
bandwidth bill would be negligible at hobby scale — the honest
blocker is ops complexity and credential management, not money.

## If/when we add TURN

**Decided:** Cloudflare Realtime TURN as the fallback relay —
the credential model, minting endpoint, code impact, and rollout
steps are in `CLOUDFLARE_TURN.MD`. The notes below remain as the
generic background for how TURN credentials get plumbed through
`webrtc-rs` regardless of provider.

1. **Config surface**: `TURN_URLS`, `TURN_USERNAME`,
   `TURN_CREDENTIAL` env vars (and/or `--turn` flags), alongside
   the existing `--stun`. Never commit credentials — treat them
   like the Firebase API key: public-ish config is OK for a
   throwaway credential, real deployments want expiring
   credentials.
2. **Expiring credentials (recommended)**: coturn's
   `use-auth-secret` REST scheme — username is
   `<expiry-timestamp>:<user>`, credential is
   `base64(hmac-sha1(secret, username))`. Clients compute it
   locally from a shared secret fetched at runtime (e.g. a
   Firestore doc or Firebase Function), so no static password
   ever ships. Managed providers offer the same REST-credential
   pattern.
3. **Transport plumbing**: `checkers_network`'s
   `stun_list()` becomes an `ice_servers()` builder that emits
   `RTCIceServer`s with credentials; `webrtc_firebase`'s CLI gets
   the same flags. One shared place — do not fork per game.
4. **Keep STUN first in the list**: ICE tries all candidates and
   prefers host/srflx pairs anyway; TURN is the fallback, not the
   default path. Cost stays near zero until a session actually
   needs the relay.
5. **Test path**: `ice_transport_policy = Relay` + a local
   coturn (`docker run coturn/coturn`) lets you verify the relay
   path on one machine without needing two NATed networks.
   Real-world verification still needs one symmetric-NAT pair —
   two phones on cellular is the reliable repro.

## References

- RFC 8445 (ICE), RFC 8656 (TURN):
  <https://datatracker.ietf.org/doc/html/rfc8445> ·
  <https://datatracker.ietf.org/doc/html/rfc8656>
- coturn (self-hosted TURN server): <https://github.com/coturn/coturn>
- Managed TURN options: Cloudflare Calls/TURN,
  <https://www.metered.ca/tools/open-source/beame> (open-source
  TURN), Twilio Network Traversal Service, Xirsys.
- webrtc-rs ICE server config:
  <https://github.com/webrtc-rs/webrtc>
