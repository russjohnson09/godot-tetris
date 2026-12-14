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
  Red (bottom) moves first in this implementation, so the player at
  the bottom starts.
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
├── Cargo.toml          workspace (core + app)
├── core/               checkers_core — pure game logic, no dependencies
│   ├── src/game.rs       CheckersGame, Color, Piece, Square/Hop, MoveError/StepOutcome/Turn, mandatory-capture + maximal-turn enumeration, stepwise hops, undo
│   ├── src/ai.rs         best_turn — greedy one-ply AI (see below)
│   └── tests/game_tests.rs   23 integration tests over hand-built positions
└── app/                checkers_app — ggez 0.10 front-end (binary: checkers)
    ├── src/main.rs       app state machine (menu/playing/summary), menu name/session text fields + host/join actions, click-to-select/move input, paced AI turn playback
    ├── src/layout.rs     board geometry and hit testing
    ├── src/network.rs    WebRTC P2P host/join (Firestore signalling via rust/webrtc_firebase)
    ├── src/sound.rs      synthesized step/capture knocks (in-memory WAV via ggez audio)
    └── src/render.rs     board squares, men/kings, selection/destination highlights, menu and summary screens
```

Board coordinates are `(file, rank)` with files `0..8` left-to-right
and ranks `0..8` top-to-bottom as seen from Red's side (Red at the
bottom, ranks 5..8; Black at the top, ranks 0..3). Only dark squares
(`(file + rank) % 2 == 1`) ever hold pieces. Red advances toward
decreasing rank, Black toward increasing rank.

**Orientation:** those logical coordinates never change; *which
side is at the bottom of the window* is a presentation choice
(`layout::Orientation`). Local games and a networked host (Red)
see Red at the bottom. In multiplayer (networked) play as Black,
the board is rotated 180° so **Black is at the bottom** from your
side of the table — squares, pieces, highlights and clicks all
rotate together (`square_center_oriented` /
`hit_test_oriented` are exact inverses), while the core rules and
the `move <ff> <fr> <tf> <tr>` wire format stay in logical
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
| Toggle Red Human/AI | `1` (in the menu) |
| Toggle Black Human/AI | `2` (in the menu) |
| Type your name (for online play) | `N` in the menu (or click the "Your name" line), then type; `Enter` confirms, `Tab` switches field, `Backspace` deletes, `Esc` stops typing |
| Type the email for the Firebase login | `E` in the menu (or click the "Email" line), then type; `Enter` moves on to the password field, `Tab` switches field, `Backspace` deletes, `Esc` stops typing |
| Type the password for the Firebase login | `P` in the menu (or click the "Password" line), then type — shown only as `*`s; `Enter` signs in, `Tab` switches field, `Backspace` deletes, `Esc` stops typing |
| Sign in with email/password | `L` in the menu, or click the "[L] Sign in…" line — gets a Firebase ID token (on a background thread) that the next host/join uses for signalling; shows "Signed in as \<email\>" afterwards and clears the password field |
| Type the session to join | `S` in the menu (or click the "Session to join" line), then type the host's code; `Enter` joins, `Tab` switches field, `Backspace` deletes, `Esc` stops typing |
| Host an online game (you are Red) | `H` in the menu, or click the "[H] Host…" line — creates a `checkers_…` session, prints it, and shows it on the game screen |
| Join an online game (you are Black) | `J` in the menu, or click the "[J] Join…" line, once a session code is typed (with an empty field, `J` just focuses the session field) |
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
and `rust/chat_firebase` (see `app/src/network.rs`, adapted from the
`webrtc_firebase` CLI flow).

**From the app (no flags):** `cargo run --manifest-path
rust/Cargo.toml -p checkers_app` opens the main menu, which now
lists the online options alongside the local game: type your name
(`N`, or click the "Your name" line), then either press `H` (host:
a fresh `checkers_XXXXXX` session is generated, printed, and shown
on the game screen — give that code to the other player) or type
the host's session code (`S`, or click the "Session to join" line)
and press `J` — or `Enter` while typing the code — to join.
While a field is being typed into, printable keys go into the
field (the session field only accepts letters, digits, `_` and
`-`; the email field rejects whitespace), `Tab` switches fields
(name → email → password → session), `Backspace` deletes, `Esc`
stops typing without quitting, and `Enter` confirms (name), moves
email → password, signs in (password), or joins (session). The
menu rows are also clickable. A blank name field defaults to
`Red` when hosting and `Black` when joining, exactly like the CLI.

**Signing in (email/password):** the main page has `Email` and
`Password` fields plus a `[L] Sign in…` action. Signing in calls
Firebase Auth (`signInWithPassword`, via the `chat_firebase`
library — the same client `rust/chat_firebase/gui` uses) on a
background thread and stores the returned ID token, in memory
only, as the token the next host/join presents to Firestore for
signalling (replacing any `--id-token` value). On success the
login row shows "Signed in as \<email\>" and the password field
is cleared; the password is never displayed (only `*` per
character), logged, or written to disk, and closing the app
discards everything. Sign-in is **optional and additive**:
hosting/joining without it behaves exactly as before
(unauthenticated, wherever the project's Firestore rules allow
public access — see `rust/webrtc_firebase/README.MD`).

- The account must already exist (create it in the Firebase
  console, or with `chat_firebase sign-up`) and the
  **Email/password provider must be enabled** under
  Authentication → Sign-in method — see
  `rust/chat_firebase/README.MD` for the console steps and the
  error strings (`INVALID_LOGIN_CREDENTIALS`,
  `OPERATION_NOT_ALLOWED`, …), which the menu shows verbatim.
- ID tokens expire after about an hour (`expiresIn` ≈ 3600 s).
  That is ample for the ≤120 s handshake; if a later host/join
  fails with `PERMISSION_DENIED`/`UNAUTHENTICATED`, just sign in
  again. (There is no refresh-token rotation here — retyping the
  password is the rotation — unlike `chat_firebase_gui`, which
  auto-refreshes 15 minutes before expiry.)
- Hosting/joining while a sign-in is still in flight is refused
  with a "wait for sign-in" message, so a game never starts with
  the token half-swapped.
- CLI equivalent: `--email`/`$FIREBASE_EMAIL` and
  `--password`/`$FIREBASE_PASSWORD` (prefer the environment
  variables — a password on the command line is visible in
  process listings). With `--host`/`--join` they sign in before
  the handshake and a failed sign-in aborts with exit code 2
  (no silent fallback to an unauthenticated handshake);
  giving only one of the pair is likewise an error. Without
  `--host`/`--join` they merely pre-fill the menu fields.

**Or from the command line** (skips the menu, unchanged):

```bash
# Terminal 1 — host. Creates a unique session, prints it, plays Red:
cargo run --manifest-path rust/Cargo.toml -p checkers_app -- --host --name Alice

# Terminal 2 — joiner (prints session `checkers_XXXXXX`, plays Black):
cargo run --manifest-path rust/Cargo.toml -p checkers_app -- \
  --join checkers_XXXXXX --name Bob
```

Hosting/joining from the menu reuses the CLI's `--stun`,
`--timeout-secs` and `--id-token`/`$FIREBASE_ID_TOKEN` settings,
and a `--name`/`--join`/`--email`/`--password` value given on the
command line pre-fills the corresponding menu field. A menu
sign-in (above) replaces the ID token those settings carry; the
CLI sign-in token is used for a `--host`/`--join` launch.

- **Session names are prefixed `checkers_`** so they cannot collide
  with other board games sharing the `webrtc_sessions` signalling
  collection. `--join` also accepts a bare code (the prefix is added).
- Firestore holds only the SDP offer/answer handshake (non-trickle,
  polled, exactly like `webrtc_firebase`). **Once connected, every
  hop travels over the peer-to-peer data channel** as
  `move <ff> <fr> <tf> <tr>` — one message per hop, so multi-jumps
  replay hop-by-hop through `CheckersGame::make_step` on the far
  side, under the same mandatory-capture rules. An illegal/out-of-sync
  hop is rejected by the core and reported, not applied.
- The handshake runs on a background thread; the window opens
  immediately showing the session and "waiting for opponent…", then
  "connected to \<name\>". Clicks are accepted only on your colour's
  turn; AI playback, undo, restart and the menu are disabled in
  networked games (they would desync the boards) — `Esc`/`Q` quits.
- **Board orientation follows your colour:** the host (Red) sees
  Red at the bottom as usual; the joiner (Black) sees the board
  rotated 180° with Black at the bottom (see "Orientation" above).
- Useful flags: `--stun URL` (repeatable, default Google's public
  STUN), `--timeout-secs N` (default 120), `--id-token` /
  `$FIREBASE_ID_TOKEN` (if the project's Firestore rules are locked
  down; see `rust/webrtc_firebase/README.MD` for the security-rules
  status and the rules this collection needs), `--email` /
  `$FIREBASE_EMAIL` + `--password` / `$FIREBASE_PASSWORD` (sign in
  with email/password first — see "Signing in" above), `--name`.
- Limitations follow `webrtc_firebase`: STUN-only (no TURN relay for
  symmetric NAT/CGNAT pairs), non-trickle ICE, ~1 s polling latency
  during the handshake, sessions are permanent Firestore documents
  (delete in the console to clean up), no mid-game undo/restart.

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
let game = CheckersGame::from_board(board, Color::Red);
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
