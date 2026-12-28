# Cloudflare TURN — implementation plan

Status: **decided direction, not yet implemented.** Companion to
`P2P_ONLINE_PLAY.MD` (architecture) and `TURN_AND_STUN.MD`
(problem/options background).

## Decision

Use **Cloudflare Realtime TURN** as the relay fallback when a
direct P2P connection cannot be established (symmetric
NAT/CGNAT on both sides — the case STUN-only cannot solve).

TURN is a *fallback*, not the default path: ICE prefers
host/server-reflexive candidate pairs and only carries traffic
over a relay allocation when no direct path works. See "Fallback
mechanics" below for what that means concretely.

### Why Cloudflare

- Free tier: **1,000 GB/month egress**, then $0.05/GB — board-game
  sessions are <0.1 MB each, so the free tier covers ~10k
  sessions/month (see `TURN_AND_STUN.MD` "What it costs").
- `stun.cloudflare.com` STUN is free/unlimited — could replace
  Google's STUN as the default too.
- Short-lived per-session credentials (below) — no static
  passwords ship in clients.

## Credential model — why a minting endpoint is required

Cloudflare TURN has no static username/password. The model is:

1. Create a **TURN key** once (dashboard, `cf` CLI, or API):
   returns a key `uid` + `secret`. These stay server-side.
2. To connect, a client needs a short-lived credential pair minted
   by:

   ```
   POST https://rtc.live.cloudflare.com/v1/turn/keys/{keyId}/credentials/generate-ice-servers
   Authorization: Bearer <API token>
   { "ttl": 3600 }
   ```

   → returns `iceServers: [{ urls, username, credential }]`.
   TTL range 60–86400 s.
3. Clients receive only the minted `iceServers` JSON — never the
   key or API token. Leaked credentials expire on their own.

Our handshake window is 30 minutes, far inside the max 24 h TTL —
mint once at session start and nothing else is needed.

### Minting endpoint options

| Option | Verdict |
|---|---|
| **Cloudflare Worker** (~30 lines, env-var secrets) | **Recommended.** Free tier ~100k req/day — orders of magnitude beyond our session rate. Same vendor as the TURN service; `wrangler` deploy is trivial. |
| Firebase callable function | Works, but Cloud Functions generally require the Blaze plan — likely a `russ-8bb71` plan upgrade. Avoid unless already on Blaze. |
| Firestore document holding the secret | **No.** Client-readable; defeats the purpose. |
| Static credentials in the client | Not possible — Cloudflare doesn't issue them; and even if it did, abuse would burn the free tier into paid overage. |

## Fallback mechanics

Two ways to get "TURN only when direct fails":

- **A. Always include TURN URLs (recommended).** ICE gathers
  relay candidates *alongside* host/srflx candidates up front and
  connectivity checks pick the best working pair automatically.
  "Fallback" is then literal: relay carries traffic only when no
  direct path exists. Costs one TURN allocation per session
  (allocations are cheap; bandwidth bills only when actually
  relayed) and zero extra round trips.
- **B. STUN-only first, retry with TURN on failure.** Saves the
  allocation for direct-connect sessions, but adds a second
  handshake wait bounded by the timeout and real complexity in
  offer/answer state. Only worth revisiting if TURN allocations
  ever become a quota/cost concern — they won't at our scale.

Note the fallback happens *inside ICE*, not as an application
retry: including TURN servers does not mean all sessions relay.

## Code impact (already written)

Small and contained — the transport builds ICE servers in one
place:

- `rust/checkers/network/src/lib.rs` —
  `build_peer_connection` currently emits
  `RTCIceServer { urls, ..Default::default() }` (urls only). It
  needs `username`/`credential` populated; `stun_list()` becomes
  an `ice_servers()` builder returning full `RTCIceServer`s (or a
  small config struct). `host_with_game_name` / `join` /
  `fetch_hosted_games` signatures take `stun_servers: &[String]`
  today — they gain the TURN credential material (or accept the
  fetched `iceServers` JSON directly). ~50 lines plus tests.
- `rust/webrtc_firebase` — `SignalingClient`-style addition:
  `fetch_ice_servers()` doing one reqwest GET against the mint
  endpoint; CLI gains TURN config (env `TURN_ICE_SERVERS_URL` or
  flags) next to `--stun`.
- `board_games_godot3`'s checkers module / ggez app / future chess module — pass-through
  only; the shared transport absorbs it.
- **Unchanged**: Firestore handshake, `webrtc_sessions` docs,
  data channel, message envelope, game logic, auth. ICE handles
  the rest.

## Rollout steps

1. Cloudflare account → Realtime → create a TURN key; note key
   id/secret and create an API token (`Realtime` permission).
2. Deploy the mint Worker: `GET /ice-servers?ttl=3600` →
   `iceServers` JSON; secrets via `wrangler secret put`.
   (Optionally also return `stun.cloudflare.com` in the list.)
3. Rust transport: fetch `iceServers` before offer/answer; merge
   TURN urls+credentials into `RTCIceServer`s; keep existing STUN
   urls. Degrade gracefully — if the mint endpoint is unreachable,
   fall back to STUN-only ICE servers (direct play still works).
4. `webrtc_firebase` CLI parity for manual testing.
5. Test: (a) normal session — verify candidates include `relay`
   but traffic still goes direct; (b) force
   `RTCIceTransportPolicy::Relay` behind a temporary debug flag to
   prove the relay path end-to-end; (c) real-world check needs
   two symmetric-NAT peers (two phones on cellular).
6. Ops: watch the Cloudflare usage dashboard; creds TTL 3600 s;
   document the endpoint + env vars in `webrtc_firebase/README.MD`
   next to the Firestore rules section.

## Open items

- **URL coverage**: use whatever `iceServers` the API returns —
  it already includes UDP/TCP/TLS variants (`turn:`/`turns:` on
  3478/443/5349 etc.) for restrictive networks. No hand-picking.
- **wasm32**: the fetch is plain HTTPS and works on web builds in
  principle, but the current wasm stub returns "unavailable on
  web" anyway — revisit if web online play ever ships.
- **Sessions >24 h**: minted creds expire; a connection lasting
  longer would need re-mint + ICE restart. Irrelevant at current
  session lengths (30-min handshake window, board games), noted
  for completeness.
- **STUN default**: optionally switch `DEFAULT_STUN` from Google
  to `stun.cloudflare.com` once the account exists — free and one
  less third party, but unrelated to TURN and can be done
  independently.
