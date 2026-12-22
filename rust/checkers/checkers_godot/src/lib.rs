//! `CheckersCore` Godot node: the headless logic/network half of
//! the Godot checkers front-end (English draughts).
//!
//! Presentation used to live here too (the node drew the menu,
//! board and pieces itself and synthesized knock sounds in
//! `sound.rs`). It now lives in `godot/checkers` as separate,
//! inspector-configurable scenes -- `scenes/board.tscn` +
//! `scenes/piece.tscn` (board squares and one scene per checker
//! piece), `scenes/start_menu.tscn`, `scenes/hud.tscn`,
//! `scenes/game_over.tscn`, `scenes/online_popup.tscn` (login /
//! hosted-games selection) and `scenes/sound_player.tscn` -- so
//! restyling a piece never touches Rust. `sound.rs` is gone:
//! this node only *emits events* (`step_applied`, `game_over`,
//! ...); the Godot sound player reacts to them.
//!
//! What stays in Rust is everything presentation-independent:
//! the `checkers_core` rules, paced greedy-AI playback, and the
//! `checkers_network` WebRTC/Firebase threads (sign-in/sign-up,
//! hosted-games list, host/join). GDScript drives it through the
//! `#[func]`s below (board queries, `click_square`, auth/host/
//! join) and reacts to the `#[signal]`s (`state_changed`,
//! `board_changed`, `step_applied`, `message_changed`,
//! `net_status_changed`, `auth_changed`, `games_list_changed`,
//! `rematch_changed`, `game_over`, plus the original
//! `open_online_popup` /
//! `network_game_started`). Coordinates exchanged with GDScript
//! are always logical `(file, rank)` squares (see
//! `checkers_core`); display flipping for a networked Black
//! player is a board-scene concern (`is_board_flipped`).

// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// (176 bytes) but is generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use godot::classes::{INode, Node};
use godot::prelude::*;

// Option A: on Android, lazily initialize `ndk-context` from inside
// the extension so the secure store's SharedPreferences backend
// works in a stock Godot export (which never initializes it).
// See src/android_context_init.rs.
#[cfg(target_os = "android")]
mod android_context_init;

use checkers_core::{CheckersGame, Color, Piece, StepOutcome, best_turn};
use checkers_network::{HostedGame, Network};

struct CheckersGodotExtension;

#[gdextension]
unsafe impl ExtensionLibrary for CheckersGodotExtension {}

/// Pause before each AI hop, so AI turns stay watchable (same as
/// the ggez app's `AI_HOP_DELAY`).
const AI_HOP_DELAY: f32 = 0.45;
/// Seconds a move message ("Red captured!") stays on screen.
const MESSAGE_DURATION: f32 = 2.5;
/// Minimum sign-up password length Firebase requires (mirrors the
/// ggez popup's `MIN_SIGNUP_PASSWORD_CHARS`).
const MIN_SIGNUP_PASSWORD_CHARS: usize = 6;
/// Board width/height in squares (`checkers_core::BOARD_SIZE`).
const BOARD_SIZE: usize = checkers_core::BOARD_SIZE;

/// OS-secure-store location of the saved Firebase session: the
/// service name both entries live under, and the entry names for
/// the long-lived refresh token and (non-secret context) the
/// signed-in email, so the popup/menu can show whose saved
/// session is being restored. Only these two values are ever
/// written to disk — never the password, never the ~1h ID token
/// (on startup the refresh token is exchanged for a fresh ID
/// token first). Storage goes through `secure_password_store_core`
/// (Windows Credential Manager / Android Keystore-encrypted
/// SharedPreferences / Linux keyutils), so a stolen app-private
/// file does not by itself yield the token. See
/// `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD`.
const SESSION_SERVICE: &str = "godot_checkers";
const REFRESH_TOKEN_ENTRY: &str = "firebase_refresh_token";
const SESSION_EMAIL_ENTRY: &str = "firebase_email";
/// Refresh the ID token in the background once it is within this
/// many seconds of expiring (mirrors `chat_firebase_gui`'s
/// 15-minutes-remaining rule), so a host/join/list started after
/// a long idle spell in the menu does not hit an expired token.
const TOKEN_REFRESH_MARGIN: Duration = Duration::from_secs(15 * 60);
/// Minimum gap between two background refresh attempts, so a
/// transient network failure retries with a pause instead of
/// hammering the Secure Token endpoint every frame.
const REFRESH_RETRY_THROTTLE: Duration = Duration::from_secs(30);
/// One completed sign-in/refresh, handed from the worker thread
/// to `poll_*`: ID token, refresh token (when the response
/// carried one — it may rotate, and the caller stores the new
/// one), the email to display, and the ID token's lifetime.
type SessionOutcome = (String, Option<String>, String, u64);

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayerType {
    Human,
    Ai,
}

impl PlayerType {
    fn as_str(self) -> &'static str {
        match self {
            PlayerType::Human => "human",
            PlayerType::Ai => "ai",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

impl AppState {
    fn as_str(self) -> &'static str {
        match self {
            AppState::StartMenu => "menu",
            AppState::Playing => "playing",
            AppState::GameOverSummary => "game_over",
        }
    }
}

/// Where a post-game rematch handshake over the *existing*
/// networked connection stands, from this side's point of view.
/// `Requested` means we offered and await the peer's answer;
/// `Incoming` means the peer offered and we have not answered yet.
/// Exchanged with GDScript as the lowercase strings below.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RematchStatus {
    None,
    Requested,
    Incoming,
}

impl RematchStatus {
    fn as_str(self) -> &'static str {
        match self {
            RematchStatus::None => "none",
            RematchStatus::Requested => "requested",
            RematchStatus::Incoming => "incoming",
        }
    }
}

/// Lowercase colour name exchanged with GDScript ("red"/"black").
fn color_name(color: Color) -> &'static str {
    match color {
        Color::Red => "red",
        Color::Black => "black",
    }
}

fn color_from_name(name: &str) -> Color {
    match name {
        "black" => Color::Black,
        _ => Color::Red,
    }
}

/// Numeric piece code for GDScript: 0 empty, 1 red man, 2 red
/// king, 3 black man, 4 black king.
fn piece_code(piece: Option<Piece>) -> i32 {
    match piece {
        None => 0,
        Some(Piece::Man(Color::Red)) => 1,
        Some(Piece::King(Color::Red)) => 2,
        Some(Piece::Man(Color::Black)) => 3,
        Some(Piece::King(Color::Black)) => 4,
    }
}

/// Short feedback line for a hop (mirrors the ggez app).
fn outcome_message(mover: Color, outcome: StepOutcome) -> Option<String> {
    if outcome.crowned {
        Some(format!("{} crowned a king!", mover.name()))
    } else if outcome.must_jump_again {
        Some(format!("{} captures — jump again!", mover.name()))
    } else if outcome.captured.is_some() {
        Some(format!("{} captured a piece!", mover.name()))
    } else {
        None
    }
}

fn effective_name(name: &str, fallback: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn effective_game_name(game_name: &str) -> String {
    let trimmed = game_name.trim();
    if trimmed.is_empty() {
        checkers_network::generate_game_name()
    } else {
        trimmed.to_string()
    }
}

/// Validate the online popup's auth form (mirrors the ggez
/// popup's `validate_auth`); the error text is shown verbatim.
fn validate_auth(email: &str, password: &str, confirm: &str, sign_up: bool) -> Result<(), String> {
    if email.trim().is_empty() {
        return Err("Type your email first.".to_string());
    }
    if password.is_empty() {
        return Err("Type your password first.".to_string());
    }
    if sign_up && password.chars().count() < MIN_SIGNUP_PASSWORD_CHARS {
        return Err(format!(
            "Sign-up password must be at least {MIN_SIGNUP_PASSWORD_CHARS} characters (Firebase requirement)."
        ));
    }
    if sign_up && password != confirm {
        return Err("The confirmation password does not match.".to_string());
    }
    Ok(())
}

#[derive(GodotClass)]
#[class(base = Node)]
pub struct CheckersCore {
    base: Base<Node>,
    game: CheckersGame,
    app_state: AppState,
    red_type: PlayerType,
    black_type: PlayerType,
    selected: Option<(usize, usize)>,
    /// The most recent hop actually applied (local click, AI hop
    /// or a move received from the peer), as `(from, to)` logical
    /// squares — the board scene highlights these two squares so
    /// the last move stays visible. Cleared when a game starts,
    /// (re)starts for a rematch, or is undone; each hop of a
    /// multi-jump replaces it, so it always names the latest hop.
    last_move: Option<((usize, usize), (usize, usize))>,
    message: Option<String>,
    message_timer: f32,
    ai_hops: VecDeque<((usize, usize), (usize, usize))>,
    ai_timer: f32,
    net: Option<Network>,
    net_status: Option<String>,
    /// True once the peer's data channel has opened
    /// (`__connected__`) and until it drops; rematch offers are
    /// only meaningful (and only enable-able in the UI) while set.
    peer_connected: bool,
    /// Rematch handshake state over the existing connection (see
    /// [`RematchStatus`]); reset on every new game/round.
    rematch_status: RematchStatus,
    // Online-popup state, driven by GDScript (online_popup.tscn)
    // through the #[func]s at the bottom of this file.
    popup_open: bool,
    id_token: Option<String>,
    /// Long-lived Firebase refresh token from the last successful
    /// sign-in/refresh; persisted in the OS secure store so the
    /// sign-in survives an app restart (see `SESSION_SERVICE`).
    /// Never logged or printed.
    refresh_token: Option<String>,
    /// When the current ID token expires (mint time + its
    /// `expiresIn`); `None` until the first sign-in/refresh.
    /// Across restarts this is meaningless — startup always
    /// refreshes first — so it is kept in memory only.
    token_expires_at: Option<Instant>,
    signed_in_email: Option<String>,
    signing_in: bool,
    popup_status: Option<String>,
    pending_auth_signup: bool,
    auth_rx: Option<std::sync::mpsc::Receiver<Result<SessionOutcome, String>>>,
    /// In-flight background refresh (startup restore or the
    /// 15-minutes-to-expiry renewal), sharing `signing_in` for UI
    /// disabling but polled separately from `auth_rx`.
    refresh_rx: Option<std::sync::mpsc::Receiver<Result<SessionOutcome, String>>>,
    /// Whether the in-flight `refresh_rx` request is the
    /// startup restore (for its status wording).
    pending_refresh_restore: bool,
    /// When the last background refresh attempt started, for the
    /// `REFRESH_RETRY_THROTTLE` retry pause.
    last_refresh_attempt: Option<Instant>,
    games_rx: Option<std::sync::mpsc::Receiver<Result<Vec<HostedGame>, String>>>,
    hosted_games: Vec<HostedGame>,
    games_version: i32,
    listing_games: bool,
    list_status: Option<String>,
}

#[godot_api]
impl INode for CheckersCore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            game: CheckersGame::new(),
            app_state: AppState::StartMenu,
            red_type: PlayerType::Human,
            black_type: PlayerType::Human,
            selected: None,
            last_move: None,
            message: None,
            message_timer: 0.0,
            ai_hops: VecDeque::new(),
            ai_timer: 0.0,
            net: None,
            net_status: None,
            peer_connected: false,
            rematch_status: RematchStatus::None,
            popup_open: false,
            id_token: None,
            refresh_token: None,
            token_expires_at: None,
            signed_in_email: None,
            signing_in: false,
            popup_status: None,
            pending_auth_signup: false,
            auth_rx: None,
            refresh_rx: None,
            pending_refresh_restore: false,
            last_refresh_attempt: None,
            games_rx: None,
            hosted_games: Vec::new(),
            games_version: 0,
            listing_games: false,
            list_status: None,
        }
    }

    fn ready(&mut self) {
        // No drawing or input handling here any more: the Godot
        // scenes own both. Process only drives AI pacing, the
        // message timer and the network/auth/games polling.
        self.base_mut().set_process(true);
        // On Android the secure store needs an initialized
        // ndk-context first; failure just means the saved session
        // (if any) cannot be restored on this launch — the core
        // crate surfaces that as a normal error, never a panic.
        #[cfg(target_os = "android")]
        if let Err(e) = android_context_init::ensure_android_context() {
            godot_print!("CheckersCore: ndk-context init failed: {e}");
        }
        // Reuse a sign-in saved by a previous run: exchange the
        // stored refresh token for a fresh ID token in the
        // background. No-op when nothing was ever saved (or the
        // secure store is unavailable on this platform).
        self.restore_saved_session();
        godot_print!("CheckersCore ready");
    }

    fn process(&mut self, delta: f64) {
        let dt = delta as f32;
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message_timer = 0.0;
                self.set_message(None);
            }
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(dt);
        }
        self.poll_network();
        self.poll_auth();
        self.poll_refresh();
        self.poll_games();
        self.check_token_expiry();
    }
}

impl CheckersCore {
    /// Emit a signal by name; argument Variants are built by the
    /// caller with `.to_variant()` (see the example extension).
    fn emit(&mut self, signal_name: &str, args: &[Variant]) {
        let name = StringName::from(signal_name);
        self.base_mut().emit_signal(&name, args);
    }

    fn emit_state_changed(&mut self) {
        let state = self.app_state.as_str().to_variant();
        self.emit("state_changed", &[state]);
    }

    fn emit_board_changed(&mut self) {
        self.emit("board_changed", &[]);
    }

    fn set_message(&mut self, message: Option<String>) {
        self.message = message;
        let text = self.message.clone().unwrap_or_default().to_variant();
        self.emit("message_changed", &[text]);
    }

    fn set_net_status(&mut self, status: Option<String>) {
        self.net_status = status;
        let text = self.net_status.clone().unwrap_or_default().to_variant();
        self.emit("net_status_changed", &[text]);
    }

    fn emit_auth_changed(&mut self) {
        let email = self
            .signed_in_email
            .clone()
            .unwrap_or_default()
            .to_variant();
        let signing_in = self.signing_in.to_variant();
        self.emit("auth_changed", &[email, signing_in]);
    }

    fn emit_games_list_changed(&mut self) {
        let listing = self.listing_games.to_variant();
        self.emit("games_list_changed", &[listing]);
    }

    fn set_rematch_status(&mut self, status: RematchStatus) {
        if self.rematch_status != status {
            self.rematch_status = status;
            let text = status.as_str().to_variant();
            self.emit("rematch_changed", &[text]);
        }
    }

    /// Whether a rematch can be offered/answered right now: a
    /// networked game, finished, with the peer still connected.
    fn rematch_available(&self) -> bool {
        self.net.is_some() && self.peer_connected && self.app_state == AppState::GameOverSummary
    }

    /// Queue one rematch-control string on the existing
    /// connection; `false` when there is no live channel to send
    /// it on (the caller then leaves its UI state unchanged).
    fn send_rematch(&self, message: checkers_network::RematchMessage) -> bool {
        match &self.net {
            Some(n) => {
                n.tx.send(checkers_network::format_rematch(message).to_string())
                    .is_ok()
            }
            None => false,
        }
    }

    /// Both sides agreed to a rematch: reset the board and play
    /// again *on the same connection* — `self.net` (and with it
    /// the session and each side's colour) is deliberately kept,
    /// unlike `start_local_game` which drops it. Red moves first,
    /// so the host (Red) opens every rematch round, exactly as in
    /// the first game.
    fn start_rematch_game(&mut self) {
        self.rematch_status = RematchStatus::None;
        self.start_game();
        self.set_net_status(Some(
            "Rematch started on the same connection — Red to move".to_string(),
        ));
        let text = RematchStatus::None.as_str().to_variant();
        self.emit("rematch_changed", &[text]);
    }

    /// One rematch-control message arrived from the peer. Only
    /// meaningful on the finished-game screen; anything arriving
    /// after a rematch already started (e.g. the two offers
    /// crossing in flight, each side having started from the
    /// other's `Request`) is ignored, so a round can never be
    /// reset twice.
    fn handle_rematch(&mut self, message: checkers_network::RematchMessage) {
        if self.net.is_none() || self.app_state != AppState::GameOverSummary {
            return;
        }
        use checkers_network::RematchMessage;
        match message {
            RematchMessage::Request => match self.rematch_status {
                RematchStatus::None => {
                    self.set_rematch_status(RematchStatus::Incoming);
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(Some("Opponent wants a rematch!".to_string()));
                }
                // We had already offered too: the offers crossed,
                // which is mutual agreement — start the rematch.
                RematchStatus::Requested => self.start_rematch_game(),
                RematchStatus::Incoming => {}
            },
            RematchMessage::Accept => {
                if self.rematch_status == RematchStatus::Requested {
                    self.start_rematch_game();
                }
            }
            RematchMessage::Decline => {
                if self.rematch_status == RematchStatus::Requested {
                    self.set_rematch_status(RematchStatus::None);
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(Some("Opponent declined the rematch".to_string()));
                }
            }
        }
    }

    fn quit(&mut self) {
        if let Some(mut tree) = self.base().get_tree() {
            tree.quit();
        }
    }

    fn red_is_ai(&self) -> bool {
        self.red_type == PlayerType::Ai
    }

    fn black_is_ai(&self) -> bool {
        self.black_type == PlayerType::Ai
    }

    fn board_is_flipped(&self) -> bool {
        matches!(&self.net, Some(n) if n.local_color == Color::Black)
    }

    fn is_local_turn(&self) -> bool {
        match &self.net {
            None => true,
            Some(n) => self.game.current_player == n.local_color,
        }
    }

    fn ai_to_move(&self) -> bool {
        self.net.is_none()
            && self.app_state == AppState::Playing
            && !self.game.is_game_over()
            && self.ai_hops.is_empty()
            && match self.game.current_player {
                Color::Red => self.red_is_ai(),
                Color::Black => self.black_is_ai(),
            }
    }

    /// Whether a GDScript board click may be applied right now.
    fn player_can_move(&self) -> bool {
        self.app_state == AppState::Playing
            && !self.popup_open
            && !self.game.is_game_over()
            && !self.ai_to_move()
            && self.is_local_turn()
            && self.ai_hops.is_empty()
    }

    fn start_game(&mut self) {
        self.game = CheckersGame::new();
        self.selected = None;
        self.last_move = None;
        self.message_timer = 0.0;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
        self.set_message(None);
        self.emit_state_changed();
        self.emit_board_changed();
    }

    fn go_to_menu(&mut self) {
        self.selected = None;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.popup_open = false;
        self.app_state = AppState::StartMenu;
        self.emit_state_changed();
        self.emit_board_changed();
    }

    fn toggle_red(&mut self) {
        self.red_type = match self.red_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    fn toggle_black(&mut self) {
        self.black_type = match self.black_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    /// Legal destinations for the selected piece as
    /// `(square, is_jump)` pairs (empty when nothing is selected).
    fn destinations(&self) -> Vec<((usize, usize), bool)> {
        let Some(selected) = self.selected else {
            return Vec::new();
        };
        self.game
            .legal_steps_from(selected)
            .into_iter()
            .map(|(to, captured)| (to, captured.is_some()))
            .collect()
    }

    /// One board click on a logical square. Returns `true` when
    /// the click completed a hop.
    fn try_click_square(&mut self, square: (usize, usize)) -> bool {
        if self.game.must_jump_again() {
            let from = self.selected.unwrap_or(square);
            let is_dest = self.destinations().iter().any(|(to, _)| *to == square);
            return is_dest && self.apply_step(from, square);
        }
        if let Some(selected) = self.selected
            && self.destinations().iter().any(|(to, _)| *to == square)
        {
            return self.apply_step(selected, square);
        }
        self.selected = if self.game.piece_at(square).is_some_and(|p| {
            p.color() == self.game.current_player && !self.game.legal_steps_from(square).is_empty()
        }) {
            Some(square)
        } else {
            None
        };
        self.emit_board_changed();
        false
    }

    fn apply_step(&mut self, from: (usize, usize), to: (usize, usize)) -> bool {
        let mover = self.game.current_player;
        let outcome = match self.game.make_step(from, to) {
            Ok(outcome) => outcome,
            Err(_) => return false,
        };
        self.report_step(mover, outcome);
        if let Some(n) = &self.net
            && mover == n.local_color
        {
            let _ = n.tx.send(checkers_network::format_move(from, to));
        }
        true
    }

    /// Publish one applied hop to GDScript: message, `step_applied`
    /// (the sound player's cue), `game_over` on a finish, and a
    /// final `board_changed` so every visual scene refreshes.
    fn report_step(&mut self, mover: Color, outcome: StepOutcome) {
        self.last_move = Some((outcome.from, outcome.to));
        self.set_message(outcome_message(mover, outcome));
        self.message_timer = if self.message.is_some() {
            MESSAGE_DURATION
        } else {
            0.0
        };
        self.selected = if outcome.must_jump_again {
            Some(outcome.to)
        } else {
            None
        };
        let captured = outcome.captured.unwrap_or((usize::MAX, usize::MAX));
        let captured_file = if outcome.captured.is_some() {
            captured.0 as i32
        } else {
            -1
        };
        let captured_rank = if outcome.captured.is_some() {
            captured.1 as i32
        } else {
            -1
        };
        let crowned = outcome.crowned.to_variant();
        let mover_name = color_name(mover).to_variant();
        self.emit(
            "step_applied",
            &[
                (outcome.from.0 as i32).to_variant(),
                (outcome.from.1 as i32).to_variant(),
                (outcome.to.0 as i32).to_variant(),
                (outcome.to.1 as i32).to_variant(),
                captured_file.to_variant(),
                captured_rank.to_variant(),
                crowned,
                mover_name,
            ],
        );
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
            let winner = self
                .game
                .winner()
                .map_or_else(String::new, |w| color_name(w).to_string())
                .to_variant();
            self.emit("game_over", &[winner]);
            self.emit_state_changed();
        }
        self.emit_board_changed();
    }

    fn queue_ai_turn(&mut self) {
        let Some(turn) = best_turn(&self.game, self.game.current_player) else {
            return;
        };
        self.ai_hops = turn.path.windows(2).map(|hop| (hop[0], hop[1])).collect();
        self.ai_timer = AI_HOP_DELAY;
    }

    fn update_ai(&mut self, dt: f32) {
        if self.ai_hops.is_empty() {
            if self.ai_to_move() {
                self.ai_timer += dt;
                if self.ai_timer >= AI_HOP_DELAY {
                    self.ai_timer = 0.0;
                    self.queue_ai_turn();
                }
            }
            return;
        }
        self.ai_timer += dt;
        if self.ai_timer >= AI_HOP_DELAY {
            self.ai_timer = 0.0;
            if let Some((from, to)) = self.ai_hops.pop_front() {
                self.apply_step(from, to);
            }
        }
    }

    fn undo(&mut self) -> bool {
        if self.net.is_some() || !self.game.undo() {
            return false;
        }
        self.selected = None;
        // Undo rewinds the position, so the undone hop is no
        // longer "the last move made" — clear the highlight
        // rather than pointing at a square pair that was taken
        // back.
        self.last_move = None;
        self.message_timer = 0.0;
        self.set_message(None);
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        if self.app_state == AppState::GameOverSummary {
            self.app_state = AppState::Playing;
            self.emit_state_changed();
        }
        self.emit_board_changed();
        true
    }

    fn poll_network(&mut self) {
        let texts: Vec<String> = match &self.net {
            None => return,
            Some(n) => {
                let mut v = Vec::new();
                loop {
                    match n.rx.try_recv() {
                        Ok(text) => v.push(text),
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            v.push("__disconnected__".to_string());
                            break;
                        }
                    }
                }
                v
            }
        };
        for text in texts {
            self.handle_network_text(&text);
        }
    }

    fn handle_network_text(&mut self, text: &str) {
        if let Some(peer) = text.strip_prefix("__connected__:") {
            self.peer_connected = true;
            self.set_net_status(Some(format!(
                "Connected to {peer} — {} to move",
                self.game.current_player.name()
            )));
            self.message_timer = MESSAGE_DURATION;
            self.set_message(Some(format!("Connected to {peer}!")));
        } else if text == "__disconnected__" {
            self.peer_connected = false;
            // A pending offer dies with the connection: the
            // game-over panel must not keep offering to rematch
            // against a peer that is gone.
            self.set_rematch_status(RematchStatus::None);
            self.set_net_status(Some("Opponent disconnected — [Esc] to quit".to_string()));
        } else if let Some(err) = text.strip_prefix("__error__:") {
            self.set_net_status(Some(format!("Connection error: {err}")));
        } else if let Some(rematch) = checkers_network::parse_rematch(text) {
            self.handle_rematch(rematch);
        } else if let Some((from, to)) = checkers_network::parse_move(text) {
            let mover = self.game.current_player;
            match self.game.make_step(from, to) {
                Ok(outcome) => self.report_step(mover, outcome),
                Err(_) => {
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(Some(
                        "Ignored an out-of-sync move from the opponent".to_string(),
                    ));
                }
            }
        }
    }

    fn enter_network_game(&mut self, net: Network) {
        let game = if net.game_name.trim().is_empty() {
            String::new()
        } else {
            format!(" ('{}')", net.game_name.trim())
        };
        let status = format!(
            "Session {}{game} — waiting for opponent… (you are {})",
            net.session,
            net.local_color.name()
        );
        self.net = Some(net);
        // Not connected until the channel actually opens (the
        // `__connected__` sentinel); a fresh session has no
        // rematch history either.
        self.peer_connected = false;
        self.rematch_status = RematchStatus::None;
        self.set_net_status(Some(status));
        self.popup_open = false;
        self.start_game();
        self.emit("network_game_started", &[]);
    }

    fn open_online_popup(&mut self) {
        self.emit("open_online_popup", &[]);
    }
}

impl CheckersCore {
    /// Write the current refresh token (+ email) to the OS
    /// secure store, replacing any previously saved session.
    /// Errors never contain token material (the store crate's
    /// contract); a failure here only means "don't survive a
    /// restart on this device", never a failed sign-in.
    fn persist_saved_session(&self) -> Result<(), String> {
        let Some(token) = &self.refresh_token else {
            return Ok(());
        };
        secure_password_store_core::store_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY, token)?;
        if let Some(email) = &self.signed_in_email
            && !email.trim().is_empty()
        {
            secure_password_store_core::store_password(
                SESSION_SERVICE,
                SESSION_EMAIL_ENTRY,
                email,
            )?;
        }
        Ok(())
    }

    /// Delete the saved session (sign-out, or a terminally
    /// invalid refresh token). Deleting when nothing is stored
    /// is not an error.
    fn delete_saved_session() {
        let _ = secure_password_store_core::delete_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY);
        let _ = secure_password_store_core::delete_password(SESSION_SERVICE, SESSION_EMAIL_ENTRY);
    }

    /// Load a previously saved `(refresh_token, email)` pair, if
    /// the secure store has one. Any store error (unsupported
    /// platform, missing Android context, locked keyring) reads
    /// as "nothing saved" — the user just signs in fresh.
    fn load_saved_session() -> Option<(String, Option<String>)> {
        let token = secure_password_store_core::load_password(SESSION_SERVICE, REFRESH_TOKEN_ENTRY)
            .ok()
            .flatten()
            .filter(|t| !t.trim().is_empty())?;
        let email = secure_password_store_core::load_password(SESSION_SERVICE, SESSION_EMAIL_ENTRY)
            .ok()
            .flatten()
            .filter(|e| !e.trim().is_empty());
        Some((token, email))
    }

    /// Adopt one freshly minted session (sign-in, sign-up,
    /// startup restore, background renewal): ID token, the
    /// (possibly rotated) refresh token, display email and new
    /// expiry replace the old ones, and the refresh token is
    /// persisted for the next launch. Returns the persistence
    /// result so callers can word their status line honestly;
    /// the in-memory session is adopted either way.
    fn adopt_session(
        &mut self,
        id_token: String,
        refresh_token: Option<String>,
        email: String,
        expires_in_secs: u64,
    ) -> Result<(), String> {
        self.id_token = Some(id_token);
        if let Some(token) = refresh_token.filter(|t| !t.trim().is_empty()) {
            self.refresh_token = Some(token);
        }
        if !email.trim().is_empty() {
            self.signed_in_email = Some(email);
        }
        self.token_expires_at = Some(Instant::now() + Duration::from_secs(expires_in_secs.max(1)));
        self.signing_in = false;
        self.persist_saved_session()
    }

    /// What `adopt_session`'s persistence outcome adds to a
    /// status line.
    fn persist_note(result: &Result<(), String>) -> &'static str {
        match result {
            Ok(()) => " — saved on this device for next launch",
            Err(_) => {
                " (could not save this session on this device; you will need to sign in again next launch)"
            }
        }
    }

    /// Start a background refresh-token exchange (startup
    /// restore or expiry renewal). `email_hint` is the address
    /// to display afterwards (the refresh response carries
    /// none). Returns `false` when another auth/refresh request
    /// is already in flight.
    fn start_session_refresh(
        &mut self,
        refresh_token: String,
        email_hint: String,
        is_restore: bool,
    ) -> bool {
        if self.refresh_rx.is_some() || self.auth_rx.is_some() {
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.refresh_rx = Some(rx);
        self.pending_refresh_restore = is_restore;
        self.last_refresh_attempt = Some(Instant::now());
        self.signing_in = true;
        self.emit_auth_changed();
        std::thread::spawn(move || {
            let mapped = checkers_network::refresh_with_token_blocking(&refresh_token)
                .map(|s| {
                    (
                        s.id_token,
                        s.refresh_token,
                        s.email.unwrap_or(email_hint.clone()),
                        s.expires_in_secs,
                    )
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Startup: if a previous run saved a refresh token, put it
    /// to work immediately (and show the saved email as "being
    /// restored" in the menu/popup via `signing_in`).
    fn restore_saved_session(&mut self) {
        let Some((token, email)) = Self::load_saved_session() else {
            return;
        };
        if let Some(email) = &email {
            self.signed_in_email = Some(email.clone());
        }
        self.refresh_token = Some(token.clone());
        let started = self.start_session_refresh(token, email.unwrap_or_default(), true);
        if !started {
            // Nothing can be in flight this early; keep the
            // loaded token either way — `check_token_expiry`
            // will retry it once the channel frees up.
            self.signing_in = false;
        }
    }

    /// Poll the background refresh. Success adopts (and
    /// re-persists) the rotated session; a *terminal* failure
    /// (revoked/expired refresh token) clears the in-memory and
    /// stored session; a transient failure keeps the stored
    /// token for the throttled retry in `check_token_expiry`.
    fn poll_refresh(&mut self) {
        let Some(rx) = self.refresh_rx.take() else {
            return;
        };
        let is_restore = self.pending_refresh_restore;
        match rx.try_recv() {
            Ok(Ok((id_token, refresh_token, email, expires_in_secs))) => {
                let persisted = self.adopt_session(id_token, refresh_token, email, expires_in_secs);
                let who = self.signed_in_email.clone().unwrap_or_default();
                self.popup_status = Some(format!(
                    "{} as {who} — token refreshed{}",
                    if is_restore {
                        "Restored saved sign-in"
                    } else {
                        "Session refreshed"
                    },
                    Self::persist_note(&persisted)
                ));
            }
            Ok(Err(error)) => {
                self.signing_in = false;
                if checkers_network::refresh_token_error_is_terminal(&error) {
                    self.id_token = None;
                    self.refresh_token = None;
                    self.signed_in_email = None;
                    self.token_expires_at = None;
                    Self::delete_saved_session();
                    self.popup_status = Some(format!(
                        "Saved sign-in is no longer valid ({error}) — please sign in again."
                    ));
                } else {
                    self.popup_status = Some(format!(
                        "Couldn't refresh the saved sign-in yet: {error} — will retry shortly, or sign in again."
                    ));
                }
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.refresh_rx = Some(rx);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.signing_in = false;
                self.popup_status = Some(
                    "Session refresh failed: the refresh thread ended without a result".to_string(),
                );
            }
        }
        self.emit_auth_changed();
    }

    /// ID token still comfortably valid? Having no ID token at
    /// all counts as "nothing to refresh" (callers may proceed
    /// signed-out where the Firestore rules allow it) — unless a
    /// refresh token *is* held (e.g. the startup restore hit a
    /// transient failure before any ID token was minted), in
    /// which case there is something to refresh and the throttled
    /// retry in `check_token_expiry` must keep running.
    fn id_token_usable(&self) -> bool {
        if self.id_token.is_none() {
            return self.refresh_token.is_none();
        }
        match self.token_expires_at {
            Some(expires) => expires > Instant::now() + TOKEN_REFRESH_MARGIN,
            None => true,
        }
    }

    /// Background renewal: once the ID token is within
    /// `TOKEN_REFRESH_MARGIN` of expiry (or past it), refresh it
    /// from the stored refresh token — throttled so failures
    /// retry at most every `REFRESH_RETRY_THROTTLE`. No-ops while
    /// signed out or while any auth request is in flight.
    fn check_token_expiry(&mut self) {
        if self.signing_in || self.refresh_rx.is_some() || self.auth_rx.is_some() {
            return;
        }
        if self.id_token_usable() {
            return;
        }
        if let Some(attempt) = self.last_refresh_attempt
            && attempt.elapsed() < REFRESH_RETRY_THROTTLE
        {
            return;
        }
        let Some(token) = self.refresh_token.clone() else {
            return;
        };
        let email = self.signed_in_email.clone().unwrap_or_default();
        // Failure to start only happens if a channel raced us;
        // the next frame retries (subject to the throttle above).
        let _ = self.start_session_refresh(token, email, false);
    }

    /// Gate a Firestore-bound action (host/join/list) on a usable
    /// token: proceed signed-in when the ID token is fresh,
    /// kick a background refresh and refuse (for now) when it is
    /// expiring and a refresh token exists, and proceed
    /// signed-out when there is no session at all (existing
    /// behaviour). `action` words the popup status.
    fn ensure_token_for_signalling(&mut self, action: &str) -> bool {
        if self.refresh_rx.is_some() || self.auth_rx.is_some() {
            self.popup_status = Some(format!(
                "Refreshing your sign-in… — try to {action} again in a moment."
            ));
            return false;
        }
        if self.id_token_usable() {
            return true;
        }
        if let Some(token) = self.refresh_token.clone() {
            let email = self.signed_in_email.clone().unwrap_or_default();
            let throttled = self
                .last_refresh_attempt
                .is_some_and(|at| at.elapsed() < REFRESH_RETRY_THROTTLE);
            if !throttled && self.start_session_refresh(token, email, false) {
                self.popup_status = Some(format!(
                    "Refreshing your sign-in… — try to {action} again in a moment."
                ));
                return false;
            }
        }
        // No refresh token to renew with (or throttled retry):
        // let the call go out with whatever token state exists;
        // Firestore will answer UNAUTHENTICATED if it is stale,
        // and the popup already told the user to sign in again.
        true
    }

    fn poll_auth(&mut self) {
        let Some(rx) = self.auth_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((id_token, refresh_token, who, expires_in_secs))) => {
                let signup = self.pending_auth_signup;
                let persisted =
                    self.adopt_session(id_token, refresh_token, who.clone(), expires_in_secs);
                self.popup_status = Some(format!(
                    "{} as {who} — token ready (expires in ~{} min){}; host or join now",
                    if signup { "Signed up" } else { "Signed in" },
                    expires_in_secs / 60,
                    Self::persist_note(&persisted)
                ));
            }
            Ok(Err(error)) => {
                let signup = self.pending_auth_signup;
                self.signing_in = false;
                self.popup_status = Some(format!(
                    "{} failed: {error}",
                    if signup { "Signed up" } else { "Signed in" }
                ));
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.auth_rx = Some(rx);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.signing_in = false;
                self.popup_status =
                    Some("Sign-in failed: the sign-in thread ended without a result".to_string());
            }
        }
        self.emit_auth_changed();
    }

    fn poll_games(&mut self) {
        let Some(rx) = self.games_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(games)) => {
                let empty = games.is_empty();
                self.hosted_games = games;
                self.games_version += 1;
                self.listing_games = false;
                self.list_status = if empty {
                    Some("No open games right now.".to_string())
                } else {
                    None
                };
            }
            Ok(Err(error)) => {
                self.listing_games = false;
                self.list_status = Some(format!("Could not list games: {error}"));
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.games_rx = Some(rx);
                return;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.listing_games = false;
                self.list_status =
                    Some("Listing failed: the fetch thread ended without a result".to_string());
            }
        }
        self.emit_games_list_changed();
    }
}

#[godot_api]
impl CheckersCore {
    /// GDScript signal: the start menu's online row / `O` key asked
    /// for the online popup to open.
    #[signal]
    fn open_online_popup();

    /// GDScript signal: a host/join succeeded and the networked
    /// game has started (hide the popup now).
    #[signal]
    fn network_game_started();

    /// GDScript signal: app state changed ("menu" / "playing" /
    /// "game_over"); emitted on start, menu return, undo out of
    /// game-over, and when a hop ends the game.
    #[signal]
    fn state_changed(state: GString);

    /// GDScript signal: pieces, selection or destinations changed;
    /// board/HUD scenes rebuild from the query funcs.
    #[signal]
    fn board_changed();

    /// GDScript signal: one hop was applied. `captured_*` are -1
    /// for a quiet step; `mover` is "red"/"black". The sound
    /// player scene keys its step/capture/crown sounds off this.
    #[signal]
    fn step_applied(
        from_file: i32,
        from_rank: i32,
        to_file: i32,
        to_rank: i32,
        captured_file: i32,
        captured_rank: i32,
        crowned: bool,
        mover: GString,
    );

    /// GDScript signal: the game finished; `winner` is
    /// "red"/"black", or "" for a draw.
    #[signal]
    fn game_over(winner: GString);

    /// GDScript signal: the transient feedback message changed
    /// ("" when it expired or was cleared).
    #[signal]
    fn message_changed(text: GString);

    /// GDScript signal: the network status line changed.
    #[signal]
    fn net_status_changed(text: GString);

    /// GDScript signal: sign-in finished/failed or started.
    #[signal]
    fn auth_changed(signed_in_email: GString, signing_in: bool);

    /// GDScript signal: hosted-games listing started or finished.
    #[signal]
    fn games_list_changed(listing: bool);

    /// GDScript signal: the rematch handshake state changed
    /// ("none" / "requested" / "incoming"); the game-over panel
    /// re-labels its Rematch/Decline buttons from it.
    #[signal]
    fn rematch_changed(status: GString);

    /// Tell the node the GDScript popup is open/closed, so board
    /// clicks stay out of the way while it is.
    #[func]
    fn set_popup_open(&mut self, open: bool) {
        self.popup_open = open;
    }

    #[func]
    fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    /// Ask for the online popup to open (emits `open_online_popup`).
    #[func]
    fn request_open_online_popup(&mut self) {
        self.open_online_popup();
    }

    /// Start a local (non-networked) game.
    #[func]
    fn start_local_game(&mut self) {
        self.net = None;
        self.peer_connected = false;
        self.set_rematch_status(RematchStatus::None);
        self.set_net_status(None);
        self.start_game();
    }

    /// Return to the start menu, ending any network session in
    /// the process. This is the game-over screen's Menu action:
    /// the game is finished, so dropping the connection (the
    /// peer sees a disconnect and any pending rematch offer
    /// dies with it) is safe — unlike leaving mid-game, which
    /// the HUD/board scenes still handle by quitting instead.
    /// Previously this was a no-op while `net` was live, so a
    /// networked game-over screen could never get back to the
    /// menu (its Menu button quit the app instead).
    /// Returns `true` if the app state transitioned to the menu,
    /// otherwise `false` so Godot callers can display an error.
    #[func]
    fn return_to_menu(&mut self) -> bool {
        self.net = None;
        self.peer_connected = false;
        self.set_rematch_status(RematchStatus::None);
        self.set_net_status(None);
        self.go_to_menu();
        matches!(self.app_state, AppState::StartMenu)
    }

    /// Quit the application (networked-game Esc / menu quit).
    #[func]
    fn quit_game(&mut self) {
        self.quit();
    }

    #[func]
    fn is_network_game(&self) -> bool {
        self.net.is_some()
    }

    #[func]
    fn get_net_status(&self) -> GString {
        self.net_status.clone().unwrap_or_default().into()
    }

    // -- Rematch over the existing connection --------------------

    /// Whether the game-over panel may offer/accept a rematch:
    /// networked, finished, peer still connected.
    #[func]
    fn is_rematch_available(&self) -> bool {
        self.rematch_available()
    }

    /// Rematch handshake state: "none", "requested" (we offered,
    /// waiting) or "incoming" (the peer offered, unanswered).
    #[func]
    fn get_rematch_status(&self) -> GString {
        self.rematch_status.as_str().into()
    }

    /// Offer a rematch on the existing connection — or, when the
    /// peer has already offered (`incoming`), accept theirs. On
    /// agreement both sides reset their board and play again
    /// without any new session/host/join; the side that accepts
    /// starts immediately and the side that offered starts when
    /// the accept arrives. Returns `false` when unavailable or
    /// already waiting on the peer.
    #[func]
    fn request_rematch(&mut self) -> bool {
        if !self.rematch_available() {
            return false;
        }
        use checkers_network::RematchMessage;
        match self.rematch_status {
            RematchStatus::Requested => false,
            RematchStatus::Incoming => {
                if self.send_rematch(RematchMessage::Accept) {
                    self.start_rematch_game();
                    true
                } else {
                    false
                }
            }
            RematchStatus::None => {
                if self.send_rematch(RematchMessage::Request) {
                    self.set_rematch_status(RematchStatus::Requested);
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Decline the peer's pending rematch offer. Returns `false`
    /// when no offer is incoming.
    #[func]
    fn decline_rematch(&mut self) -> bool {
        if !self.rematch_available() || self.rematch_status != RematchStatus::Incoming {
            return false;
        }
        if self.send_rematch(checkers_network::RematchMessage::Decline) {
            self.set_rematch_status(RematchStatus::None);
            true
        } else {
            false
        }
    }

    // -- Board queries for the Godot board/HUD scenes -----------

    /// Current app state: "menu", "playing" or "game_over".
    #[func]
    fn get_app_state(&self) -> GString {
        self.app_state.as_str().into()
    }

    /// Piece on a logical square as a code: 0 empty, 1 red man,
    /// 2 red king, 3 black man, 4 black king.
    #[func]
    fn get_piece_code(&self, file: i32, rank: i32) -> i32 {
        if !(0..BOARD_SIZE as i32).contains(&file) || !(0..BOARD_SIZE as i32).contains(&rank) {
            return 0;
        }
        piece_code(self.game.piece_at((file as usize, rank as usize)))
    }

    /// Colour to move: "red" or "black".
    #[func]
    fn get_current_color(&self) -> GString {
        color_name(self.game.current_player).into()
    }

    /// Local player's colour in a network game ("red"/"black"),
    /// or "" in a local game.
    #[func]
    fn get_local_color(&self) -> GString {
        match &self.net {
            Some(n) => color_name(n.local_color).into(),
            None => "".into(),
        }
    }

    /// True when the local player is Black and the board scene
    /// should draw from Black's side.
    #[func]
    fn is_board_flipped(&self) -> bool {
        self.board_is_flipped()
    }

    #[func]
    fn is_game_over(&self) -> bool {
        self.game.is_game_over()
    }

    /// Winner once the game is over ("red"/"black"); "" while
    /// playing or for a draw (tell those apart with `is_game_over`).
    #[func]
    fn get_winner(&self) -> GString {
        self.game
            .winner()
            .map_or_else(String::new, |w| color_name(w).to_string())
            .into()
    }

    #[func]
    fn must_jump_again(&self) -> bool {
        self.game.must_jump_again()
    }

    #[func]
    fn get_moves_made(&self) -> i32 {
        self.game.moves_made as i32
    }

    /// Pieces of `color` ("red"/"black"; anything else is red) on
    /// the board.
    #[func]
    fn get_piece_count(&self, color: GString) -> i32 {
        self.game.piece_count(color_from_name(&color.to_string())) as i32
    }

    /// Selected square's file, or -1 when nothing is selected.
    #[func]
    fn get_selected_file(&self) -> i32 {
        self.selected.map_or(-1, |(f, _)| f as i32)
    }

    /// Selected square's rank, or -1 when nothing is selected.
    #[func]
    fn get_selected_rank(&self) -> i32 {
        self.selected.map_or(-1, |(_, r)| r as i32)
    }

    /// Whether any hop has been applied in the current game (the
    /// board scene only highlights the last move when it has).
    #[func]
    fn has_last_move(&self) -> bool {
        self.last_move.is_some()
    }

    /// Last move's source file (logical), or -1 when none.
    #[func]
    fn get_last_move_from_file(&self) -> i32 {
        self.last_move.map_or(-1, |((f, _), _)| f as i32)
    }

    /// Last move's source rank (logical), or -1 when none.
    #[func]
    fn get_last_move_from_rank(&self) -> i32 {
        self.last_move.map_or(-1, |((_, r), _)| r as i32)
    }

    /// Last move's destination file (logical), or -1 when none.
    #[func]
    fn get_last_move_to_file(&self) -> i32 {
        self.last_move.map_or(-1, |(_, (f, _))| f as i32)
    }

    /// Last move's destination rank (logical), or -1 when none.
    #[func]
    fn get_last_move_to_rank(&self) -> i32 {
        self.last_move.map_or(-1, |(_, (_, r))| r as i32)
    }

    /// Number of legal destinations for the selected piece.
    #[func]
    fn get_destination_count(&self) -> i32 {
        self.destinations().len() as i32
    }

    /// Destination `index` for the selected piece as a Dictionary
    /// (`file`, `rank`, `is_jump`); empty when out of range.
    #[func]
    fn get_destination(&self, index: i32) -> Dictionary {
        let mut dict = Dictionary::new();
        if index >= 0
            && let Some((square, is_jump)) = self.destinations().get(index as usize)
        {
            dict.set("file", square.0 as i32);
            dict.set("rank", square.1 as i32);
            dict.set("is_jump", *is_jump);
        }
        dict
    }

    /// Whether a board click may move a piece right now (playing,
    /// local turn, no AI hop in flight, popup closed).
    #[func]
    fn can_player_move(&self) -> bool {
        self.player_can_move()
    }

    /// Whether the AI is to move/will move next in a local game.
    #[func]
    fn is_ai_to_move(&self) -> bool {
        self.ai_to_move()
    }

    /// Apply one board click on a logical square (select a piece
    /// or complete a hop). Returns `true` when a hop was applied.
    #[func]
    fn click_square(&mut self, file: i32, rank: i32) -> bool {
        if !self.player_can_move()
            || !(0..BOARD_SIZE as i32).contains(&file)
            || !(0..BOARD_SIZE as i32).contains(&rank)
        {
            return false;
        }
        self.try_click_square((file as usize, rank as usize))
    }

    /// Undo one hop in a local game; `false` when unavailable.
    #[func]
    fn undo_move(&mut self) -> bool {
        self.undo()
    }

    /// Transient feedback message ("" when none is showing).
    #[func]
    fn get_message(&self) -> GString {
        self.message.clone().unwrap_or_default().into()
    }

    // -- Start-menu player types --------------------------------

    #[func]
    fn get_red_type(&self) -> GString {
        self.red_type.as_str().into()
    }

    #[func]
    fn get_black_type(&self) -> GString {
        self.black_type.as_str().into()
    }

    #[func]
    fn toggle_red_player(&mut self) {
        self.toggle_red();
    }

    #[func]
    fn toggle_black_player(&mut self) {
        self.toggle_black();
    }

    // -- Online popup: auth, host/join, hosted-games list -------
    // (UI lives in scenes/online_popup.tscn; these funcs are the
    // Rust/network half it calls.)

    /// Sign in (or sign up, when `sign_up`) with the popup's
    /// credentials on a background thread. Validation mirrors the
    /// ggez popup's `validate_auth`. Returns `false` when the
    /// form is invalid or a request is already in flight; the
    /// reason is in [`Self::get_popup_status`].
    #[func]
    fn start_auth(
        &mut self,
        email: GString,
        password: GString,
        confirm: GString,
        sign_up: bool,
    ) -> bool {
        if self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some() {
            self.popup_status =
                Some("Please wait for the current sign-in/refresh to finish.".to_string());
            return false;
        }
        let email_str = email.to_string();
        let pw_str = password.to_string();
        let confirm_str = confirm.to_string();
        if let Err(error) = validate_auth(&email_str, &pw_str, &confirm_str, sign_up) {
            self.popup_status = Some(error);
            return false;
        }
        let trimmed_email = email_str.trim().to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.pending_auth_signup = sign_up;
        self.signing_in = true;
        self.popup_status = Some(format!(
            "{} as {trimmed_email}…",
            if sign_up { "Signing up" } else { "Signing in" }
        ));
        self.emit_auth_changed();
        std::thread::spawn(move || {
            let result = if sign_up {
                checkers_network::sign_up_with_email_blocking(&trimmed_email, &pw_str)
            } else {
                checkers_network::sign_in_with_email_blocking(&trimmed_email, &pw_str)
            };
            let mapped = result
                .map(|s| {
                    (
                        s.id_token,
                        s.refresh_token,
                        s.email.clone().unwrap_or_else(|| trimmed_email.clone()),
                        s.expires_in_secs,
                    )
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Sign in anonymously ("temp") on a background thread, so the
    /// game-select page can offer a one-tap Firebase session. Each
    /// call creates a fresh anonymous user; like `start_auth`, the
    /// result lands on the auth channel watched by `_process`, so
    /// the token is picked up and saved exactly like an email
    /// sign-in.
    #[func]
    fn start_anonymous_auth(&mut self) -> bool {
        if self.signing_in || self.auth_rx.is_some() || self.refresh_rx.is_some() {
            self.popup_status =
                Some("Please wait for the current sign-in/refresh to finish.".to_string());
            return false;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.pending_auth_signup = false;
        self.signing_in = true;
        self.popup_status = Some("Signing in temp…".to_string());
        self.emit_auth_changed();
        std::thread::spawn(move || {
            let result = checkers_network::sign_in_anonymously_blocking();
            let mapped = result
                .map(|s| {
                    (
                        s.id_token,
                        s.refresh_token,
                        s.email.clone().unwrap_or_default(),
                        s.expires_in_secs,
                    )
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(mapped);
        });
        true
    }

    /// Host a game as Red (30-minute hosted window, the shared
    /// `checkers_network::DEFAULT_TIMEOUT_SECS`). Blank names fall
    /// back exactly like the ggez popup. Returns whether the
    /// handshake thread started; the popup should close on `true`
    /// (signalled via `network_game_started`).
    #[func]
    fn start_host(&mut self, name: GString, game_name: GString) -> bool {
        if self.signing_in {
            self.popup_status = Some("Wait for sign-in to finish, then host.".to_string());
            return false;
        }
        if !self.ensure_token_for_signalling("host") {
            return false;
        }
        let who = effective_name(&name.to_string(), "Red");
        let published = effective_game_name(&game_name.to_string());
        match checkers_network::host_with_game_name(
            &who,
            Some(&published),
            &[],
            checkers_network::DEFAULT_TIMEOUT_SECS,
            self.id_token.clone(),
        ) {
            Ok(net) => {
                self.enter_network_game(net);
                true
            }
            Err(e) => {
                self.popup_status = Some(format!("Could not host a game: {e:#}"));
                false
            }
        }
    }

    /// Join the session in the popup's session field as Black.
    #[func]
    fn start_join(&mut self, name: GString, session: GString) -> bool {
        if self.signing_in {
            self.popup_status = Some("Wait for sign-in to finish, then join.".to_string());
            return false;
        }
        if !self.ensure_token_for_signalling("join") {
            return false;
        }
        let session_str = session.to_string();
        if session_str.trim().is_empty() {
            self.popup_status = Some("Type the host's session code first, then Join.".to_string());
            return false;
        }
        let who = effective_name(&name.to_string(), "Black");
        match checkers_network::join(
            session_str.trim(),
            &who,
            &[],
            checkers_network::DEFAULT_TIMEOUT_SECS,
            self.id_token.clone(),
        ) {
            Ok(net) => {
                self.enter_network_game(net);
                true
            }
            Err(e) => {
                self.popup_status = Some(format!("Could not join that session: {e:#}"));
                false
            }
        }
    }

    /// Refresh the hosted-games list on a background thread (no-op
    /// while a fetch is already running).
    #[func]
    fn refresh_hosted_games(&mut self) {
        if self.games_rx.is_some() {
            return;
        }
        if !self.ensure_token_for_signalling("refresh the list") {
            self.list_status =
                Some("Refreshing your sign-in… — try Refresh list again in a moment.".to_string());
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.games_rx = Some(rx);
        self.listing_games = true;
        self.list_status = None;
        self.emit_games_list_changed();
        let id_token = self.id_token.clone();
        std::thread::spawn(move || {
            let result =
                checkers_network::fetch_hosted_games(id_token).map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
        });
    }

    /// A fresh autogenerated "<Adjective> <Noun>" game name, for
    /// the popup's Random button / pre-fill.
    #[func]
    fn generate_game_name(&self) -> GString {
        checkers_network::generate_game_name().into()
    }

    #[func]
    fn get_popup_status(&self) -> GString {
        self.popup_status.clone().unwrap_or_default().into()
    }

    #[func]
    fn get_list_status(&self) -> GString {
        self.list_status.clone().unwrap_or_default().into()
    }

    #[func]
    fn is_signing_in(&self) -> bool {
        self.signing_in
    }

    #[func]
    fn is_listing_games(&self) -> bool {
        self.listing_games
    }

    #[func]
    fn get_signed_in_email(&self) -> GString {
        self.signed_in_email.clone().unwrap_or_default().into()
    }

    /// Sign out on this device: drop the in-memory session,
    /// cancel any in-flight sign-in/refresh (its result is
    /// discarded when the dropped receiver's sender fails), and
    /// delete the saved refresh token from the secure store so
    /// the next launch starts signed-out. Local only — Firebase
    /// refresh-token revocation server-side remains an Admin SDK
    /// action by the project owner (see
    /// `docs/CHECKERS_FIREBASE_STAY_LOGGED_IN.MD`).
    #[func]
    fn sign_out(&mut self) {
        self.id_token = None;
        self.refresh_token = None;
        self.signed_in_email = None;
        self.token_expires_at = None;
        self.last_refresh_attempt = None;
        self.auth_rx = None;
        self.refresh_rx = None;
        self.signing_in = false;
        Self::delete_saved_session();
        self.popup_status =
            Some("Signed out — the saved sign-in was removed from this device.".to_string());
        self.emit_auth_changed();
    }

    /// Bumped every time the hosted-games list is replaced, so
    /// GDScript knows when to rebuild its list rows.
    #[func]
    fn get_hosted_games_version(&self) -> i32 {
        self.games_version
    }

    #[func]
    fn get_hosted_game_count(&self) -> i32 {
        self.hosted_games.len() as i32
    }

    /// One hosted game as a Dictionary: `session`, `game_name`
    /// (display name), `host_name`, `created_at`. Empty when the
    /// index is out of range.
    #[func]
    fn get_hosted_game(&self, index: i32) -> Dictionary {
        let mut dict = Dictionary::new();
        if let Some(game) = self.hosted_games.get(index as usize) {
            dict.set("session", game.session.clone());
            dict.set("game_name", game.display_name().to_string());
            dict.set("host_name", game.host_name.clone());
            dict.set("created_at", game.created_at.clone());
        }
        dict
    }
}
