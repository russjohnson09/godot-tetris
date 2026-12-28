# P2P online play — connection-first session architecture

Design note for how online play should work across the board games
(checkers today, chess next, 3+-player games eventually). This
describes the target shape; the current implementation is the
per-game version of it (`rust/checkers/network` +
`rust/webrtc_firebase`). Note: after the Godot 4 removal,
`board_games_godot3`'s checkers module links the `rust/checkers/network_wasm` stub
unconditionally, so its network methods return "unavailable"
errors — online play is currently desktop-only (ggez app), and
restoring it on Godot means swapping the stub for the real
transport again.

## Core ideas

### 1. Connect first, pick a game second

Two players establish a persistent peer-to-peer connection that is
**independent of which game they are about to play**. The handshake
(WebRTC offer/answer via the `webrtc_sessions` Firestore
collection) produces a long-lived data channel; everything after
that — including *which game is being played* — happens as messages
inside the channel.

Today `checkers_network` conflates the two: a `checkers_…` session
means "a checkers game" and the first move is implicitly the game.
Under this model the session is just a pipe between two named
players; the game is a conversation that happens over it.

### 2. Every message carries its game

All traffic on the channel uses a common envelope: an **event
name** and a **game id** (plus payload). The event name says what
happened (`game.offer`, `game.accept`, `move`, `state.snapshot`,
`chat`, …); the game id says which game instance it belongs to.
Receivers dispatch on the pair, so one connection can host a lobby
conversation, several sequential games, or — eventually — several
games at once.

This replaces the bare `move <ff> <fr> <tf> <tr>` strings (now a
`move` envelope event). The `__connected__`/`__disconnected__`/
`__error__` sentinels stay local-only channel notifications — they
were never on the wire; `hello`/`bye`/`error` envelope events are
their wire equivalents.

### 3. One dedicated host owns persistence

Of the two peers, **one is the host** and is solely responsible for
saving game state to Firestore so a game can be resumed after a
refresh/reconnect. The non-host player persists nothing: it
receives all game state from the host (over the P2P channel, and
from Firestore only when (re)joining) and sends only its own
inputs back to the host.

Roles are asymmetric in *responsibility* but symmetric in
*transport*: both directions of the data channel carry messages;
the difference is who is allowed to write authoritative state.

### 4. Game state lives in Firestore, moves live on the wire

The split of concerns:

- **Firestore** = rendezvous (existing SDP handshake) **plus**
  durable state: game-state snapshots written by the host, read by
  a (re)joining player to resume.
- **WebRTC data channel** = all live traffic: moves, events,
  chat — never touches Firestore once open.

## Message envelope (sketch)

The channel stays a string/byte pipe; the envelope is a small
structured payload per message (JSON is the obvious encoding —
the SDP documents already travel as JSON strings):

```json
{
  "v": 1,
  "event": "move",
  "game": "chess:abc123",
  "from": "alice",
  "data": { "from": [4, 6], "to": [4, 4], "promo": null }
}
```

- `event` — namespaced verb (`lobby.*`, `game.*`, `chat`, …).
- `game` — identifies the game instance; empty/`lobby` for
  connection-level chatter. New games mint a fresh id so stale
  messages from an ended game are ignored.
- `from` — display name, for UI attribution.
- `data` — per-event payload owned by the game's codec.

Well-known events every front-end understands: `hello` (peer
name/versions on connect), `bye`, `error`, `ping`/`pong`.
Game-specific events (`move`, `resign`, `rematch`, …) are defined
per game and namespaced under the game id.

## Firestore data model (sketch)

Existing: `webrtc_sessions/{sessionId}` holds the offer/answer
handshake plus lobby metadata (`gameName`, `expiresAt`).

Add, per session, a state area written **only by the host**:

```text
webrtc_sessions/{sessionId}/state/{gameId}
    { snapshot: <game-defined JSON>, revision: <int>,
      updatedAt, updatedBy: <host name> }
```

- The host writes a snapshot on every accepted move (or at a
  coarser cadence for high-frequency games); `revision` orders
  them and lets a rejoining peer detect gaps.
- A joining/resuming peer reads the newest snapshot for the game
  id it wants, then catches up on live events over the channel.
- Security rules should restrict writes on `state/**` to the
  session's host (identified by `callerName`/auth uid) — today the
  collection is effectively public under test-mode rules; see
  `rust/webrtc_firebase/README.MD` for the rules this needs.
- Snapshots must be self-contained enough to rebuild a frontend
  from scratch (FEN + move history for chess, board + turn for
  checkers, seed + piles for solitaire-style games).

## Roles and flows

**Establish:** host publishes offer → joiner answers → data
channel opens → both exchange `hello` (names, capabilities).
Connection-level events (lobby chat, game offers) flow with no
game id or a lobby id.

**Start a game:** either side sends `game.offer {game: "chess",
rules: …}`; the other accepts/declines. The accept mints the
`game` id. Host/joiner designation for *that game* is settled in
the offer (e.g. the offerer hosts, or roles are negotiated) and
is **fixed for the game's duration** — no mid-game handoff; if
the host disconnects the game pauses (see Decisions).

**Play:** moves are `move` events under the game id. The game
host validates, applies, and rebroadcasts the canonical event;
peers render it. (For 1v1 games either peer could validate, but
keeping one authority per game is what makes 3+ players and
resume tractable.)

**Resume:** a player refreshes mid-game. Reconnection is always
a **fresh session** — the player re-runs the handshake, reads the
host's latest `state/{gameId}` snapshot from Firestore, then asks
the host for any events after `revision` it missed. The host can
also push a fresh snapshot on peer (re)join.

**End:** `game.over` carries the result; the game id is retired.
The *connection* stays up — rematch is just a new `game.offer`
over the same channel (today's `rematch_*` messages become this).

## Why this shape

- **One connection, many games** — no new handshake per game;
  sequential games, lobbies, and (later) concurrent games all
  multiplex on one channel via game ids.
- **Host-authoritative persistence** — only one writer means no
  merge conflicts, simple rules, and the joiner stays a thin
  client: all truth flows host → peer over P2P, Firestore only
  matters at join/resume time.
- **3+ players** — a star topology falls out naturally: every
  player holds a P2P channel to the host (or a mesh later), all
  events are addressed by game id + sender, and the host remains
  the single authority/persister. Game ids also let a lobby run
  several tables at once.

## Current state → target

| Piece | Today | Target |
|---|---|---|
| Signalling | `webrtc_firebase::SignalingClient`, `webrtc_sessions` docs | unchanged |
| Transport | `p2p_transport` (`rust/p2p_transport`) — strings over mpsc, `GameProfile` (session prefix + channel label) per game; `checkers_network` is now the thin checkers layer | shared transport crate — **done** |
| Wire format | JSON envelope `{v, event, game, from, data}` on the wire (`hello`/`bye` auto-sent by the transport; checkers `move`/`rematch_*` events); legacy bare strings still parsed inbound, `__sentinel__`s remain local-only | envelope everywhere — **in progress** (per-game codecs migrate as games adopt the transport) |
| Game coupling | session prefix *is* the game; `local_color` is `checkers_core::Color` | session is game-agnostic; per-game codec + role negotiation inside channel |
| Persistence | none (Firestore sees handshake only) | host-written `state/{gameId}` snapshots for resume |
| Auth | optional ID token via `chat_firebase`/`FirebaseAuth` node | unchanged; rules tighten per above |

## Migration path

1. ~~Extract the transport half of `checkers_network`~~ — **done**:
   `rust/p2p_transport` owns the handshake/pump/naming/listing/
   rematch/auth helpers behind a `GameProfile`
   (session prefix + channel label); `checkers_network` keeps the
   `checkers_`/`checkers` profile, the `move` hop codec, and the
   host=Light/joiner=Dark assignment (rematch is connection-level,
   so it lives in the transport).
   `checkers_app`, the `board_games_godot3` checkers module and the wasm stub are
   unchanged.
2. ~~Introduce the envelope + `hello`/`bye`/`error` events~~ —
   **done**: `p2p_transport::Envelope` (`{v:1, event, game, from,
   data}`) is the shared wire format; the transport auto-sends
   `hello` on channel open and `bye` on hang-up, and carries
   `local_name` for `from` stamping. `checkers_network` speaks
   `move` (`data.from`/`data.to` square pairs, `game` = session id)
   and `rematch_*` envelope events; inbound parsers still accept
   the legacy bare strings so older peers interoperate. `error`,
   `ping`, `pong` constants are defined but unused so far. Note the
   `__*_sentinel__` strings remain *local* channel notifications —
   they were never on the wire; `hello`/`bye` are their wire
   equivalents.
3. Add host-written `state/{gameId}` snapshots + resume read for
   checkers; then port chess (the `board_games_godot3` chess module has no network half
   yet — it gets one on this transport from the start).
4. Generalize lobby metadata (`gameName` exists; add capabilities
   like player count / ruleset) once two games share sessions.

## Real-time / high-frequency games

JSON envelopes are fine for board games (a move is tens of bytes,
sent a few times a minute) and remain fine for platformers *if*
the traffic is shaped correctly — the encoding is never the
bottleneck; the delivery semantics are.

- **Send deltas, not frames.** Position updates go out at ~15–30
  Hz (not per render frame) and clients interpolate between them.
  A position message is ~30–50 bytes of payload + ~100 bytes of
  envelope; even 60 Hz for a lobby of players is only tens of
  KB/s — well within a data channel's capacity.
- **Use unreliable/unordered delivery for positions.** The
  default data channel is reliable + ordered (TCP-like): one lost
  packet head-of-line-blocks everything behind it, and you receive
  stale positions you didn't want. Position/velocity events want
  `ordered: false` with bounded retransmission (or none) —
  "latest wins". webrtc-rs exposes this via the data channel's
  reliability init (`ordered`, `max_retransmits`,
  `max_packet_life_time`); the transport should support per-channel
  or per-message-class reliability rather than one global mode.
  Control-plane events (`game.offer`, `move` for board games,
  `state.snapshot`) stay reliable + ordered.
- **`data` is opaque.** When a game outgrows JSON payloads —
  60 Hz many-entity state, big snapshots — it can declare a
  compact or binary codec (MessagePack/bincode/tagged binary)
  inside `data` without touching the envelope. Add an `encoding`
  field only when the first game actually needs it.

## Decisions

These were open questions; they are now settled:

- **Envelope encoding — JSON, period.** Every message is JSON
  until a game demonstrably needs something else; `data` stays
  opaque so a per-game codec can be added later without touching
  the envelope. No `encoding` field for now.
- **Snapshot cadence — every move.** These are board games whose
  moves are measured in seconds; a snapshot per accepted move is
  trivially cheap and makes resume a single-document read. The
  real-time section above covers what changes if high-frequency
  games ever arrive.
- **Reconnection — fresh session.** A dropped connection is not
  resumed in place; the player re-handshakes (new or reused
  session per lobby rules) and catches up from the host's latest
  `state/{gameId}` snapshot plus any events after its `revision`.
- **Host role is fixed for the whole game.** The player who
  hosted a given game stays its host — and therefore its sole
  Firestore writer — until the game ends; there is no mid-game
  promotion or handoff. If the host disconnects, **the game
  pauses** until the host returns (or the game is abandoned);
  the joiner neither takes over persistence nor declares a
  winner unilaterally.

## Open questions

- **TURN** — decided: Cloudflare Realtime TURN as the fallback
  relay (problem/options in `TURN_AND_STUN.MD`, implementation
  plan in `CLOUDFLARE_TURN.MD`). Not yet implemented.
- **Lobby capabilities** — what `game.offer` negotiates beyond
  game id (ruleset, player count, rematch policy) once a second
  game shares sessions.
- **3+ player topology** — star through the host is the assumed
  default (host already owns authority + persistence); whether
  peer-to-peer forwarding between non-hosts is ever worth it is
  undecided.
- **Session lifetime** — whether one P2P connection is expected
  to host an entire play session (many sequential games) or
  expire; affects how `expiresAt`/cleanup should work.
