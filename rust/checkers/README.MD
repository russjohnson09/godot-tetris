# Checkers (English draughts)

A playable checkers game — the standard **English draughts** rules
on an 8x8 board — built as a small Rust workspace. The rules state
lives in a display-independent core crate (`checkers_core`); the
ggez app (`checkers_app`) only renders that state and translates
clicks/keys into core API calls. This mirrors the layout used by
`rust/mancala` and `rust/klondike` (`core` + `app`).

## Screenshot

![Checkers opening position](screenshots/checkers.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

Rules follow English draughts as described at
<https://en.wikipedia.org/wiki/English_draughts> (fetched via the
Wikipedia API while implementing; the rules notes are in
`core/src/lib.rs`):

- Twelve men per side on the dark squares of the three home ranks.
  Dark moves first (traditional English draughts), so the player at
  the top starts.
- A man steps one square diagonally **forward**; a king (crowned
  man) steps one square diagonally in any direction. A jump moves
  over a diagonally adjacent enemy piece onto the empty square
  beyond it, removing the jumped piece. Men jump forward only;
  kings jump in any direction; any piece may jump a king.
- **Jumping is mandatory**: if any capture exists, only captures
  are legal. After a jump, if the same piece can jump again it
  must continue the multi-jump (the player chooses the piece and
  the branch, but must complete the chosen sequence).
- A man reaching the far rank — by step or jump — is crowned and
  the turn **ends immediately**; it cannot jump back out as a king
  in the same turn.
- Win by capturing every enemy piece or leaving the opponent with
  no legal move.

## Layout

```
rust/checkers/
├── Cargo.toml          workspace (core + network + app + web)
├── core/               checkers_core — pure game logic, no dependencies
│   ├── src/game.rs       CheckersGame, Color, Piece, Square/Hop, MoveError/StepOutcome/Turn, mandatory-capture + maximal-turn enumeration, stepwise hops, undo
│   ├── src/ai.rs         best_turn — greedy one-ply AI (see below)
│   └── tests/game_tests.rs   23 integration tests over hand-built positions
├── network/            checkers_network — checkers layer over rust/p2p_transport: the
│                         `checkers_` session prefix / `checkers` channel label, the
│                         `move` envelope event (from/to square pairs in `data`),
│                         host=Light/joiner=Dark. The game-agnostic WebRTC/Firebase
│                         transport and the JSON envelope live in rust/p2p_transport
│                         (see docs/technical/online_play/).
├── web/                checkers_web — dependency-free extern "C" FFI wrapper over the core, built as a
│                         wasm32 cdylib for the static HTML front-end in html/ (local play only)
└── app/                checkers_app — ggez 0.10 front-end (binary: checkers)
    ├── src/main.rs       app state machine (menu/playing/summary), menu fields + popup host/join & sign-in/sign-up actions, click-to-select/move input, paced AI turn playback
    ├── src/egui_backend.rs  minimal egui backend for ggez 0.10 (painter ported from vendored ggegui, event-driven input)
    ├── src/online_popup.rs egui "Online play" popup window (name/session fields, discoverable open-games list newest first, sign-in/sign-up form, Host/Join buttons)
    ├── src/layout.rs     board geometry and hit testing
    ├── src/network.rs    re-export shim over checkers_network (keeps old crate::network paths)
    ├── src/sound.rs      synthesized step/capture knocks (in-memory WAV via ggez audio)
    └── src/render.rs     board squares, men/kings, selection/destination highlights, menu and summary screens
```

Board coordinates are `(file, rank)` with files `0..8` left-to-right
and ranks `0..8` top-to-bottom as seen from Light's side (Light at the
bottom, ranks 5..8; Dark at the top, ranks 0..3). Only dark squares
(`(file + rank) % 2 == 1`) ever hold pieces. Light advances toward
decreasing rank, Dark toward increasing rank.

**Orientation:** those logical coordinates never change; *which
side is at the bottom of the window* is a presentation choice
(`layout::Orientation`). Local games and a networked host (Light)
see Light at the bottom — except a local human-vs-AI game where
the human plays Dark: the board flips so the human is always at
the bottom. In multiplayer (networked) play as Dark,
the board is rotated 180° so **Dark is at the bottom** from your
side of the table — squares, pieces, highlights and clicks all
rotate together (`square_center_oriented` /
`hit_test_oriented` are exact inverses), while the core rules and
the `move` envelope event stay in logical
coordinates, so both peers still replay identical games. The
game-over board keeps your orientation too.

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml            # whole workspace (core + app)
cargo run --manifest-path rust/Cargo.toml -p checkers_app
cargo test --manifest-path rust/Cargo.toml -p checkers_core
```

No assets or fonts are required: the board and pieces are drawn
with ggez meshes and the built-in font (kings are marked with five
crown dots). Sound needs no audio files either: each step/capture
plays a short synthesized knock (generated in memory as WAV bytes
in `src/sound.rs` and played through ggez's built-in audio).

Headless smoke test on a machine without a display/audio device
(software Vulkan + dummy ALSA + virtual framebuffer):

```bash
ALSA_CONFIG_PATH=<asoundrc-with-null-pcm> \
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
xvfb-run -a cargo run --manifest-path rust/Cargo.toml -p checkers_app
```

## How to play

| Action | Input |
|--------|-------|
| Start a local game | `Enter` (in the menu), or click the "Press ENTER to start a local game" line |
| Toggle Light Human/AI | `1` (in the menu) |
| Toggle Dark Human/AI | `2` (in the menu) |
| Open the online-play popup | `O` in the menu, or click the "[O] Online play…" line — an egui window with your-name and session fields, the Firebase sign-in/sign-up form, and Host/Join buttons; `Esc` or its Close button dismisses it |
| Type in the popup | Click a field and type (the password fields are masked; name/email/session keep the old inline rules — whitespace-free email, session-code characters only); `Enter` moves name → game name → email → password, submits the form from the password field, or joins from the session field |
| Sign in / Sign up with email/password | In the popup, pick the **Sign in** or **Sign up** radio, fill Email (+ Password, and Confirm password when signing up), then click that button — gets a Firebase ID token (on a background thread) that the next host/join uses for signalling; shows "Signed in/up as \<email\>" afterwards and clears the password fields |
| Host an online game (you are Light) | In the popup, click **Host game** — creates a `checkers_…` session, prints it, and shows it on the game screen |
| Name your hosted game | The popup's game-name field is pre-filled with an autogenerated adjective + noun name (e.g. "Brave Harbor"); edit it freely or click **Random** for another. It is published with the offer, shown in other players' hosted-games lists, and on your game screen. Clearing it autogenerates a fresh name at host time; `--game-name` sets it from the CLI |
| Join an online game (you are Dark) | In the popup, type the host's session code and click **Join game** (with an empty field, Join just sets the popup's status line), or pick a game from the open-games list (below) |
| Browse open hosted games | Opening the popup fetches the list automatically; **Refresh list** re-fetches it. Click a row to select it (fills the session field), or its **Join** button to join it immediately. Rows are newest first and show the host's game/session name, host name and publish time |
| Move a piece | Click one of your pieces, then a highlighted square (gold dot = step, orange ring = jump) |
| New game (same settings) | `Space`, or `R` on the summary screen |
| Undo last hop | `U` |
| Back to menu | `Esc` / `Q`, or `M` on the summary screen |
| Quit | `Esc` / `Q` in the menu |

The selected piece is ringed in gold and its legal destinations are
marked. When a capture is available, only capturing pieces can be
selected and only jumps are highlighted (captures are mandatory).
After a jump that opens another jump with the same piece, that
piece stays selected — a "jump again!" message prompts the human to
continue the multi-jump with the same piece. Promoting a man shows
crown dots and reports "crowned a king!". The AI plays its whole
turn one hop at a time (about 0.45 s per hop) after a short pause,
so multi-jumps are easy to follow.

## Network play (WebRTC P2P)

Two processes can play one game over a direct WebRTC data channel,
signalled through the same Firestore project as `rust/webrtc_firebase`
and `rust/chat_firebase`. The transport itself is the shared
`rust/p2p_transport` crate (extracted from this crate's former
`network` module per `docs/technical/online_play/P2P_ONLINE_PLAY.MD`);
`checkers_network` adds only the checkers profile, wire codec and
colour assignment on top.

**From the app (no flags):** `cargo run --manifest-path
rust/Cargo.toml -p checkers_app` opens the main menu. Pressing
`O` (or clicking the "[O] Online play…" line) opens an **egui
popup window** over the menu (`app/src/online_popup.rs`, on the
egui backend in `app/src/egui_backend.rs`) holding everything
online play needs: your-name and session-to-join fields, the
Firebase account form, and Host/Join buttons. `Esc`, the popup's
Close button, or its window X dismisses it; while it is open it
owns the keyboard and mouse (typing `Q` in a field types a `q`,
it does not quit). Host creates a fresh `checkers_XXXXXX`
session, prints it, and shows it on the game screen — give that
code to the other player — and plays Light; Join plays Dark. A
blank name field defaults to `Light` when hosting and `Dark` when
joining, exactly like the CLI. The popup's fields keep the old
inline-typing rules, re-applied after every frame by
`MenuState::sanitize_fields`: session codes are letters/digits/
`_`/`-` only, emails have whitespace stripped, and every field
has the same length cap as before.

**Game names:** a hosted game carries a human-readable name
(published as the signalling document's `gameName` field) so the
list below can show "Brave Harbor" instead of an opaque code.
The popup's game-name field starts pre-filled with an
autogenerated adjective + noun name; edit it, or click
**Random** to re-roll. Hosting from the CLI autogenerates one
(`--host`), or publishes `--game-name <NAME>` when given — and
`--game-name` without `--host` pre-fills the popup field the
same way `--name`/`--join` pre-fill theirs. A host who clears
the field gets a fresh autogenerated name rather than an empty
one. The name is display-only: joining still uses the session
code, and games hosted by older builds (no `gameName`) show
their session code in the list.

**Browsing open hosted games:** opening the popup automatically
fetches the joinable games in the background (and **Refresh
list** re-fetches on demand, e.g. after signing in, since the
listing uses the current signalling token). The fetch is one
Firestore `runQuery` over `webrtc_sessions` ordered by
`createdAt` descending (`SignalingClient::list_sessions_newest_first`
in `rust/webrtc_firebase`), then filtered client-side to
checkers sessions that still await an answer and have not passed
their join-by deadline — so the list is always **newest first**.
Clicking a row selects that game (it fills the session field);
the row's **Join** button joins it straight away. Typing a code
by hand still works for games that are not listed (private
codes, or a host older than the newest-100 window the query
looks at). Note the privacy trade-off this implies: anyone the
Firestore rules allow to query the collection can discover open
games (and see their offers' IPs) — that is the point of a
discoverable lobby, but do not host under test-mode rules if you
wanted the session code to stay secret.

**Signing in / signing up (email/password):** the popup's
account section has a **Sign in**/**Sign up** choice, Email and
Password fields (plus a Confirm password field when signing
up), and the matching submit button. Signing in calls Firebase
Auth `signInWithPassword`; signing up calls `signUp` (creating
the account, then signing in as it) — both via the
`chat_firebase` library's `sign_in_with_email` /
`sign_up_with_email`, the same client `archive/rust/chat_firebase/gui`
uses — on a background thread, and stores the returned ID token,
in memory only, as the token the next host/join presents to
Firestore for signalling (replacing any `--id-token` value). On
success the menu line and the popup show "Signed in/up as
\<email\>" and the password fields are cleared; the password is
never displayed (only `*` per character in the masked fields),
logged, or written to disk, and closing the app discards
everything. Sign-up is validated before any network call:
password at least 6 characters (Firebase's minimum) and the
confirmation must match. Auth is **optional and additive**:
hosting/joining without it behaves exactly as before
(unauthenticated, wherever the project's Firestore rules allow
public access — see `rust/webrtc_firebase/README.MD`).

- A sign-in account must already exist (create it in the Firebase
  console, with `chat_firebase sign-up`, or with the popup's own
  **Sign up** mode) and the **Email/password provider must be
  enabled** under Authentication → Sign-in method — see
  `rust/chat_firebase/README.MD` for the console steps and the
  error strings (`INVALID_LOGIN_CREDENTIALS`,
  `OPERATION_NOT_ALLOWED`, `EMAIL_EXISTS`, …), which the popup
  shows verbatim as its status line.
- ID tokens expire after about an hour (`expiresIn` ≈ 3600 s).
  That is ample even for the default 30-minute hosted-game
  window (below); if a later host/join
  fails with `PERMISSION_DENIED`/`UNAUTHENTICATED`, just sign
  in/up again. (There is no refresh-token rotation here —
  retyping the password is the rotation — unlike
  `chat_firebase_gui`, which auto-refreshes 15 minutes before
  expiry.)
- Hosting/joining while a sign-in/sign-up is still in flight is
  refused with a "wait for sign-in" message, so a game never
  starts with the token half-swapped.
- CLI equivalent: `--email`/`$FIREBASE_EMAIL` and
  `--password`/`$FIREBASE_PASSWORD` (prefer the environment
  variables — a password on the command line is visible in
  process listings; the CLI only signs in, sign-up is
  popup-only). With `--host`/`--join` they sign in before the
  handshake and a failed sign-in aborts with exit code 2
  (no silent fallback to an unauthenticated handshake);
  giving only one of the pair is likewise an error. Without
  `--host`/`--join` they merely pre-fill the popup fields.

**Or from the command line** (skips the menu, unchanged):

```bash
# Terminal 1 — host. Creates a unique session, prints it, plays Light:
cargo run --manifest-path rust/Cargo.toml -p checkers_app -- --host --name Alice

# Terminal 2 — joiner (prints session `checkers_XXXXXX`, plays Dark):
cargo run --manifest-path rust/Cargo.toml -p checkers_app -- \
  --join checkers_XXXXXX --name Bob
```

Hosting/joining from the popup reuses the CLI's `--stun`,
`--timeout-secs` and `--id-token`/`$FIREBASE_ID_TOKEN` settings,
and a `--name`/`--join`/`--email`/`--password` value given on the
command line pre-fills the corresponding popup field. A popup
sign-in/sign-up (above) replaces the ID token those settings
carry; the CLI sign-in token is used for a `--host`/`--join`
launch.

- **Session names are prefixed `checkers_`** so they cannot collide
  with other board games sharing the `webrtc_sessions` signalling
  collection. `--join` also accepts a bare code (the prefix is added).
- **Hosted-game timeout defaults to 30 minutes**
  (`--timeout-secs`, default 1800): a host's offer stays published
  and listed as joinable for 30 minutes while waiting for a
  joiner — long enough to host from the popup and wait for a
  friend to show up (the previous 120 s default was far too
  short for discoverable hosting). The host publishes the
  matching `expiresAt` deadline (`createdAt + timeout`) in the
  signalling document, and hosted-games lists hide the game the
  moment it passes; documents without `expiresAt` (older hosts)
  age out under the same 30-minute fallback in the list. Passing
  `--timeout-secs N` moves both the host's wait and its published
  deadline together. (The generic `webrtc_firebase` CLI keeps its
  own 120 s default — this 30-minute default is checkers'.)
- Firestore holds only the SDP offer/answer handshake (non-trickle,
  polled, exactly like `webrtc_firebase`). **Once connected, every
  hop travels over the peer-to-peer data channel** as a `move`
  envelope event (`{v, event, game, from, data}` with `from`/`to`
  square pairs in `data`) — one message per hop, so multi-jumps
  replay hop-by-hop through `CheckersGame::make_step` on the far
  side, under the same mandatory-capture rules. An illegal/out-of-sync
  hop is rejected by the core and reported, not applied. Inbound
  parsing still accepts the legacy `move <ff> <fr> <tf> <tr>` text
  so an older peer keeps working.
- The handshake runs on a background thread; the window opens
  immediately showing the session and "waiting for opponent…", then
  "connected to \<name\>". Clicks are accepted only on your colour's
  turn; AI playback, undo, restart and the menu are disabled in
  networked games (they would desync the boards) — `Esc`/`Q` quits.
- **Board orientation follows your colour:** the host (Light) sees
  Light at the bottom as usual; the joiner (Dark) sees the board
  rotated 180° with Dark at the bottom (see "Orientation" above).
- Useful flags: `--stun URL` (repeatable, default Google's public
  STUN), `--timeout-secs N` (default 1800 = 30 minutes — see the
  hosted-game window note below), `--game-name NAME`
  (published game name for `--host`, popup pre-fill otherwise;
  autogenerated adjective + noun when omitted),
  `--id-token` / `$FIREBASE_ID_TOKEN` (if the project's Firestore
  rules are locked down; see `rust/webrtc_firebase/README.MD` for the security-rules
  status and the rules this collection needs), `--email` /
  `$FIREBASE_EMAIL` + `--password` / `$FIREBASE_PASSWORD` (sign in
  with email/password first — see "Signing in / signing up" above), `--name`.
- Limitations follow `webrtc_firebase`: STUN-only (no TURN relay for
  symmetric NAT/CGNAT pairs), non-trickle ICE, ~1 s polling latency
  during the handshake, sessions are permanent Firestore documents
  (delete in the console to clean up; the hosted-games list simply
  stops offering answered/expired ones), no mid-game undo/restart.
  The list looks at the newest 100 signalling documents, so a
  still-open older game can scroll out of it — join that one by
  its session code instead.

## Core API sketch

```rust
use checkers_core::{CheckersGame, Color, best_turn};

let mut game = CheckersGame::new();            // standard starting position
let turns = game.legal_turns();                // complete turns for the side to move
game.make_turn(&turns[0])?;                    // play one whole turn

// Front-ends that animate hops drive single steps instead:
let outcome = game.make_step((2, 5), (1, 4))?; // one diagonal step
if outcome.must_jump_again { /* same piece must jump again */ }

// Let the greedy AI choose a turn:
let turn = best_turn(&game, game.current_player);
let won = game.winner();                       // Some(color) / None (playing)
game.undo();                                   // exact prior position restored

// Replay a custom position (tests, puzzles, front-ends):
let game = CheckersGame::from_board(board, Color::Light);
```

Illegal hops (`make_step` on an opponent/light/empty square, a
non-capturing move while a capture exists, choosing another piece
mid-multi-jump, moving after the game ends) fail with a
`MoveError` and leave the game untouched; every successful hop
snapshots the state first, so `undo()` restores the exact prior
position — including mid-multi-jump state.

## AI

`checkers_core::best_turn` is a deliberately simple one-ply greedy
player — a baseline for watching a game play itself and for tests,
not a solver (the same spirit as the AI in `rust/othello` and
`rust/mancala`). It simulates every complete legal turn on a clone
of the game and scores the result from the mover's point of view:
material dominates (king = 3, man = 1), with advancement and
mobility terms. Because it chooses among *complete* turns from
`legal_turns`, it always finishes a multi-jump it starts. Returns
`None` when the player has no legal turn.
