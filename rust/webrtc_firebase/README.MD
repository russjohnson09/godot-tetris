# webrtc_firebase — WebRTC P2P chat, Firestore signalling

Establishes a **WebRTC peer-to-peer data channel between two
clients** ([`webrtc`](https://crates.io/crates/webrtc) 0.21,
pure-Rust webrtc-rs) and uses **Cloud Firestore purely as the
handshake/signalling database**: one side publishes its SDP offer
in a document, the other reads it, publishes its answer, and from
that moment the chat traffic flows directly between the two
processes — Firestore never sees a chat message.

The Firebase project/config is **the same one `rust/chat_firebase`
uses** (`russ-8bb71`, database `(default)`, same `FIREBASE_*` env
overrides, same optional `FIREBASE_ID_TOKEN`). This crate targets
the same project by default so a single Firebase setup serves both
tools; the config struct is copied (not depended on) so the crate
stays standalone like the others under `rust/`.

## Quick start

Two terminals, one agreed session id:

```sh
# Terminal 1 — caller: publishes its offer, waits for the answer
cargo run --manifest-path rust/webrtc_firebase/Cargo.toml -- \
  offer --session demo --name Alice

# Terminal 2 — callee: picks up the offer, publishes the answer
cargo run --manifest-path rust/webrtc_firebase/Cargo.toml -- \
  answer --session demo --name Bob
```

Either side may be started first (the callee polls until the offer
appears). Once the data channel opens, type a line + Enter to send;
Ctrl-D (EOF) or Ctrl-C hangs up. `--session` may be omitted on the
caller side to get a random 6-letter code, printed for sharing.
`--stun URL` (repeatable) overrides the default Google STUN server;
`--timeout-secs N` (default 120) bounds every wait.

`cargo test --manifest-path rust/webrtc_firebase/Cargo.toml` runs
the offline unit tests (config, session-id sanitization, document
building/parsing). No live test runs automatically.

> **Smoke tests left in the database:** implementation verified
> the full flow live against the project: sessions
> `smoke-wf-dec14a` (offer only, from a first aborted run) and
> `smoke-wf-dec14b` (complete handshake, chat lines crossed both
> ways). Delete those documents in the Firebase console if
> unwanted; there is deliberately no delete command.

## ⚠️ Security status of the configured project (read first)

Same warning as [`rust/chat_firebase`](../chat_firebase/README.MD):
at implementation time the `russ-8bb71` project's Firestore rules
were still permissive enough for **unauthenticated** reads/writes
(test-mode rules). Treat the database as world-readable/writable
until you deploy real rules. The rules for this collection are in
"Setup" below. Note what is in these documents: SDP offers/answers
(IP addresses, DTLS fingerprints) — readable by anyone with access
under permissive rules. The media itself stays encrypted by
WebRTC's DTLS-SRTP/SCTP, but don't publish offers for sessions you
care about keeping private under test-mode rules.

## How it works

### Data model

One document per handshake, no subcollections:

```text
webrtc_sessions/{sessionId}   { offer, answer, callerName, calleeName,
                                state: "offered" → "answered",
                                createdAt, clientCreatedAt,
                                updatedAt, clientUpdatedAt,
                                gameName, expiresAt   (optional lobby metadata) }
```

- `offer`/`answer` hold serialized `RTCSessionDescription` JSON
  (the SDP text with all ICE candidates embedded).
- The caller creates the document (`POST …?documentId=…`); a
  `409 ALREADY_EXISTS` fails loudly so two callers can't overwrite
  each other's handshake. The callee updates only the answer
  fields (`PATCH` + `updateMask`).
- Session ids go through the same sanitization as
  `chat_firebase`'s room ids (`/` → `-`, reserved shapes escaped).
- **Optional lobby metadata:** a host publishing via
  `create_session_with_metadata` adds `gameName` (a human-readable
  game name string, written — possibly empty — by every create)
  and `expiresAt` (a timestamp join-by deadline, present only
  when a TTL was given). Listing clients
  (`list_sessions_newest_first`) parse the document id out of the
  resource name and both fields back into `Session::session_id` /
  `game_name` / `expires_at`; helpers `sort_sessions_newest_first`
  and `session_is_expired` (which falls back to
  `createdAt + TTL` for documents without `expiresAt`) implement
  the newest-first, still-joinable filtering lobbies need.
- **Listing:** `list_sessions_newest_first(limit)` is one
  `POST …/documents:runQuery` with a bare
  `orderBy createdAt DESCENDING, limit` (no `where` clause — an
  equality filter plus ordering by another field would need a
  composite index; a single-field order uses the automatic
  single-field index, and callers filter the page client-side).

### Signalling flow (non-trickle, polled)

```text
Alice (offer)                              Bob (answer)
    │                                          │
    │ create_data_channel("chat")              │  poll get_session (1 s)
    │ create_offer → set_local_description     │
    │ wait ICE gathering Complete              │
    │ ── write {offer, state:"offered"} ──▶ Firestore
    │                                          │  read offer → set_remote_description
    │  poll get_session (1 s)                  │  create_answer → set_local_description
    │                                          │  wait ICE gathering Complete
    │  ◀── write {answer, state:"answered"} ── │
    │ set_remote_description(answer)           │
    │                                          │
    ╰──────── data channel open ───────────────╯
              chat flows here, peer-to-peer;
              Firestore is out of the loop
```

**Non-trickle ICE**: each side waits for `RTCIceGatheringState::
Complete` before publishing, so the published SDP already contains
every candidate (host + server-reflexive via STUN) — exactly the
pattern of the webrtc-rs offer/answer examples. The whole
handshake is therefore **two document writes + polling reads**.
Trickle ICE (each `on_ice_candidate` written to a `candidates`
subcollection as it fires) would connect faster but costs a
Firestore write per candidate and needs dedupe/ordering logic on
the polling side; it's the documented next step, not needed here.

**Polling, not listeners**: like `chat_firebase`, this REST client
has no realtime `listen` stream, so each side polls its session
document once per second until the other side's field appears.
Handshake latency is therefore ~1 s of polling on top of ICE
gathering (usually a few seconds). Writes happen only twice per
session, so polling cost is reads on an unchanged document —
stay within Spark-plan allowances or widen the interval.

### WebRTC side (webrtc-rs 0.21)

0.21 is a rewrite with a builder/trait API; this crate follows its
own `data-channels-offer-answer` example almost line for line:

- `PeerConnectionBuilder` with `RTCConfiguration` (STUN servers),
  `MediaEngine` + default interceptors, our
  `PeerConnectionEventHandler`, an injected
  `webrtc::runtime::Runtime`, and an explicit UDP bind address
  (`{primary-local-IP}:0`, auto-detected).
- `ChatHandler` (in `src/main.rs`) forwards gathering-complete
  and channel events to the CLI over tokio channels, and spawns
  the data-channel event loop (`dc.poll()` → `OnOpen` /
  `OnMessage` / `OnClose`) via the webrtc runtime — callbacks run
  on webrtc's reactor threads, so they must not touch tokio's
  `spawn` or reqwest directly.
- The caller creates the channel before offering; the callee
  receives it in `on_data_channel` and hands it to the chat loop
  over a oneshot. Both sides then share one `run_chat` loop:
  stdin lines → `send_text`, received messages → stdout prefixed
  with the peer's `--name`.

### Configuration

Identical to `chat_firebase` (same defaults, same env overrides):

| Field | Default | Env override |
|---|---|---|
| `apiKey` | `AIzaSyCaRDiJya07vV-RVM_u_N_4q2wToAApJcM` | `FIREBASE_API_KEY` |
| `projectId` | `russ-8bb71` | `FIREBASE_PROJECT_ID` |
| `databaseId` | `(default)` | `FIREBASE_DATABASE_ID` (alias `FIRESTORE_DATABASE_ID`) |
| `authDomain` | `russ-8bb71.firebaseapp.com` | `FIREBASE_AUTH_DOMAIN` |
| `storageBucket` | `russ-8bb71.firebasestorage.app` | `FIREBASE_STORAGE_BUCKET` |
| `messagingSenderId` | `773172484876` | `FIREBASE_MESSAGING_SENDER_ID` |
| `appId` | `1:773172484876:web:43c6177745ed1d7a784729` | `FIREBASE_APP_ID` |

CLI flags `--project-id`, `--api-key`, `--database` win over env
vars, which win over defaults. `--id-token` / `$FIREBASE_ID_TOKEN`
attaches a Firebase ID token (`chat_firebase sign-in` mints one);
without it, calls are unauthenticated and depend on the deployed
rules allowing them. `webrtc_firebase show-config` prints the
resolved config (apiKey as `…last4`).

### Setup (Firebase console, once)

1. **Authentication → Sign-in method**: enable Email/password (and
   Anonymous if you want token-less-but-authenticated clients).
   Deferred to whenever you lock the rules down — see the security
   warning above; test-mode rules work with no token at all.
2. **Firestore → Rules**: deploy rules that require auth and pin
   the document shape, e.g.:

    ```javascript
    rules_version = '2';
    service cloud.firestore {
      match /databases/{database}/documents {
        match /webrtc_sessions/{sessionId} {
          allow read: if request.auth != null;
          allow create: if request.auth != null
            && request.resource.data.keys().hasOnly(
                 ['offer', 'answer', 'callerName', 'calleeName',
                  'state', 'createdAt', 'clientCreatedAt',
                  'gameName', 'expiresAt'])
            && request.resource.data.state == 'offered'
            && request.resource.data.offer is string
            && request.resource.data.offer.size() <= 20000;
          allow update: if request.auth != null
            && request.resource.data.diff(resource.data).affectedKeys()
                 .hasOnly(['answer', 'calleeName', 'state',
                           'updatedAt', 'clientUpdatedAt'])
            && request.resource.data.state == 'answered';
          allow delete: if false;
        }
        match /{document=**} { allow read, write: if false; }
      }
    }
    ```

    (Merge this into the same ruleset as `chat_firebase`'s `rooms`
    rules from its README; both tools share the one database.)
    Session documents are immutable offers/answers — nothing in
    the protocol needs updates beyond the single callee write, and
    nothing deletes them automatically (console cleanup, or a
    future TTL/delete command).

### Library use

The CLI is a thin shell over `src/lib.rs`'s `SignalingClient`
(config + the three Firestore calls). The WebRTC peer-connection
setup currently lives in `src/main.rs`; a library user wanting
just signalling gets:

```rust
use webrtc_firebase::{FirebaseConfig, SignalingClient};

let client = SignalingClient::new(FirebaseConfig::from_env(), None)?; // None = no ID token
client.create_session("demo", &offer_sdp_json, "Alice").await?;
// …or publish lobby metadata (game name + join-by TTL) with it:
client.create_session_with_metadata(
    "demo2", &offer_sdp_json, "Alice", "Brave Harbor", Some(std::time::Duration::from_secs(1800)),
).await?;
let session = client.get_session("demo").await?;        // Option<Session>
client.set_answer("demo", &answer_sdp_json, "Bob").await?;
// Discover open games: newest first, filter client-side.
let newest = client.list_sessions_newest_first(100).await?;
# Ok::<(), anyhow::Error>(())
```

## Commands reference

```sh
webrtc_firebase show-config
webrtc_firebase offer  --session demo --name Alice [--stun URL]... [--timeout-secs 120]
webrtc_firebase answer --session demo --name Bob   [--stun URL]... [--timeout-secs 120]
```

Global flags (before the subcommand): `--project-id`, `--api-key`,
`--database`, `--id-token` (`$FIREBASE_ID_TOKEN`).

Common failures:

| Error surfaced | Meaning |
|---|---|
| `session '…' already exists` | A document with that id exists — pick another `--session` (or delete it in the console) |
| `timed out … waiting for an answer/offer` | The other side never published; check the session id matches on both terminals |
| `PERMISSION_DENIED: …` | Rules deny unauthenticated access — pass `--id-token` (mint via `chat_firebase sign-in`) |
| `UNAUTHENTICATED: …` | ID token expired (~1 h) — refresh/sign in again |
| Channel never opens, ICE `failed` | NAT refused the pairing (see Limitations) — try both peers on the same LAN/VPN, or add a TURN server |

## Limitations / not implemented

- **No TURN relay.** STUN (Google's public server by default)
  learns each side's server-reflexive address and ICE can usually
  punch through cone NATs, but symmetric NAT / CGNAT on both sides
  needs a relay. Point `--stun` at your own STUN/TURN (a TURN URL
  with credentials needs config support — not wired up) or accept
  the same-LAN/VPN case. Compare `rust/p2p_chat`'s README for the
  no-server NAT discussion; here Firestore helps rendezvous but
  can't relay media.
- **Non-trickle only.** No per-candidate documents or
  `add_ice_candidate` calls; gathering must finish before the
  handshake moves, adding seconds. Trickle is future work.
- **Polling latency.** ~1 s poll interval sets the floor on
  handshake time after ICE; no Firestore realtime listener.
- **CLI only.** No GUI (unlike `chat_firebase_gui`/`p2p_chat_gui`
  egui front ends). Chat is line-based stdin/stdout text; binary
  messages aren't exposed.
- **Sessions are permanent.** No expiry, deletion, or reuse:
  a completed session document stays in Firestore until removed
  in the console, and its id can't be reused for a new handshake.
- **One channel, two peers.** Exactly one caller + one callee per
  session id; no multi-party/mesh, no renegotiation, no ICE
  restart.
- **Auth is token-only.** `--id-token` accepts an externally
  minted Firebase ID token; there is no built-in sign-in command
  (use `chat_firebase` to mint one) and no automatic refresh for
  long waits.

## References

- WebRTC data channels & signalling overview (MDN):
  <https://developer.mozilla.org/en-US/docs/WebRTC/Connectivity>
  · <https://developer.mozilla.org/en-US/docs/WebRTC/API/WebRTC_API/Protocols>
- webrtc-rs (pure-Rust WebRTC; the pattern this crate follows is
  its `data-channels-offer-answer` example):
  <https://github.com/webrtc-rs/webrtc> · docs:
  <https://docs.rs/webrtc>
- ICE / STUN / TURN (RFC 8445, RFC 8656):
  <https://datatracker.ietf.org/doc/html/rfc8445> ·
  <https://datatracker.ietf.org/doc/html/rfc8656>
- Firestore REST API — documents (create/get, `updateMask` patch):
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents>
  · `createDocument`:
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents/createDocument>
  · `patchDocument`:
  <https://firebase.google.com/docs/firestore/reference/rest/v1/projects.databases.documents/patchDocument>
- Firebase Auth ID tokens (mint one with the sibling CLI):
  <https://firebase.google.com/docs/auth/admin/verify-id-tokens>
- Sibling projects sharing this Firebase config:
  [`rust/chat_firebase`](../chat_firebase/README.MD) (chat over
  Firestore) ·
  [`rust/p2p_chat`](../../archive/rust/p2p_chat/README.MD) (serverless TCP chat —
  the no-signalling-server alternative to this one)
