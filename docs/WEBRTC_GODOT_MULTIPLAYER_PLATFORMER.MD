# WebRTC P2P for a 2–4 player Godot multiplayer platformer?

Research question (from `BOT_TASKS.MD`): *would a WebRTC peer-to-peer
connection be good enough for a Godot multiplayer platformer with
2–4 players, and what are the alternatives?*

## TL;DR verdict

**Yes — with caveats that have little to do with raw transport speed.**
Godot 4 ships a built-in `WebRTCMultiplayerPeer`, so the whole
high-level multiplayer API (RPCs, `MultiplayerSpawner`/
`MultiplayerSynchronizer`, channels) works over WebRTC data channels
unchanged. For a casual/co-op platformer at 2–4 players the data
volume is tiny and WebRTC's latency is comparable to raw UDP/ENet.
The real costs are elsewhere:

1. **You must build/buy a signalling channel** (lobby + SDP/ICE
   exchange). Godot deliberately does not do this part.
2. **NAT traversal needs TURN in some cases** (both ends behind
   symmetric NAT / carrier-grade NAT), which means relay infra.
3. **The authority model matters more than the transport**: a
   platformer should be host-authoritative over shared state with
   interpolated remote players (and optionally prediction for your
   own character) — see "Platformer design" below. P2P mesh vs.
   host-relay is a design choice, not an automatic WebRTC property.

If none of those bite (friends-only co-op, browser export, or Steam),
WebRTC is a perfectly good choice. If you need public-player
matchmaking and anti-cheat, a dedicated authoritative server is the
right answer regardless of transport.

## What Godot gives you out of the box

Godot 4's high-level multiplayer API talks to any `MultiplayerPeer`.
Three implementations ship in the engine ([high-level multiplayer
docs](https://docs.godotengine.org/en/stable/tutorials/networking/high_level_multiplayer.html)):

| Peer | Transport | Browser export | NAT behaviour |
|---|---|---|---|
| `ENetMultiplayerPeer` | UDP (ENet: reliable/unreliable channels) | ❌ no UDP in browsers | Direct only; host needs port-forwarding (or UPnP, not built in) |
| `WebSocketMultiplayerPeer` | WebSocket over TCP | ✅ | Client connects out to a server; through most proxies/NATs, but TCP head-of-line blocking under loss |
| `WebRTCMultiplayerPeer` | SCTP data channels over DTLS/UDP | ✅ | STUN hole-punching, optional TURN relay, encrypted by design |

On desktop/mobile all three work; **on HTML5 export only WebSockets
and WebRTC exist** (no raw TCP/UDP access), which is the single
strongest argument for WebRTC if a web build matters.

### `WebRTCMultiplayerPeer` specifics

From the [class reference](https://docs.godotengine.org/en/stable/classes/class_webrtcmultiplayerpeer.html):

- It builds a **full mesh** of `WebRTCPeerConnection`s (one per peer
  pair), or runs in client/server modes (`create_client(peer_id)` /
  `create_server()`), where the `MultiplayerAPI` layer additionally
  enables **peer exchange and packet relaying through the server** —
  i.e. clients can talk directly once introduced, or fall back to
  relaying via the host. For 2–4 players this is the mode to use.
- Each connection gets **three data channels — reliable, unreliable,
  and unreliable_ordered** — matching Godot's three transfer modes.
  Extra channels (one transfer mode each, WebRTC-style) can be
  requested via `channels_config`. Separate channels mean a lost
  reliable packet never blocks your movement stream.
- Unreliable channels are created with a packet lifetime
  (`unreliable_lifetime`, default 1), so stale movement updates are
  dropped instead of delivered late — exactly what you want for
  position sync.
- It **does not create offers or set descriptions**: you supply each
  `WebRTCPeerConnection` in `STATE_NEW` via `add_peer()`, and you are
  responsible for signalling (gathering ICE candidates, exchanging
  SDP, feeding remote descriptions). This is the integration work.

## Is the transport fast enough for a platformer?

Yes, comfortably, for this genre and player count:

- **Latency**: a direct WebRTC data channel is UDP underneath
  (SCTP/DTLS). Round-trip time is the speed-of-light/network path,
  essentially the same as ENet/raw UDP between the same machines.
  The overhead vs. raw UDP is small (DTLS encryption, SCTP headers);
  tens-of-ms differences only appear under heavy loss, where SCTP's
  congestion control also makes it a better network citizen than
  blasting raw UDP.
- **Bandwidth**: a platformer's per-player sync state is tiny —
  position, velocity, facing/animation state. Even at an extravagant
  60 updates/s × 4 players × ~100 bytes, you are in the tens-of-kbps
  range per peer. A full mesh at 4 players is 6 connections; nothing.
- **Ordering/reliability are solved per-channel**: movement on
  `unreliable` (drop-stale) or `unreliable_ordered`, events
  (jump/pickup/door) on `reliable`. This is the standard Godot RPC
  setup and maps 1:1 onto WebRTC data channel configurations
  (reliable / `maxPacketLifeTime` partial reliability) per
  [MDN's data-channel docs](https://developer.mozilla.org/en-US/docs/WebRTC/Data_channels)
  and RFC 8831 (SCTP over DTLS).
- **Jitter**: consumer connections jitter; Godot's physics
  interpolation (`physics/common/physics_interpolation`) plus
  `MultiplayerSynchronizer` replication smoothing hides most of it
  for remote characters. Budget ~100 ms of interpolation delay for
  remote avatars is normal and invisible in a co-op platformer.

Where WebRTC is *worse* than ENet: connection setup takes seconds
(ICE gathering + signalling round-trips vs. ENet's instant connect),
and if direct pairing fails you pay a relay hop (extra RTT).
Neither matters for a lobby-based co-op game.

## Platformer design: the part that actually decides feel

Transport choice does not make a platformer feel good or bad; the
sync model does. Lessons from [Gaffer On Games' networking
series](https://gafferongames.com/post/what_every_programmer_needs_to_know_about_game_networking/)
applied here:

1. **Do not use lockstep.** Exchanging inputs and simulating
   identically on every machine requires bit-level determinism of
   physics across platforms — a losing battle with
   `CharacterBody2D`, floats, and engine versions. (Our Rust
   checkers gets away with move-replay because checkers rules are
   integer/discrete; a physics platformer is not checkers.)
2. **Host-authoritative shared state.** The host (peer 1) simulates
   enemies, pickups, doors, checkpoints, moving platforms — anything
   players interact *with*. Clients send input intent
   (`@rpc("any_peer", "unreliable_ordered")` to the host); the host
   replicates results via `MultiplayerSynchronizer` on
   unreliable channels, events on reliable ones.
3. **Your own character is the latency problem.** Input → host →
   replicated position back to you adds ~1 RTT before your avatar
   moves. Options, in increasing complexity:
   - *Co-op casual*: accept it if RTT ≲ 80 ms, hide it with
     responsive animation/sound. Fine for friends on decent links.
   - *Client-authoritative own avatar*: each client simulates its
     own player and broadcasts transform; the host validates
     (speed/position sanity, kill-plane checks) and owns everything
     else. Feels instant; a cheater could teleport — acceptable
     when players are friends, and the Godot docs' "secure
     multiplayer design" section still recommends validating rather
     than trusting blindly.
   - *Client-side prediction + reconciliation*: host-authoritative
     but predict your own movement locally and replay inputs after
     corrections. Best feel, most code. Usually overkill for 2–4
     player co-op.
4. **Interactions**: keep player↔player physics minimal (players
   pass through each other or gently push). Anything two players
   can physically manipulate (crates, seesaws) should be simulated
   by the host only, with clients observing replicated transforms.
5. **Late join / host migration are not free.** With host-relay
   topology, if the host leaves, the session ends. That is fine for
   drop-in co-op sessions; it is not acceptable for persistent
   worlds — that is dedicated-server territory.

## The two infra costs: signalling and TURN

### Signalling (you must provide it)

WebRTC needs a rendezvous to exchange SDP/ICE candidates before any
media flows. Godot provides none. Options:

- **Tiny dedicated signalling WebSocket server** (the common DIY
  route): holds lobby rooms/session codes, forwards offer/answer/
  ICE messages between peers in a room, then gets out of the way.
  A few hundred lines in any language; can be a headless Godot
  export or a standalone WS service. This also gives you the lobby
  UX (codes like this repo's `checkers_XXXXXX`).
- **Reuse this repo's Firestore pattern** (`rust/webrtc_firebase`,
  `rust/checkers` network play): poll a `webrtc_sessions/{id}`
  document for offer/answer. Works today for 1 host + 1 client.
  For 2–4 players in *host-relay* mode you only need one signalling
  document per client↔host pair (clients never signal with each
  other directly until peer exchange, which `MultiplayerAPI`
  handles over the already-open host channel), so the pattern
  scales to 4 players without an n² document explosion. Costs are
  Firestore reads for polling and the permissive-rules caveat
  documented in `rust/webrtc_firebase/README.MD`.
- **Steam lobbies** (see alternatives): signalling *and* NAT
  traversal included.

### TURN (sometimes required)

STUN-based hole punching fails when both sides are behind symmetric
NAT or carrier-grade NAT (common on mobile connections). The fix is
a TURN relay server (`coturn` self-hosted, or a managed provider —
Cloudflare, Twilio, Metered, …), configured as an ICE server on the
`WebRTCPeerConnection`. For a friends-only game you can ship
STUN-only and accept "sometimes can't connect"; for a public release
budget for TURN from day one — it will otherwise be your top support
issue. Note a TURN relay only carries traffic when direct pairing
fails; it is cheap at platformer bandwidths.

## Alternatives

| Option | When it wins | Costs / gotchas |
|---|---|---|
| **`ENetMultiplayerPeer`** (default) | LAN play, friends with port-forwarding/UPnP, simplest possible setup, lowest setup latency | No browser; internet hosting needs router config; no NAT traversal help |
| **`WebSocketMultiplayerPeer`** | Browser + simple client/server through proxies; pairs naturally with a dedicated (headless Godot) server | TCP head-of-line blocking under packet loss → spikier latency; needs a reachable WS server |
| **`WebRTCMultiplayerPeer`** (this research) | Browser export, cross-NAT friends play without port-forwarding, free encryption (DTLS), host-relay + peer-exchange built in | You build signalling; TURN needed for hard NATs; slower session setup; Android/iOS WebRTC export quirks to test |
| **Dedicated server** (headless Godot export, ENet or WebSocket) | Public matchmaking, persistence, real authority/anti-cheat, host never rage-quits | You host/operate a server (cost + ops); discovery/matchmaking still DIY or via a backend |
| **Steam** ([GodotSteam](https://github.com/GodotSteam/GodotSteam): SteamNetworkingSockets/RTC + lobbies) | Steam release: NAT traversal, relay, lobbies, invites solved by Steam's infrastructure, free at game scale | Steam-only audience; requires Steamworks SDK integration and a Steam app presence; no browser |
| **Hosted backends** — [Nakama](https://heroiclabs.com/nakama/) (open-source, self-hostable, Godot SDK available), Colyseus (JS authoritative rooms + community Godot client), Playroom (hosted WebRTC rooms, browser-first) | Matchmaking, presence, storage, chat, and (for Nakama/Colyseus) authoritative servers in one box | Another dependency/service to operate or pay for; authority model is server-based whether you wanted it or not |
| **Roll your own on raw `WebRTCPeerConnection`** (like this repo's Rust checkers) | Maximum control; useful when Godot's `MultiplayerAPI` doesn't fit | You re-invent lobby, replication, spawn sync — in Godot this is almost never worth it vs. `WebRTCMultiplayerPeer` |

(Photon Fusion et al. are primarily Unity stacks; Godot support is
not first-class, so they don't change the decision here.)

## Recommendation for a 2–4 player co-op platformer in this repo

1. **Transport**: `WebRTCMultiplayerPeer` in server-relay mode —
   `create_server()` on the host, `create_client(id)` on joiners;
   `MultiplayerAPI` then handles peer exchange/relay. Inputs via
   unreliable-ordered RPC to the host; transforms via
   `MultiplayerSynchronizer`; events via reliable RPC.
2. **Authority**: host owns shared world state; start with
   client-authoritative avatars + host sanity checks for feel, or
   host-simulated avatars if your group plays on good links.
   Add prediction only if playtests demand it.
3. **Signalling**: fastest path reuses the existing pattern —
   one Firestore signalling document per joining client
   (`platformer_XXXXXX` session prefix, mirroring `checkers_`),
   polled like `rust/checkers` network play. Graduate to a tiny
   WebSocket signalling/lobby server when you outgrow polling
   (faster joins, presence, chat) — the game code above the
   `MultiplayerPeer` does not change.
4. **Before any public release**: add a TURN server (self-hosted
   `coturn` is fine at this bandwidth) and test the NAT matrix
   (home router, mobile hotspot/CGNAT, strict firewall). If the
   release target becomes Steam-first, evaluate GodotSteam RTC
   instead and drop both signalling and TURN work.
5. **Choose ENet instead** if the game is desktop-only, friends
   host their own sessions, and you would rather spend your time
   on gameplay than on signalling/TURN. It is the shortest path to
   a working 4-player co-op build; WebRTC earns its keep when
   browsers, mobile networks, or no-port-forwarding matter.

## Suggested prototype checklist

- [ ] Lobby scene: host creates session code, joiners enter it
      (signalling via Firestore docs, one per client, or a WS lobby).
- [ ] `WebRTCPeerConnection` per remote peer with Google STUN
      (and later TURN) ICE servers; `add_peer()` into
      `WebRTCMultiplayerPeer`; verify `peer_connected` on all sides.
- [ ] Player scene with `MultiplayerSpawner` + synchronizer;
      host spawns all avatars; clients replicate own input/transform
      per the authority choice above.
- [ ] Physics interpolation on; measure feel at simulated
      50/100/150 ms RTT (network conditioners / `tc netem`).
- [ ] Disconnect handling: peer leaves mid-level, host leaves,
      joiner with wrong session code.
- [ ] Export targets: test Android (INTERNET permission) and, if
      planned, HTML5 (WebRTC is the only peer that works there).

## References

- Godot docs — High-level multiplayer (peers, RPCs, channels,
  security guidance):
  <https://docs.godotengine.org/en/stable/tutorials/networking/high_level_multiplayer.html>
- Godot docs — `WebRTCMultiplayerPeer` class (mesh/server/client
  modes, relay support, channel creation):
  <https://docs.godotengine.org/en/stable/classes/class_webrtcmultiplayerpeer.html>
- Godot docs — `WebRTCPeerConnection` / `WebRTCDataChannel`
  (signalling you must implement, ICE server configuration):
  <https://docs.godotengine.org/en/stable/classes/class_webrtcpeerconnection.html>
- MDN — WebRTC data channels (reliable/unreliable/partial-reliability
  semantics):
  <https://developer.mozilla.org/en-US/docs/WebRTC/Data_channels>
- Glenn Fiedler, *What Every Programmer Needs To Know About Game
  Networking* (lockstep vs. client/server, prediction/reconciliation):
  <https://gafferongames.com/post/what_every_programmer_needs_to_know_about_game_networking/>
- RFC 8831 — WebRTC Data Channels (SCTP over DTLS):
  <https://datatracker.ietf.org/doc/html/rfc8831>
- coturn (self-hosted STUN/TURN): <https://github.com/coturn/coturn>
- GodotSteam (SteamNetworking/RTC + lobbies for Godot):
  <https://github.com/GodotSteam/GodotSteam>
- Nakama (open-source game server with Godot client):
  <https://heroiclabs.com/nakama/>
- Sibling work reusing the same signalling pattern in this repo:
  [`rust/webrtc_firebase`](../rust/webrtc_firebase/README.MD) ·
  [`rust/checkers` network play](../rust/checkers/README.MD)
