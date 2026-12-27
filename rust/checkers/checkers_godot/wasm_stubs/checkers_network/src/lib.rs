//! Lightweight stand-in for `checkers_network`.
//!
//! The real crate drives the Rust `webrtc`/`rtc` stack plus tokio
//! threads and `chat_firebase`/`webrtc_firebase` REST clients — none
//! of which compile for `wasm32`, and all of which are heavy to
//! compile on small devices. This stub exposes the exact API surface
//! the checkers extensions use so they build unchanged for web
//! exports and for feature-stripped no-network builds: the pure
//! wire-protocol helpers (move/rematch formatting and parsing,
//! game-name generation) work identically, while anything that would
//! touch the network returns an error that the popup surfaces as its
//! status line. Online play on web is Phase 2+ work (browser WebRTC
//! via Godot's WebRTC classes or web-sys).

use std::sync::mpsc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Result, bail};

use checkers_core::Color;

pub const SESSION_PREFIX: &str = "checkers_";

/// Same value as `checkers_network::DEFAULT_TIMEOUT_SECS` so the
/// Godot node's call sites stay identical.
pub const DEFAULT_TIMEOUT_SECS: u64 = 30 * 60;

const UNAVAILABLE: &str =
    "online play is not compiled in (web builds or no-network builds without the network feature)";

/// One joinable hosted game — same fields/methods as the real
/// `checkers_network::HostedGame`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostedGame {
    /// Full session id (`checkers_XXXXXX`) — what Join uses.
    pub session: String,
    /// The host's published game name; empty for hosts that did
    /// not publish one.
    pub game_name: String,
    /// The host's display name (`callerName`); may be empty.
    pub host_name: String,
    /// When the host published the offer (RFC 3339).
    pub created_at: String,
}

impl HostedGame {
    /// The name to show in the list: the host's game name when
    /// published, else the session code itself.
    pub fn display_name(&self) -> &str {
        if self.game_name.trim().is_empty() {
            &self.session
        } else {
            self.game_name.trim()
        }
    }
}

/// The live network connection handed to the front-end — same
/// shape as the real `checkers_network::Network`. Never constructed
/// on wasm (host/join always fail), but the type must exist for the
/// node's `net: Option<Network>` field.
pub struct Network {
    pub session: String,
    /// Display name of the hosted game (hosts only).
    pub game_name: String,
    /// Colour this process plays: the host is Light, the joiner Dark.
    pub local_color: Color,
    /// This side's display name (what envelope messages stamp into
    /// `from`).
    pub local_name: String,
    pub tx: mpsc::Sender<String>,
    pub rx: mpsc::Receiver<String>,
}

/// Rematch-control messages — identical envelope events to the real
/// crate so a future web implementation interoperates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RematchMessage {
    Request,
    Accept,
    Decline,
}

pub const REMATCH_REQUEST_MESSAGE: &str = "rematch_request";
pub const REMATCH_ACCEPT_MESSAGE: &str = "rematch_accept";
pub const REMATCH_DECLINE_MESSAGE: &str = "rematch_decline";

/// Wire format for a rematch-control message — same JSON envelope
/// as `p2p_transport::Envelope` (`{"v":1,"event":…,"game":…,
/// "from":…,"data":{}}`); duplicated here because the stub cannot
/// depend on the transport crate (wasm).
fn envelope(event: &str, game: &str, sender: &str) -> String {
    serde_json::json!({
        "v": 1,
        "event": event,
        "game": game,
        "from": sender,
        "data": {},
    })
    .to_string()
}

/// Decode the event name out of an envelope, or `None` for
/// non-envelope text / a different schema version.
fn envelope_event(text: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(text.trim()).ok()?;
    if value.get("v")?.as_u64()? != 1 {
        return None;
    }
    value.get("event")?.as_str().map(str::to_string)
}

pub fn format_rematch(message: RematchMessage, game: &str, sender: &str) -> String {
    let event = match message {
        RematchMessage::Request => REMATCH_REQUEST_MESSAGE,
        RematchMessage::Accept => REMATCH_ACCEPT_MESSAGE,
        RematchMessage::Decline => REMATCH_DECLINE_MESSAGE,
    };
    envelope(event, game, sender)
}

pub fn parse_rematch(text: &str) -> Option<RematchMessage> {
    if let Some(event) = envelope_event(text) {
        return match event.as_str() {
            REMATCH_REQUEST_MESSAGE => Some(RematchMessage::Request),
            REMATCH_ACCEPT_MESSAGE => Some(RematchMessage::Accept),
            REMATCH_DECLINE_MESSAGE => Some(RematchMessage::Decline),
            _ => None,
        };
    }
    match text.trim() {
        REMATCH_REQUEST_MESSAGE => Some(RematchMessage::Request),
        REMATCH_ACCEPT_MESSAGE => Some(RematchMessage::Accept),
        REMATCH_DECLINE_MESSAGE => Some(RematchMessage::Decline),
        _ => None,
    }
}

/// Wire format for one hop: a `move` envelope whose `data` carries
/// `{"from": [f, r], "to": [f, r]}` — same shape as
/// `checkers_network::format_move`.
pub fn format_move(from: (usize, usize), to: (usize, usize), game: &str, sender: &str) -> String {
    serde_json::json!({
        "v": 1,
        "event": "move",
        "game": game,
        "from": sender,
        "data": {
            "from": [from.0, from.1],
            "to": [to.0, to.1],
        },
    })
    .to_string()
}

/// Parse a wire-format hop back into `(from, to)` — envelope or
/// legacy `move <ff> <fr> <tf> <tr>` text.
pub fn parse_move(text: &str) -> Option<((usize, usize), (usize, usize))> {
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text.trim()) {
        let is_move_envelope = value.get("v").and_then(|v| v.as_u64()) == Some(1)
            && value.get("event").and_then(|e| e.as_str()) == Some("move");
        if is_move_envelope {
            let square = |key: &str| -> Option<(usize, usize)> {
                let pair = value.get("data")?.get(key)?.as_array()?;
                let coord = |i: usize| usize::try_from(pair.get(i)?.as_u64()?).ok();
                Some((coord(0)?, coord(1)?))
            };
            return Some((square("from")?, square("to")?));
        }
    }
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

// -- Autogenerated hosted-game names (copied from checkers_network;
// keep in sync — the word lists are the user-visible naming scheme) --

fn random_seed() -> u64 {
    // std::process::id() does not exist on wasm32; clock nanos plus a
    // per-process atomic give the same "different each call" property.
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15);
    nanos
        ^ COUNTER.fetch_add(0x9e37_79b9_7f4a_7c15, std::sync::atomic::Ordering::Relaxed)
        ^ 0xa076_1d64_78bd_642f
}

fn next_random(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed >> 59
}

/// Adjectives for autogenerated hosted-game names.
pub const GAME_NAME_ADJECTIVES: &[&str] = &[
    "Amber", "Bold", "Brave", "Calm", "Cheerful", "Clever", "Crimson", "Emerald", "Gentle",
    "Golden", "Happy", "Hardy", "Ivory", "Lucky", "Merry", "Noble", "Patient", "Proud", "Quick",
    "Quiet", "Rapid", "Royal", "Rustic", "Silver", "Steady", "Sunny", "Swift", "Velvet",
];

/// Nouns for autogenerated hosted-game names.
pub const GAME_NAME_NOUNS: &[&str] = &[
    "Badger", "Bishop", "Brook", "Castle", "Cliff", "Dune", "Ember", "Falcon", "Fern", "Grove",
    "Harbor", "Hazel", "Isle", "Jade", "King", "Knight", "Meadow", "Oak", "Pine", "Quarry", "Rook",
    "River", "Summit", "Thicket", "Vale", "Willow", "Wren", "Yarrow",
];

/// Pick an "<Adjective> <Noun>" game name from an explicit seed.
pub fn game_name_from_seed(mut seed: u64) -> String {
    let adjective =
        GAME_NAME_ADJECTIVES[(next_random(&mut seed) as usize) % GAME_NAME_ADJECTIVES.len()];
    let noun = GAME_NAME_NOUNS[(next_random(&mut seed) as usize) % GAME_NAME_NOUNS.len()];
    format!("{adjective} {noun}")
}

/// A fresh autogenerated hosted-game name.
pub fn generate_game_name() -> String {
    game_name_from_seed(random_seed())
}

// -- Network entry points: unavailable on web for now --

/// Same signature as `checkers_network::host_with_game_name`.
#[allow(clippy::too_many_arguments)]
pub fn host_with_game_name(
    _name: &str,
    _game_name: Option<&str>,
    _stun_servers: &[String],
    _timeout_secs: u64,
    _id_token: Option<String>,
) -> Result<Network> {
    bail!("{UNAVAILABLE}")
}

/// Same signature as `checkers_network::join`.
#[allow(clippy::too_many_arguments)]
pub fn join(
    _session_input: &str,
    _name: &str,
    _stun_servers: &[String],
    _timeout_secs: u64,
    _id_token: Option<String>,
) -> Result<Network> {
    bail!("{UNAVAILABLE}")
}

/// Same signature as `checkers_network::fetch_hosted_games`.
pub fn fetch_hosted_games(_id_token: Option<String>) -> Result<Vec<HostedGame>> {
    bail!("{UNAVAILABLE}")
}

/// Same signature as `p2p_transport::set_wire_logger` (re-exported
/// by `checkers_network`). No-op here: there is no transport on wasm
/// to log from.
pub fn set_wire_logger(_log: impl Fn(&str) + Send + Sync + 'static) {}
