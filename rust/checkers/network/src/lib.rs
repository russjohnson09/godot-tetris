//! WebRTC peer-to-peer play for checkers, signalling via Firestore.
//!
//! Shared by the ggez app in `../app` and the Godot extension in
//! `../checkers_godot` (both were formerly this module inside the
//! ggez app, `app/src/network.rs`).
//!
//! Adapted from `rust/webrtc_firebase/src/main.rs` (same non-trickle
//! offer/answer flow, same `SignalingClient`, same Firebase config).
//! Differences: sessions are prefixed `checkers_`, the data channel is
//! labelled `checkers`, and instead of stdin/stdout the handshake and
//! the move-forwarding loop run on a background thread with its own
//! tokio runtime, exchanging plain strings with the front-end's main
//! thread over `std::sync::mpsc` channels:
//!
//! - outgoing (game -> peer): `move <ff> <fr> <tf> <tr>` per hop
//!   (one message per hop, so every multi-jump hop crosses the wire
//!   as its own message and the far side replays it through
//!   `CheckersGame::make_step`);
//! - incoming (peer -> game): the same `move ...` strings, plus the
//!   sentinels `__connected__:<peer name>`, `__disconnected__` and
//!   `__error__:<message>`.
//!
//! Firestore (`webrtc_sessions/{sessionId}`) is only the rendezvous
//! database for the SDP handshake; once the data channel opens, all
//! move communication goes peer-to-peer and never touches Firestore.

use anyhow::{Context, Result, bail};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use webrtc::data_channel::{DataChannel, DataChannelEvent};
use webrtc::peer_connection::{
    MediaEngine, PeerConnection, PeerConnectionBuilder, PeerConnectionEventHandler,
    RTCConfigurationBuilder, RTCIceGatheringState, RTCIceServer, RTCSessionDescription, Registry,
    register_default_interceptors,
};
use webrtc::runtime::{Runtime, default_runtime};
use webrtc_firebase::{FirebaseConfig, SignalingClient, sanitize_session_id};

use checkers_core::Color;

pub const SESSION_PREFIX: &str = "checkers_";
const DATA_CHANNEL_LABEL: &str = "checkers";
const DEFAULT_STUN: &str = "stun:stun.l.google.com:19302";
const POLL_INTERVAL: Duration = Duration::from_secs(1);

/// Default handshake/host waiting window in seconds (`--timeout-secs`):
/// **30 minutes**. A hosted game's offer stays published — and
/// listed as joinable — for this long while the host waits for a
/// joiner to answer (a host started from the popup may simply be
/// waiting for a friend to wander over; 2 minutes, the previous
/// default, was far too short for that). The same value is the
/// TTL behind the published `expiresAt` deadline
/// (`createdAt + timeout`), so the host's own handshake timeout
/// and the moment the game disappears from hosted-games lists
/// coincide. The CLI, the popup's host/join paths and the list's
/// expiry fallback for documents without `expiresAt` all read
/// this one constant so they can never disagree. (30 minutes
/// also stays well inside the ~1 hour Firebase ID-token expiry.)
pub const DEFAULT_TIMEOUT_SECS: u64 = 30 * 60;

/// Sign in to Firebase Auth with email/password (blocking REST
/// call via `chat_firebase`, the same client `chat_firebase_gui`
/// uses). Returns the session whose `id_token` authorizes the
/// Firestore signalling calls. Callers run this on a background
/// thread (never on a UI/event thread, so a slow network cannot
/// freeze the window) — the ggez app's menu sign-in and the Godot
/// extension's popup both do exactly that. The Firebase
/// project/config comes from `chat_firebase`'s
/// `FirebaseConfig::from_env` — the same built-in defaults and
/// `FIREBASE_*` overrides as the signalling client's config in
/// `webrtc_firebase`, so both sides talk to the same project.
pub fn sign_in_with_email_blocking(
    email: &str,
    password: &str,
) -> Result<chat_firebase::AuthSession> {
    let mut client =
        chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())?;
    client.sign_in_with_email(email, password)
}

/// Sign up for a new Firebase Auth email/password account (and
/// sign in as it), via the same `chat_firebase` client as
/// [`sign_in_with_email_blocking`]. The returned session's ID
/// token is used for signalling exactly like a sign-in token.
pub fn sign_up_with_email_blocking(
    email: &str,
    password: &str,
) -> Result<chat_firebase::AuthSession> {
    let mut client =
        chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())?;
    client.sign_up_with_email(email, password)
}

/// Exchange a stored Firebase refresh token for a fresh ID token
/// (blocking; call on a background thread, like the sign-in
/// helpers). This is how a saved sign-in survives an app restart
/// and an expired ID token: the refresh token is long-lived, and
/// the returned session carries a fresh `id_token`, its expiry,
/// and the (possibly rotated) `refresh_token` the caller must
/// store in place of the old one. The Secure Token response has
/// no email field, so callers that need the address keep the one
/// they already know. See
/// `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD`.
pub fn refresh_with_token_blocking(refresh_token: &str) -> Result<chat_firebase::AuthSession> {
    let mut client =
        chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())?;
    client.refresh_session(refresh_token)
}

/// Sign in anonymously (Firebase "Anonymous" provider). Creates a
/// fresh anonymous user and returns an `AuthSession` with its
/// `id_token`, `refresh_token`, and expiry. The refresh token is
/// the only handle to the anonymous identity — store it if the
/// identity must survive restarts. Requires the Anonymous
/// provider to be enabled in the Firebase Console.
pub fn sign_in_anonymously_blocking() -> Result<chat_firebase::AuthSession> {
    let mut client =
        chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())?;
    client.sign_in_anonymously()
}

/// Whether a token-refresh failure is *terminal* for the stored
/// refresh token — Firebase will never mint tokens from it again,
/// so the saved copy must be deleted and the user asked to sign
/// in again. These are the Secure Token error codes documented
/// for the refresh exchange (`TOKEN_EXPIRED`,
/// `INVALID_REFRESH_TOKEN` — also what a password-reset-revoked
/// token surfaces as — `USER_DISABLED`, `USER_NOT_FOUND`,
/// `PROJECT_NUMBER_MISMATCH`). Anything else (network errors,
/// 5xx, timeouts) is treated as transient by callers: the stored
/// token is kept and the refresh retried later. The check is a
/// substring match on the error text because
/// `chat_firebase::google_error_message` renders failures as
/// `"<CODE>: <message>"`.
pub fn refresh_token_error_is_terminal(error: &str) -> bool {
    const TERMINAL_CODES: &[&str] = &[
        "TOKEN_EXPIRED",
        "INVALID_REFRESH_TOKEN",
        "USER_DISABLED",
        "USER_NOT_FOUND",
        "PROJECT_NUMBER_MISMATCH",
    ];
    TERMINAL_CODES.iter().any(|code| error.contains(code))
}

/// How many of the newest signalling documents the hosted-game
/// list looks at before filtering client-side (see
/// `webrtc_firebase::build_list_sessions_query_body` for why the
/// filter is not pushed into the query).
const HOSTED_GAMES_QUERY_LIMIT: i64 = 100;

/// One joinable hosted game, distilled from a signalling document
/// for display in the online-play popup's hosted-games list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostedGame {
    /// Full session id (`checkers_XXXXXX`) — what Join uses.
    pub session: String,
    /// The host's published game name; empty for hosts that did
    /// not publish one (older builds, hand-made sessions).
    pub game_name: String,
    /// The host's display name (`callerName`); may be empty.
    pub host_name: String,
    /// When the host published the offer (RFC 3339).
    pub created_at: String,
}

impl HostedGame {
    /// The name to show in the list: the host's game name when
    /// published, else the session code itself (always unique and
    /// copyable, so the row still identifies the game).
    pub fn display_name(&self) -> &str {
        if self.game_name.trim().is_empty() {
            &self.session
        } else {
            self.game_name.trim()
        }
    }
}

/// Distil raw signalling sessions into the joinable checkers
/// games: `checkers_`-prefixed ids only (the collection is shared
/// with other games/tools), still awaiting an answer (non-empty
/// offer, empty answer, `offered` state — a legacy empty state
/// counts as offered), and not past their join-by deadline (the
/// published `expiresAt`, or `createdAt + DEFAULT_TIMEOUT_SECS`
/// for documents without one). Sorted newest first.
pub fn hosted_games_from_sessions(
    sessions: &[webrtc_firebase::Session],
    now_rfc3339: &str,
) -> Vec<HostedGame> {
    let mut open: Vec<webrtc_firebase::Session> = sessions
        .iter()
        .filter(|s| s.session_id.starts_with(SESSION_PREFIX))
        .filter(|s| !s.offer.trim().is_empty())
        .filter(|s| s.answer.trim().is_empty())
        .filter(|s| s.state.trim().is_empty() || s.state == "offered")
        .filter(|s| {
            !webrtc_firebase::session_is_expired(
                s,
                now_rfc3339,
                Duration::from_secs(DEFAULT_TIMEOUT_SECS),
            )
        })
        .cloned()
        .collect();
    webrtc_firebase::sort_sessions_newest_first(&mut open);
    open.into_iter()
        .map(|s| HostedGame {
            session: s.session_id,
            game_name: s.game_name,
            host_name: s.caller_name,
            created_at: s.created_at,
        })
        .collect()
}

/// Fetch the currently joinable hosted checkers games (blocking;
/// call on a background thread, like the popup's sign-in). Queries
/// the newest signalling documents and filters them with
/// [`hosted_games_from_sessions`] against the current time.
pub fn fetch_hosted_games(id_token: Option<String>) -> Result<Vec<HostedGame>> {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("building tokio runtime for hosted-games list")?;
    let sessions = runtime.block_on(async {
        let client = SignalingClient::new(FirebaseConfig::from_env(), id_token)?;
        client
            .list_sessions_newest_first(HOSTED_GAMES_QUERY_LIMIT)
            .await
    })?;
    Ok(hosted_games_from_sessions(
        &sessions,
        &webrtc_firebase::now_rfc3339(),
    ))
}

/// The live network connection handed to the ggez app. `tx` sends
/// move strings to the background thread (which forwards them to the
/// peer); `rx` receives move strings/sentinels from the peer.
pub struct Network {
    pub session: String,
    /// Display name of the hosted game (hosts only; empty for a
    /// joiner, whose list row already showed the name it picked).
    pub game_name: String,
    /// Colour this process plays: the host is Red (moves first),
    /// the joiner is Black.
    pub local_color: Color,
    pub tx: std::sync::mpsc::Sender<String>,
    pub rx: std::sync::mpsc::Receiver<String>,
}

/// Normalise a user-supplied session name: accept either the full
/// `checkers_XXXXXX` printed by the host or a bare code (prefix is
/// added), then apply Firestore document-id sanitisation.
pub fn session_name(input: &str) -> Result<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        bail!("session name must not be empty");
    }
    let prefixed = if trimmed.starts_with(SESSION_PREFIX) {
        trimmed.to_string()
    } else {
        format!("{SESSION_PREFIX}{trimmed}")
    };
    sanitize_session_id(&prefixed)
}

/// Seed for the small LCGs below: wall-clock nanoseconds mixed
/// with the pid, so concurrent processes (and successive calls in
/// one process) draw different sequences.
fn random_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    nanos ^ ((std::process::id() as u64) << 32) ^ 0xa076_1d64_78bd_642f
}

/// Advance the LCG and yield its top bits (the well-mixed end).
fn next_random(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 59
}

/// A fresh unique host session name: `checkers_` + 6 unambiguous
/// characters from a small LCG seeded with the clock and pid (same
/// scheme as `webrtc_firebase`'s random session code; a collision
/// only means "session exists" on the host side, which fails loudly).
pub fn host_session_name() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut seed = random_seed();
    let code: String = (0..6)
        .map(|_| ALPHABET[(next_random(&mut seed) as usize) % ALPHABET.len()] as char)
        .collect();
    format!("{SESSION_PREFIX}{code}")
}

/// Adjectives for autogenerated hosted-game names
/// ([`generate_game_name`]): single Title-case words, safe for
/// the popup's game-name field rules (letters and spaces only).
pub const GAME_NAME_ADJECTIVES: &[&str] = &[
    "Amber", "Bold", "Brave", "Calm", "Cheerful", "Clever", "Crimson", "Emerald", "Gentle",
    "Golden", "Happy", "Hardy", "Ivory", "Lucky", "Merry", "Noble", "Patient", "Proud", "Quick",
    "Quiet", "Rapid", "Royal", "Rustic", "Silver", "Steady", "Sunny", "Swift", "Velvet",
];

/// Nouns for autogenerated hosted-game names: nature and
/// board-game flavour words, single Title-case words.
pub const GAME_NAME_NOUNS: &[&str] = &[
    "Badger", "Bishop", "Brook", "Castle", "Cliff", "Dune", "Ember", "Falcon", "Fern", "Grove",
    "Harbor", "Hazel", "Isle", "Jade", "King", "Knight", "Meadow", "Oak", "Pine", "Quarry", "Rook",
    "River", "Summit", "Thicket", "Vale", "Willow", "Wren", "Yarrow",
];

/// Pick an "<Adjective> <Noun>" game name from an explicit seed
/// (split out of [`generate_game_name`] so tests can drive it
/// deterministically): two LCG draws index the word lists.
pub fn game_name_from_seed(mut seed: u64) -> String {
    let adjective =
        GAME_NAME_ADJECTIVES[(next_random(&mut seed) as usize) % GAME_NAME_ADJECTIVES.len()];
    let noun = GAME_NAME_NOUNS[(next_random(&mut seed) as usize) % GAME_NAME_NOUNS.len()];
    format!("{adjective} {noun}")
}

/// A fresh autogenerated hosted-game name, e.g. "Brave Harbor":
/// friendly to read out, distinct enough to spot in the
/// hosted-games list, and always editable by the host before
/// publishing (the popup pre-fills it; `--game-name` overrides).
pub fn generate_game_name() -> String {
    game_name_from_seed(random_seed())
}

/// Wire format for one hop: `move <from-file> <from-rank> <to-file> <to-rank>`.
pub fn format_move(from: (usize, usize), to: (usize, usize)) -> String {
    format!("move {} {} {} {}", from.0, from.1, to.0, to.1)
}

/// One rematch-control message on the established data channel:
/// after a networked game ends, either peer may offer a rematch
/// (`Request`), the other side answers `Accept` or `Decline`, and
/// on agreement both sides simply reset their local board — the
/// WebRTC connection (and therefore the session) is reused as-is,
/// with no new handshake or session code. These are plain strings
/// on the same channel as the `move …` hops; front-ends that do
/// not know them (e.g. the ggez app) ignore them via
/// [`parse_move`] returning `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RematchMessage {
    /// "Play again on this connection?" (an offer).
    Request,
    /// "Yes" — the side that offered starts the new game on receipt.
    Accept,
    /// "No" — the offer lapses; both sides stay on the final board.
    Decline,
}

/// Wire text for a rematch offer.
pub const REMATCH_REQUEST_MESSAGE: &str = "rematch_request";
/// Wire text for accepting a rematch offer.
pub const REMATCH_ACCEPT_MESSAGE: &str = "rematch_accept";
/// Wire text for declining a rematch offer.
pub const REMATCH_DECLINE_MESSAGE: &str = "rematch_decline";

/// Wire format for a rematch-control message.
pub fn format_rematch(message: RematchMessage) -> &'static str {
    match message {
        RematchMessage::Request => REMATCH_REQUEST_MESSAGE,
        RematchMessage::Accept => REMATCH_ACCEPT_MESSAGE,
        RematchMessage::Decline => REMATCH_DECLINE_MESSAGE,
    }
}

/// Parse a wire-format rematch message; `None` for any other
/// message (moves and sentinels are handled by the caller first).
pub fn parse_rematch(text: &str) -> Option<RematchMessage> {
    match text.trim() {
        REMATCH_REQUEST_MESSAGE => Some(RematchMessage::Request),
        REMATCH_ACCEPT_MESSAGE => Some(RematchMessage::Accept),
        REMATCH_DECLINE_MESSAGE => Some(RematchMessage::Decline),
        _ => None,
    }
}

/// Parse a wire-format hop back into `(from, to)`; `None` for any
/// other message (sentinels are handled by the caller first).
pub fn parse_move(text: &str) -> Option<((usize, usize), (usize, usize))> {
    let mut parts = text.split_whitespace();
    if parts.next()? != "move" {
        return None;
    }
    let n = |p: &str| p.parse::<usize>().ok();
    Some((
        (n(parts.next()?)?, n(parts.next()?)?),
        (n(parts.next()?)?, n(parts.next()?)?),
    ))
}

fn stun_list(provided: &[String]) -> Vec<String> {
    if provided.is_empty() {
        vec![DEFAULT_STUN.to_string()]
    } else {
        provided.to_vec()
    }
}

/// Start hosting: generate the session name, spawn the background
/// thread that publishes the offer and waits for the answer.
/// Returns immediately; progress arrives on `rx`
/// (`__connected__:…` once the data channel opens, `__error__:…`
/// if the handshake fails/times out).
///
/// The published game name is the caller's choice — the popup's
/// pre-filled-but-editable field, or `--game-name`.
/// `None`/blank autogenerates an adjective + noun name
/// ([`generate_game_name`]); either way the name is stored in
/// the signalling document (`gameName`) so it shows up in other
/// players' hosted-games lists, and carried back on
/// [`Network::game_name`] for the host's own status line.
pub fn host_with_game_name(
    name: &str,
    game_name: Option<&str>,
    stun_servers: &[String],
    timeout_secs: u64,
    id_token: Option<String>,
) -> Result<Network> {
    let session = host_session_name();
    let game_name = match game_name {
        Some(given) if !given.trim().is_empty() => given.trim().to_string(),
        _ => generate_game_name(),
    };
    println!(
        "Hosting checkers session '{session}' ('{game_name}').\n\
         The other side can pick '{game_name}' in its hosted-games list, or run:\n\
         \x20   checkers --join {session} --name <their-name>"
    );
    Ok(spawn(
        Mode::Host { session, game_name },
        name.to_string(),
        stun_list(stun_servers),
        Duration::from_secs(timeout_secs),
        id_token,
        Color::Red,
    ))
}

/// Join a hosted session (full `checkers_…` name or bare code).
/// The joiner plays Black; Red (the host) moves first.
pub fn join(
    session_input: &str,
    name: &str,
    stun_servers: &[String],
    timeout_secs: u64,
    id_token: Option<String>,
) -> Result<Network> {
    let session = session_name(session_input)?;
    Ok(spawn(
        Mode::Join { session },
        name.to_string(),
        stun_list(stun_servers),
        Duration::from_secs(timeout_secs),
        id_token,
        Color::Black,
    ))
}

#[derive(Clone)]
enum Mode {
    Host { session: String, game_name: String },
    Join { session: String },
}

fn spawn(
    mode: Mode,
    name: String,
    stun_servers: Vec<String>,
    timeout: Duration,
    id_token: Option<String>,
    local_color: Color,
) -> Network {
    // `mode` already carries the session (and, for a host, the display
    // name); pull the copies the returned `Network` needs before `mode`
    // moves into the worker thread.
    let (session, game_name) = match &mode {
        Mode::Host { session, game_name } => (session.clone(), game_name.clone()),
        Mode::Join { session } => (session.clone(), String::new()),
    };
    let (out_tx, out_rx) = std::sync::mpsc::channel::<String>();
    let (in_tx, in_rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build();
        let runtime = match runtime {
            Ok(r) => r,
            Err(e) => {
                let _ = in_tx.send(format!("__error__:building tokio runtime: {e}"));
                return;
            }
        };
        let run_tx = in_tx.clone();
        if let Err(e) = runtime.block_on(async move {
            run(
                mode,
                &name,
                &stun_servers,
                timeout,
                id_token,
                out_rx,
                run_tx,
            )
            .await
        }) {
            let _ = in_tx.send(format!("__error__:{e:#}"));
        }
    });
    Network {
        session,
        game_name,
        local_color,
        tx: out_tx,
        rx: in_rx,
    }
}

/// Background-thread entry: run the handshake for `mode`, then pump
/// moves between the std channels and the data channel until either
/// side hangs up.
async fn run(
    mode: Mode,
    name: &str,
    stun_servers: &[String],
    timeout: Duration,
    id_token: Option<String>,
    out_rx: std::sync::mpsc::Receiver<String>,
    in_tx: std::sync::mpsc::Sender<String>,
) -> Result<()> {
    let client = SignalingClient::new(FirebaseConfig::from_env(), id_token)?;
    let (dc, mut parts, peer_name) = match &mode {
        Mode::Host { session, game_name } => {
            offer_flow(&client, session, name, game_name, stun_servers, timeout).await?
        }
        Mode::Join { session } => {
            answer_flow(&client, session, name, stun_servers, timeout).await?
        }
    };
    // Wait for the channel to open, then tell the game.
    match tokio::time::timeout(Duration::from_secs(30), parts.opened_rx).await {
        Ok(Ok(())) => {}
        Ok(Err(_)) => bail!("data channel closed before it opened"),
        Err(_) => bail!("timed out waiting for the data channel to open"),
    }
    let _ = in_tx.send(format!("__connected__:{peer_name}"));

    // Pump: outgoing std moves -> data channel; incoming data-channel
    // text -> std channel. Blocking std recv runs on its own thread
    // via spawn_blocking so the async loop is not stalled.
    let (fwd_tx, mut fwd_rx) = mpsc::channel::<String>(64);
    std::thread::spawn(move || {
        while let Ok(text) = out_rx.recv() {
            if fwd_tx.blocking_send(text).is_err() {
                break;
            }
        }
    });
    loop {
        tokio::select! {
            outgoing = fwd_rx.recv() => {
                match outgoing {
                    Some(text) => {
                        if let Err(e) = dc.send_text(&text).await {
                            let _ = in_tx.send(format!("__error__:send failed: {e}"));
                            break;
                        }
                    }
                    None => break, // game exited
                }
            }
            incoming = parts.msg_rx.recv() => {
                match incoming {
                    Some(text) => {
                        if in_tx.send(text).is_err() { break; }
                    }
                    None => {
                        let _ = in_tx.send("__disconnected__".to_string());
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

/// One-shot sender slot for handing the created data channel from the
/// `on_data_channel` callback to the pump (taken once).
type DcSenderSlot = Arc<Mutex<Option<oneshot::Sender<Arc<dyn DataChannel>>>>>;
/// One-shot sender slot for reporting the data channel opened (taken once).
type OpenSenderSlot = Arc<Mutex<Option<oneshot::Sender<()>>>>;

/// Event handler wiring a peer connection into the move pump.
/// Callbacks run on webrtc's reactor threads: forward plain values
/// over tokio channels, spawn the data-channel loop via the injected
/// webrtc `Runtime` (never `tokio::spawn`/reqwest from a callback).
struct MoveHandler {
    runtime: Arc<dyn Runtime>,
    gather_tx: mpsc::Sender<()>,
    dc_tx: DcSenderSlot,
    open_tx: OpenSenderSlot,
    msg_tx: mpsc::Sender<String>,
}

#[async_trait::async_trait]
impl PeerConnectionEventHandler for MoveHandler {
    async fn on_ice_gathering_state_change(&self, state: RTCIceGatheringState) {
        if state == RTCIceGatheringState::Complete {
            let _ = self.gather_tx.try_send(());
        }
    }

    async fn on_data_channel(&self, dc: Arc<dyn DataChannel>) {
        if let Ok(mut slot) = self.dc_tx.lock()
            && let Some(tx) = slot.take()
        {
            let _ = tx.send(dc.clone());
        }
        spawn_dc_loop(
            self.runtime.clone(),
            dc,
            self.msg_tx.clone(),
            self.open_tx.clone(),
        );
    }
}

/// Drive one data channel's events on the webrtc runtime: report
/// `OnOpen` once, forward every message's text, end on close.
fn spawn_dc_loop(
    runtime: Arc<dyn Runtime>,
    dc: Arc<dyn DataChannel>,
    msg_tx: mpsc::Sender<String>,
    open_tx: OpenSenderSlot,
) {
    runtime.spawn(Box::pin(async move {
        loop {
            match dc.poll().await {
                Some(DataChannelEvent::OnOpen) => {
                    if let Ok(mut slot) = open_tx.lock()
                        && let Some(tx) = slot.take()
                    {
                        let _ = tx.send(());
                    }
                }
                Some(DataChannelEvent::OnMessage(msg)) => {
                    let text = String::from_utf8_lossy(&msg.data).into_owned();
                    if msg_tx.send(text).await.is_err() {
                        break;
                    }
                }
                Some(DataChannelEvent::OnClose) | None => break,
                Some(_) => {}
            }
        }
    }));
}

fn local_ip() -> String {
    if let Ok(sock) = std::net::UdpSocket::bind("0.0.0.0:0")
        && sock.connect("8.8.8.8:80").is_ok()
        && let Ok(addr) = sock.local_addr()
    {
        return addr.ip().to_string();
    }
    "127.0.0.1".to_string()
}

struct Parts {
    handler: Arc<MoveHandler>,
    runtime: Arc<dyn Runtime>,
    gather_rx: mpsc::Receiver<()>,
    msg_rx: mpsc::Receiver<String>,
    opened_rx: oneshot::Receiver<()>,
    /// `Option` so the callee side can `take()` it without a partial
    /// move of the whole `Parts` (which is returned to the pump).
    dc_rx: Option<oneshot::Receiver<Arc<dyn DataChannel>>>,
}

fn parts() -> Result<Parts> {
    let runtime = default_runtime().context("webrtc runtime feature not enabled")?;
    let (gather_tx, gather_rx) = mpsc::channel::<()>(1);
    let (msg_tx, msg_rx) = mpsc::channel::<String>(64);
    let (open_tx, opened_rx) = oneshot::channel::<()>();
    let (dc_tx, dc_rx) = oneshot::channel::<Arc<dyn DataChannel>>();
    let handler = Arc::new(MoveHandler {
        runtime: runtime.clone(),
        gather_tx,
        dc_tx: Arc::new(Mutex::new(Some(dc_tx))),
        open_tx: Arc::new(Mutex::new(Some(open_tx))),
        msg_tx,
    });
    Ok(Parts {
        handler,
        runtime,
        gather_rx,
        msg_rx,
        opened_rx,
        dc_rx: Some(dc_rx),
    })
}

async fn build_peer_connection(
    stun_servers: &[String],
    handler: Arc<MoveHandler>,
    runtime: Arc<dyn Runtime>,
) -> Result<impl PeerConnection> {
    let mut media = MediaEngine::default();
    media.register_default_codecs()?;
    let registry = register_default_interceptors(Registry::new(), &mut media)?;
    let config = RTCConfigurationBuilder::new()
        .with_ice_servers(vec![RTCIceServer {
            urls: stun_servers.to_vec(),
            ..Default::default()
        }])
        .build();
    let bind_addr = format!("{}:0", local_ip());
    Ok(PeerConnectionBuilder::new()
        .with_configuration(config)
        .with_media_engine(media)
        .with_interceptor_registry(registry)
        .with_handler(handler)
        .with_runtime(runtime)
        .with_udp_addrs(vec![bind_addr])
        .build()
        .await?)
}

async fn gather_local_description(
    pc: &impl PeerConnection,
    gather_rx: &mut mpsc::Receiver<()>,
    timeout: Duration,
) -> Result<String> {
    tokio::time::timeout(timeout, gather_rx.recv())
        .await
        .context("timed out waiting for ICE gathering to complete")?;
    let desc = pc
        .local_description()
        .await
        .ok_or_else(|| anyhow::anyhow!("no local description after ICE gathering"))?;
    serde_json::to_string(&desc).context("serializing local SDP description")
}

/// Caller side (host): create the `checkers` channel, publish the
/// offer under the `checkers_…` session (with the game's display
/// name as lobby metadata, so hosted-games lists can show it),
/// wait for the answer.
async fn offer_flow(
    client: &SignalingClient,
    session: &str,
    name: &str,
    game_name: &str,
    stun_servers: &[String],
    timeout: Duration,
) -> Result<(Arc<dyn DataChannel>, Parts, String)> {
    let mut parts = parts()?;
    let pc =
        build_peer_connection(stun_servers, parts.handler.clone(), parts.runtime.clone()).await?;
    let dc = pc
        .create_data_channel(DATA_CHANNEL_LABEL, None)
        .await
        .context("creating data channel")?;
    spawn_dc_loop(
        parts.runtime.clone(),
        dc.clone(),
        parts.handler.msg_tx.clone(),
        parts.handler.open_tx.clone(),
    );
    let offer = pc.create_offer(None).await.context("creating offer")?;
    pc.set_local_description(offer)
        .await
        .context("setting local description (offer)")?;
    let offer_json = gather_local_description(&pc, &mut parts.gather_rx, timeout).await?;
    // Publish the join-by deadline alongside the offer: the same
    // timeout this host waits for its answer, so hosted-games
    // lists stop offering the game exactly when the host's own
    // handshake window closes.
    client
        .create_session_with_metadata(session, &offer_json, name, game_name, Some(timeout))
        .await?;
    println!(
        "Offer published; waiting up to {}s for the answer on '{session}'...",
        timeout.as_secs()
    );

    let deadline = tokio::time::Instant::now() + timeout;
    let peer_name = loop {
        match client.get_session(session).await {
            Ok(Some(s)) if !s.answer.trim().is_empty() => {
                let answer: RTCSessionDescription =
                    serde_json::from_str(&s.answer).context("parsing answer SDP from Firestore")?;
                pc.set_remote_description(answer)
                    .await
                    .context("setting remote description (answer)")?;
                break if s.callee_name.trim().is_empty() {
                    "peer".to_string()
                } else {
                    s.callee_name
                };
            }
            Ok(_) => {}
            Err(e) => eprintln!("(polling session: {e})"),
        }
        if tokio::time::Instant::now() >= deadline {
            bail!(
                "timed out after {}s waiting for an answer on session '{session}'",
                timeout.as_secs()
            );
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    };
    // Keep the peer connection alive inside the returned channel's
    // owner task: `pc` is leaked into the dc loop's runtime tasks.
    // (Dropping the handle here is the webrtc-rs example pattern:
    // the connection lives on its reactor threads/tasks.)
    std::mem::forget(pc);
    Ok((dc, parts, peer_name))
}

/// Callee side (joiner): poll for the offer, publish the answer.
async fn answer_flow(
    client: &SignalingClient,
    session: &str,
    name: &str,
    stun_servers: &[String],
    timeout: Duration,
) -> Result<(Arc<dyn DataChannel>, Parts, String)> {
    println!(
        "Waiting up to {}s for session '{session}' to appear in Firestore...",
        timeout.as_secs()
    );
    let deadline = tokio::time::Instant::now() + timeout;
    let (offer_json, peer_name) = loop {
        match client.get_session(session).await {
            Ok(Some(s)) if !s.offer.trim().is_empty() => {
                let caller = if s.caller_name.trim().is_empty() {
                    "peer".to_string()
                } else {
                    s.caller_name
                };
                break (s.offer, caller);
            }
            Ok(_) => {}
            Err(e) => eprintln!("(polling session: {e})"),
        }
        if tokio::time::Instant::now() >= deadline {
            bail!(
                "timed out after {}s waiting for an offer on session '{session}' (is the host running?)",
                timeout.as_secs()
            );
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    };

    let mut parts = parts()?;
    let pc =
        build_peer_connection(stun_servers, parts.handler.clone(), parts.runtime.clone()).await?;
    let offer: RTCSessionDescription =
        serde_json::from_str(&offer_json).context("parsing offer SDP from Firestore")?;
    pc.set_remote_description(offer)
        .await
        .context("setting remote description (offer)")?;
    let answer = pc.create_answer(None).await.context("creating answer")?;
    pc.set_local_description(answer)
        .await
        .context("setting local description (answer)")?;
    let answer_json = gather_local_description(&pc, &mut parts.gather_rx, timeout).await?;
    client.set_answer(session, &answer_json, name).await?;
    println!("Answer published. Waiting for the data channel to open...");

    let dc_rx = parts.dc_rx.take().context("dc_rx taken once")?;
    let dc = tokio::time::timeout(Duration::from_secs(30), dc_rx)
        .await
        .context("timed out waiting for the host's data channel")?
        .context("data channel hand-off closed unexpectedly")?;
    std::mem::forget(pc);
    Ok((dc, parts, peer_name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_name_prefixes_bare_codes_and_keeps_full_names() {
        assert_eq!(session_name("ABC123").unwrap(), "checkers_ABC123");
        assert_eq!(session_name("checkers_ABC123").unwrap(), "checkers_ABC123");
        assert_eq!(session_name("  checkers_x1 ").unwrap(), "checkers_x1");
        assert!(session_name("   ").is_err());
    }

    #[test]
    fn generated_game_names_are_adjective_noun_pairs_from_the_lists() {
        // Deterministic seeds across a spread of values: every
        // draw must be adjective + single space + noun, both from
        // the published lists (so the popup field rules — letters
        // and spaces — always accept it unedited).
        for seed in 0..200u64 {
            let name = game_name_from_seed(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let (adjective, noun) = name
                .split_once(' ')
                .unwrap_or_else(|| panic!("{name:?} has no space"));
            assert!(
                GAME_NAME_ADJECTIVES.contains(&adjective),
                "{adjective:?} in {name:?}"
            );
            assert!(GAME_NAME_NOUNS.contains(&noun), "{noun:?} in {name:?}");
            assert!(!noun.contains(' '), "{name:?} is not a pair");
        }
        // The clock/pid-seeded wrapper produces the same shape.
        let name = generate_game_name();
        let (adjective, noun) = name.split_once(' ').expect("a space");
        assert!(GAME_NAME_ADJECTIVES.contains(&adjective));
        assert!(GAME_NAME_NOUNS.contains(&noun));
    }

    #[test]
    fn default_timeout_is_thirty_minutes() {
        // The hosted-game window (CLI default, popup host/join,
        // published expiresAt TTL and the list's expiry fallback)
        // is 30 minutes by design — a host may wait a while for a
        // joiner to show up.
        assert_eq!(DEFAULT_TIMEOUT_SECS, 1800);
        assert_eq!(DEFAULT_TIMEOUT_SECS, 30 * 60);
    }

    #[test]
    fn host_names_are_prefixed_and_unique() {
        let a = host_session_name();
        let b = host_session_name();
        assert!(a.starts_with(SESSION_PREFIX), "{a}");
        assert_eq!(a.len(), SESSION_PREFIX.len() + 6);
        assert_ne!(a, b);
    }

    #[test]
    fn hosted_games_filter_to_open_checkers_sessions_newest_first() {
        let open = |id: &str, created: &str| webrtc_firebase::Session {
            session_id: id.to_string(),
            offer: "{\"sdp\":\"v=0\"}".to_string(),
            state: "offered".to_string(),
            created_at: created.to_string(),
            ..Default::default()
        };
        let mut older = open("checkers_OLD001", "2026-12-14T00:00:00.000000Z");
        older.caller_name = "Alice".to_string();
        older.game_name = "Brave Harbor".to_string();
        let mut answered = open("checkers_ANS001", "2026-12-14T00:10:00.000000Z");
        answered.answer = "{\"sdp\":\"v=1\"}".to_string();
        answered.state = "answered".to_string();
        let mut expired = open("checkers_EXP001", "2026-12-14T00:12:00.000000Z");
        // Published deadline already past at "now", despite the
        // fresh createdAt (the created+30 min fallback would keep it).
        expired.expires_at = "2026-12-14T00:12:30.000000Z".to_string();
        let mut other_game = open("chess_ABC123", "2026-12-14T00:12:15.000000Z");
        other_game.offer = "{\"sdp\":\"v=0\"}".to_string();
        let mut no_offer = open("checkers_NO0001", "2026-12-14T00:12:16.000000Z");
        no_offer.offer = String::new();
        // Legacy: empty state still counts as offered, and a
        // missing gameName falls back to the session code.
        let mut legacy = open("checkers_LEG001", "2026-12-14T00:01:00.000000Z");
        legacy.state = String::new();

        let sessions = vec![
            older.clone(),
            answered,
            expired,
            other_game,
            no_offer,
            legacy.clone(),
            open("checkers_NEW001", "2026-12-14T00:02:00.000000Z"),
        ];
        // "Now" is 00:13:00: 13 minutes after the oldest open
        // game — comfortably inside the 30-minute default window
        // (fallback expiries 00:30/00:31/00:32), but past the
        // expired game's published 00:12:30 deadline.
        let games = hosted_games_from_sessions(&sessions, "2026-12-14T00:13:00.000000Z");
        let ids: Vec<&str> = games.iter().map(|g| g.session.as_str()).collect();
        assert_eq!(
            ids,
            ["checkers_NEW001", "checkers_LEG001", "checkers_OLD001"]
        );
        // Game name/host ride along for the list row...
        assert_eq!(games[2].display_name(), "Brave Harbor");
        assert_eq!(games[2].host_name, "Alice");
        // ...and unnamed games display their session code.
        assert_eq!(games[0].display_name(), "checkers_NEW001");
        assert_eq!(games[1].display_name(), "checkers_LEG001");

        // Past every fallback deadline (the newest open game goes
        // at 00:32:00, created + 30 minutes) nothing stays listed.
        assert!(
            hosted_games_from_sessions(&sessions, "2026-12-14T00:33:00.000000Z").is_empty(),
            "past the default 30-minute window nothing should stay listed"
        );
    }

    #[test]
    fn rematch_wire_format_round_trips() {
        for message in [
            RematchMessage::Request,
            RematchMessage::Accept,
            RematchMessage::Decline,
        ] {
            assert_eq!(parse_rematch(format_rematch(message)), Some(message));
        }
        // Rematch texts are not moves (and vice versa), so a peer
        // running a front-end without rematch support simply
        // ignores them instead of misreading them as hops.
        assert_eq!(parse_move(REMATCH_REQUEST_MESSAGE), None);
        assert_eq!(parse_move(REMATCH_ACCEPT_MESSAGE), None);
        assert_eq!(parse_rematch("move 2 5 3 4"), None);
        assert_eq!(parse_rematch("__connected__:Bob"), None);
        assert_eq!(parse_rematch(""), None);
    }

    #[test]
    fn terminal_refresh_error_codes_are_recognised() {
        // google_error_message renders failures as "<CODE>: <msg>".
        for code in [
            "TOKEN_EXPIRED",
            "INVALID_REFRESH_TOKEN",
            "USER_DISABLED",
            "USER_NOT_FOUND",
            "PROJECT_NUMBER_MISMATCH",
        ] {
            let error = format!("{code}: the credential is no longer valid");
            assert!(refresh_token_error_is_terminal(&error), "{error}");
        }
        // Transient failures must NOT be classified terminal: the
        // stored refresh token stays valid and is retried later.
        for error in [
            "sending token refresh request: error sending request",
            "token refresh failed (500 Internal Server Error): backendError",
            "token refresh failed (429 Too Many Requests): RESOURCE_EXHAUSTED",
        ] {
            assert!(!refresh_token_error_is_terminal(error), "{error}");
        }
    }

    #[test]
    fn move_wire_format_round_trips() {
        assert_eq!(format_move((2, 5), (3, 4)), "move 2 5 3 4");
        assert_eq!(parse_move("move 2 5 3 4"), Some(((2, 5), (3, 4))));
        assert_eq!(parse_move("__connected__:Bob"), None);
        assert_eq!(parse_move("move a b c d"), None);
        assert_eq!(parse_move("move 1 2"), None);
    }
}
