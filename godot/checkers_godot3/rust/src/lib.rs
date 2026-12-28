//! `CheckersCore` Godot 3 GDNative node: the headless logic/network
//! half of the Godot checkers front-end (English draughts) in
//! `godot/board_games`, ported from `rust/checkers/checkers_godot`
//! (the Godot 4 GDExtension) so the project can run on GLES2.
//!
//! Presentation lives in that project's Godot scenes — board
//! squares and piece scenes, start menu, HUD, game-over panel,
//! online popup and sound player — so restyling a piece never
//! touches Rust. This node only *emits events* (`step_applied`,
//! `game_over`, ...); the Godot sound player reacts to them.
//!
//! What stays in Rust is everything presentation-independent:
//! the `checkers_core` rules, paced greedy-AI playback, and the
//! `checkers_network` WebRTC/Firebase threads (hosted-games list,
//! host/join). Firebase *sign-in* itself is not here — it lives in
//! the shared `firebase_auth_godot3` extension (`FirebaseAuth`
//! node), which owns the session, secure-store persistence and
//! token refresh; GDScript fetches the ID token from it and hands
//! it to the host/join/list methods below as a plain string.
//! GDScript drives this node through the `#[method]`s below (board
//! queries, `click_square`, host/join/list) and reacts to the
//! signals (`state_changed`, `board_changed`, `step_applied`,
//! `message_changed`, `net_status_changed`, `games_list_changed`,
//! `rematch_changed`, `game_over`, plus `open_online_popup` /
//! `network_game_started`). Coordinates exchanged with GDScript
//! are always logical `(file, rank)` squares (see
//! `checkers_core`); display flipping for a networked Dark
//! player is a board-scene concern (`is_board_flipped`).

use std::collections::VecDeque;

use gdnative::prelude::*;

use checkers_core::{best_turn, CheckersGame, Color, Piece, StepOutcome};
// The real checkers_network drives the native-only WebRTC/Firebase
// stack (webrtc/tokio/rustls), which is heavy to compile on small
// devices and cannot compile for wasm32. When the `network` feature
// is off (NO_NETWORK=1 in board_games_godot3/build.sh) or on wasm,
// the lightweight `checkers_network_wasm` stub crate (same API,
// online play returns an error) is linked instead and aliased here
// so every `checkers_network::` path below is target-agnostic.
#[cfg(all(not(target_family = "wasm"), feature = "network"))]
use checkers_network::{HostedGame, Network};
#[cfg(any(target_family = "wasm", not(feature = "network")))]
use checkers_network_stub as checkers_network;
#[cfg(any(target_family = "wasm", not(feature = "network")))]
use checkers_network::{HostedGame, Network};

/// Pause before each AI hop, so AI turns stay watchable (same as
/// the ggez app's `AI_HOP_DELAY`).
const AI_HOP_DELAY: f32 = 0.45;
/// Seconds a move message ("Light captured!") stays on screen.
const MESSAGE_DURATION: f32 = 2.5;
/// Board width/height in squares (`checkers_core::BOARD_SIZE`).
const BOARD_SIZE: usize = checkers_core::BOARD_SIZE;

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

/// Lowercase colour name exchanged with GDScript ("light"/"dark").
fn color_name(color: Color) -> &'static str {
    match color {
        Color::Light => "light",
        Color::Dark => "dark",
    }
}

fn color_from_name(name: &str) -> Color {
    match name {
        "dark" => Color::Dark,
        _ => Color::Light,
    }
}

/// Numeric piece code for GDScript: 0 empty, 1 light man, 2 light
/// king, 3 dark man, 4 dark king.
fn piece_code(piece: Option<Piece>) -> i64 {
    match piece {
        None => 0,
        Some(Piece::Man(Color::Light)) => 1,
        Some(Piece::King(Color::Light)) => 2,
        Some(Piece::Man(Color::Dark)) => 3,
        Some(Piece::King(Color::Dark)) => 4,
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

/// An ID token handed in from GDScript (the FirebaseAuth node's
/// `prepare_for_signalling`/`get_id_token`) as the `Option` the
/// `checkers_network` host/join/list calls take: "" means
/// signed-out.
fn optional_token(token: String) -> Option<String> {
    if token.trim().is_empty() {
        None
    } else {
        Some(token)
    }
}

#[derive(NativeClass)]
#[inherit(Node)]
#[register_with(Self::register_signals)]
pub struct CheckersCore {
    game: CheckersGame,
    app_state: AppState,
    light_type: PlayerType,
    dark_type: PlayerType,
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
    // through the #[method]s at the bottom of this file. Firebase
    // sign-in/session/token-refresh is *not* here: it lives in the
    // shared FirebaseAuth extension node, and GDScript passes the
    // current ID token into start_host/start_join/
    // refresh_hosted_games as a plain string.
    popup_open: bool,
    popup_status: Option<String>,
    games_rx: Option<std::sync::mpsc::Receiver<Result<Vec<HostedGame>, String>>>,
    hosted_games: Vec<HostedGame>,
    games_version: i64,
    listing_games: bool,
    list_status: Option<String>,
}

impl CheckersCore {
    fn emit_state_changed(&mut self, owner: &Node) {
        owner.emit_signal("state_changed", &[Variant::new(self.app_state.as_str())]);
    }

    fn emit_board_changed(&mut self, owner: &Node) {
        owner.emit_signal("board_changed", &[]);
    }

    fn set_message(&mut self, owner: &Node, message: Option<String>) {
        self.message = message;
        let text = self.message.clone().unwrap_or_default();
        owner.emit_signal("message_changed", &[Variant::new(text)]);
    }

    fn set_net_status(&mut self, owner: &Node, status: Option<String>) {
        self.net_status = status;
        let text = self.net_status.clone().unwrap_or_default();
        owner.emit_signal("net_status_changed", &[Variant::new(text)]);
    }

    fn emit_games_list_changed(&mut self, owner: &Node) {
        owner.emit_signal("games_list_changed", &[Variant::new(self.listing_games)]);
    }

    fn set_rematch_status(&mut self, owner: &Node, status: RematchStatus) {
        if self.rematch_status != status {
            self.rematch_status = status;
            owner.emit_signal("rematch_changed", &[Variant::new(status.as_str())]);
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
            Some(n) => n
                .tx
                .send(checkers_network::format_rematch(
                    message,
                    &n.session,
                    &n.local_name,
                ))
                .is_ok(),
            None => false,
        }
    }

    /// Both sides agreed to a rematch: reset the board and play
    /// again *on the same connection* — `self.net` (and with it
    /// the session and each side's colour) is deliberately kept,
    /// unlike `start_local_game` which drops it. Dark moves first,
    /// so the joiner (Dark) opens every rematch round, exactly as
    /// in the first game.
    fn start_rematch_game(&mut self, owner: &Node) {
        self.rematch_status = RematchStatus::None;
        self.start_game(owner);
        self.set_net_status(
            owner,
            Some("Rematch started on the same connection — Dark to move".to_string()),
        );
        owner.emit_signal("rematch_changed", &[Variant::new(RematchStatus::None.as_str())]);
    }

    /// One rematch-control message arrived from the peer. Only
    /// meaningful on the finished-game screen; anything arriving
    /// after a rematch already started (e.g. the two offers
    /// crossing in flight, each side having started from the
    /// other's `Request`) is ignored, so a round can never be
    /// reset twice.
    fn handle_rematch(&mut self, owner: &Node, message: checkers_network::RematchMessage) {
        if self.net.is_none() || self.app_state != AppState::GameOverSummary {
            return;
        }
        use checkers_network::RematchMessage;
        match message {
            RematchMessage::Request => match self.rematch_status {
                RematchStatus::None => {
                    self.set_rematch_status(owner, RematchStatus::Incoming);
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(owner, Some("Opponent wants a rematch!".to_string()));
                }
                // We had already offered too: the offers crossed,
                // which is mutual agreement — start the rematch.
                RematchStatus::Requested => self.start_rematch_game(owner),
                RematchStatus::Incoming => {}
            },
            RematchMessage::Accept => {
                if self.rematch_status == RematchStatus::Requested {
                    self.start_rematch_game(owner);
                }
            }
            RematchMessage::Decline => {
                if self.rematch_status == RematchStatus::Requested {
                    self.set_rematch_status(owner, RematchStatus::None);
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(owner, Some("Opponent declined the rematch".to_string()));
                }
            }
        }
    }

    fn light_is_ai(&self) -> bool {
        self.light_type == PlayerType::Ai
    }

    fn dark_is_ai(&self) -> bool {
        self.dark_type == PlayerType::Ai
    }

    fn board_is_flipped(&self) -> bool {
        if let Some(n) = &self.net {
            return n.local_color == Color::Dark;
        }
        // Local game: with exactly one AI side, orient the board so
        // the human sits at the bottom — flip when the human plays
        // Dark (the top side by default).
        self.light_type == PlayerType::Ai && self.dark_type == PlayerType::Human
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
                Color::Light => self.light_is_ai(),
                Color::Dark => self.dark_is_ai(),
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

    fn start_game(&mut self, owner: &Node) {
        self.game = CheckersGame::new();
        self.selected = None;
        self.last_move = None;
        self.message_timer = 0.0;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
        self.set_message(owner, None);
        self.emit_state_changed(owner);
        self.emit_board_changed(owner);
    }

    fn go_to_menu(&mut self, owner: &Node) {
        self.selected = None;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.popup_open = false;
        self.app_state = AppState::StartMenu;
        self.emit_state_changed(owner);
        self.emit_board_changed(owner);
    }

    fn toggle_light(&mut self) {
        self.light_type = match self.light_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    fn toggle_dark(&mut self) {
        self.dark_type = match self.dark_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
    }

    /// Legal destinations for the selected piece as
    /// `(square, is_jump)` pairs (empty when nothing is selected).
    fn destinations(&self) -> Vec<((usize, usize), bool)> {
        let selected = match self.selected {
            Some(selected) => selected,
            None => return Vec::new(),
        };
        self.game
            .legal_steps_from(selected)
            .into_iter()
            .map(|(to, captured)| (to, captured.is_some()))
            .collect()
    }

    /// One board click on a logical square. Returns `true` when
    /// the click completed a hop.
    fn try_click_square(&mut self, owner: &Node, square: (usize, usize)) -> bool {
        if self.game.must_jump_again() {
            let from = self.selected.unwrap_or(square);
            let is_dest = self.destinations().iter().any(|(to, _)| *to == square);
            return is_dest && self.apply_step(owner, from, square);
        }
        if let Some(selected) = self.selected {
            if self.destinations().iter().any(|(to, _)| *to == square) {
                return self.apply_step(owner, selected, square);
            }
        }
        self.selected = if self.game.piece_at(square).is_some_and(|p| {
            p.color() == self.game.current_player && !self.game.legal_steps_from(square).is_empty()
        }) {
            Some(square)
        } else {
            None
        };
        self.emit_board_changed(owner);
        false
    }

    fn apply_step(&mut self, owner: &Node, from: (usize, usize), to: (usize, usize)) -> bool {
        let mover = self.game.current_player;
        let outcome = match self.game.make_step(from, to) {
            Ok(outcome) => outcome,
            Err(_) => return false,
        };
        self.report_step(owner, mover, outcome);
        if let Some(n) = &self.net {
            if mover == n.local_color {
                let _ = n.tx.send(checkers_network::format_move(
                    from,
                    to,
                    &n.session,
                    &n.local_name,
                ));
            }
        }
        true
    }

    /// Publish one applied hop to GDScript: message, `step_applied`
    /// (the sound player's cue), `game_over` on a finish, and a
    /// final `board_changed` so every visual scene refreshes.
    fn report_step(&mut self, owner: &Node, mover: Color, outcome: StepOutcome) {
        self.last_move = Some((outcome.from, outcome.to));
        self.set_message(owner, outcome_message(mover, outcome));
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
            captured.0 as i64
        } else {
            -1
        };
        let captured_rank = if outcome.captured.is_some() {
            captured.1 as i64
        } else {
            -1
        };
        owner.emit_signal(
            "step_applied",
            &[
                Variant::new(outcome.from.0 as i64),
                Variant::new(outcome.from.1 as i64),
                Variant::new(outcome.to.0 as i64),
                Variant::new(outcome.to.1 as i64),
                Variant::new(captured_file),
                Variant::new(captured_rank),
                Variant::new(outcome.crowned),
                Variant::new(color_name(mover)),
            ],
        );
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
            let winner = self
                .game
                .winner()
                .map_or_else(String::new, |w| color_name(w).to_string());
            owner.emit_signal("game_over", &[Variant::new(winner)]);
            self.emit_state_changed(owner);
        }
        self.emit_board_changed(owner);
    }

    fn queue_ai_turn(&mut self) {
        let turn = match best_turn(&self.game, self.game.current_player) {
            Some(turn) => turn,
            None => return,
        };
        self.ai_hops = turn.path.windows(2).map(|hop| (hop[0], hop[1])).collect();
        self.ai_timer = AI_HOP_DELAY;
    }

    fn update_ai(&mut self, owner: &Node, dt: f32) {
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
                self.apply_step(owner, from, to);
            }
        }
    }

    fn undo(&mut self, owner: &Node) -> bool {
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
        self.set_message(owner, None);
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        if self.app_state == AppState::GameOverSummary {
            self.app_state = AppState::Playing;
            self.emit_state_changed(owner);
        }
        self.emit_board_changed(owner);
        true
    }

    fn poll_network(&mut self, owner: &Node) {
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
            self.handle_network_text(owner, &text);
        }
    }

    fn handle_network_text(&mut self, owner: &Node, text: &str) {
        if let Some(peer) = text.strip_prefix("__connected__:") {
            self.peer_connected = true;
            self.set_net_status(
                owner,
                Some(format!(
                    "Connected to {peer} — {} to move",
                    self.game.current_player.name()
                )),
            );
            self.message_timer = MESSAGE_DURATION;
            self.set_message(owner, Some(format!("Connected to {peer}!")));
        } else if text == "__disconnected__" {
            self.peer_connected = false;
            // A pending offer dies with the connection: the
            // game-over panel must not keep offering to rematch
            // against a peer that is gone.
            self.set_rematch_status(owner, RematchStatus::None);
            self.set_net_status(
                owner,
                Some("Opponent disconnected — [Esc] to quit".to_string()),
            );
        } else if let Some(err) = text.strip_prefix("__error__:") {
            self.set_net_status(owner, Some(format!("Connection error: {err}")));
        } else if let Some(rematch) = checkers_network::parse_rematch(text) {
            self.handle_rematch(owner, rematch);
        } else if let Some((from, to)) = checkers_network::parse_move(text) {
            let mover = self.game.current_player;
            match self.game.make_step(from, to) {
                Ok(outcome) => self.report_step(owner, mover, outcome),
                Err(_) => {
                    self.message_timer = MESSAGE_DURATION;
                    self.set_message(
                        owner,
                        Some("Ignored an out-of-sync move from the opponent".to_string()),
                    );
                }
            }
        }
    }

    fn enter_network_game(&mut self, owner: &Node, net: Network) {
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
        self.set_net_status(owner, Some(status));
        self.popup_open = false;
        self.start_game(owner);
        owner.emit_signal("network_game_started", &[]);
    }

    fn open_online_popup(&mut self, owner: &Node) {
        owner.emit_signal("open_online_popup", &[]);
    }

    fn poll_games(&mut self, owner: &Node) {
        let rx = match self.games_rx.take() {
            Some(rx) => rx,
            None => return,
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
        self.emit_games_list_changed(owner);
    }
}

#[methods]
impl CheckersCore {
    fn register_signals(builder: &ClassBuilder<Self>) {
        // The start menu's online row / `O` key asked for the
        // online popup to open.
        builder.signal("open_online_popup").done();
        // A host/join succeeded and the networked game has started
        // (hide the popup now).
        builder.signal("network_game_started").done();
        // App state changed ("menu" / "playing" / "game_over").
        builder
            .signal("state_changed")
            .with_param_default("state", Variant::new(""))
            .done();
        // Pieces, selection or destinations changed.
        builder.signal("board_changed").done();
        // One hop was applied. `captured_*` are -1 for a quiet
        // step; `mover` is "light"/"dark".
        builder
            .signal("step_applied")
            .with_param_default("from_file", Variant::new(0i64))
            .with_param_default("from_rank", Variant::new(0i64))
            .with_param_default("to_file", Variant::new(0i64))
            .with_param_default("to_rank", Variant::new(0i64))
            .with_param_default("captured_file", Variant::new(0i64))
            .with_param_default("captured_rank", Variant::new(0i64))
            .with_param_default("crowned", Variant::new(false))
            .with_param_default("mover", Variant::new(""))
            .done();
        // The game finished; `winner` is "light"/"dark", or ""
        // for a draw.
        builder
            .signal("game_over")
            .with_param_default("winner", Variant::new(""))
            .done();
        // The transient feedback message changed.
        builder
            .signal("message_changed")
            .with_param_default("text", Variant::new(""))
            .done();
        // The network status line changed.
        builder
            .signal("net_status_changed")
            .with_param_default("text", Variant::new(""))
            .done();
        // Hosted-games listing started or finished.
        builder
            .signal("games_list_changed")
            .with_param_default("listing", Variant::new(false))
            .done();
        // The rematch handshake state changed ("none" /
        // "requested" / "incoming").
        builder
            .signal("rematch_changed")
            .with_param_default("status", Variant::new(""))
            .done();
    }

    fn new(_owner: &Node) -> Self {
        // Route the transport's wire-message debug logs
        // (`[p2p] -> peer: …`) into Godot's Output panel instead of
        // stderr. Idempotent — `new` runs per node instance.
        static WIRE_LOG_ONCE: std::sync::Once = std::sync::Once::new();
        WIRE_LOG_ONCE.call_once(|| {
            checkers_network::set_wire_logger(|line| godot_print!("{line}"));
        });
        Self {
            game: CheckersGame::new(),
            app_state: AppState::StartMenu,
            light_type: PlayerType::Human,
            dark_type: PlayerType::Human,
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
            popup_status: None,
            games_rx: None,
            hosted_games: Vec::new(),
            games_version: 0,
            listing_games: false,
            list_status: None,
        }
    }

    #[method]
    fn _ready(&mut self, #[base] owner: &Node) {
        // No drawing or input handling here: the Godot scenes own
        // both. Process only drives AI pacing, the message timer
        // and the network/games polling.
        owner.set_process(true);
        godot_print!("CheckersCore ready");
    }

    #[method]
    fn _process(&mut self, #[base] owner: &Node, delta: f64) {
        let dt = delta as f32;
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message_timer = 0.0;
                self.set_message(owner, None);
            }
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(owner, dt);
        }
        self.poll_network(owner);
        self.poll_games(owner);
    }

    /// Tell the node the GDScript popup is open/closed, so board
    /// clicks stay out of the way while it is.
    #[method]
    fn set_popup_open(&mut self, open: bool) {
        self.popup_open = open;
    }

    #[method]
    fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    /// Ask for the online popup to open (emits `open_online_popup`).
    #[method]
    fn request_open_online_popup(&mut self, #[base] owner: &Node) {
        self.open_online_popup(owner);
    }

    /// Start a local (non-networked) game.
    #[method]
    fn start_local_game(&mut self, #[base] owner: &Node) {
        self.net = None;
        self.peer_connected = false;
        self.set_rematch_status(owner, RematchStatus::None);
        self.set_net_status(owner, None);
        self.start_game(owner);
    }

    /// Return to the start menu, ending any network session in
    /// the process. This is the game-over screen's Menu action:
    /// the game is finished, so dropping the connection (the
    /// peer sees a disconnect and any pending rematch offer
    /// dies with it) is safe — unlike leaving mid-game, which
    /// the HUD/board scenes still handle by quitting instead.
    /// Returns `true` if the app state transitioned to the menu,
    /// otherwise `false` so Godot callers can display an error.
    #[method]
    fn return_to_menu(&mut self, #[base] owner: &Node) -> bool {
        self.net = None;
        self.peer_connected = false;
        self.set_rematch_status(owner, RematchStatus::None);
        self.set_net_status(owner, None);
        self.go_to_menu(owner);
        matches!(self.app_state, AppState::StartMenu)
    }

    /// Quit the application (networked-game Esc / menu quit).
    #[method]
    fn quit_game(&mut self, #[base] owner: &Node) {
        if let Some(tree) = owner.get_tree() {
            unsafe { tree.assume_safe() }.quit(0);
        }
    }

    #[method]
    fn is_network_game(&self) -> bool {
        self.net.is_some()
    }

    #[method]
    fn get_net_status(&self) -> String {
        self.net_status.clone().unwrap_or_default()
    }

    // -- Rematch over the existing connection --------------------

    /// Whether the game-over panel may offer/accept a rematch:
    /// networked, finished, peer still connected.
    #[method]
    fn is_rematch_available(&self) -> bool {
        self.rematch_available()
    }

    /// Rematch handshake state: "none", "requested" (we offered,
    /// waiting) or "incoming" (the peer offered, unanswered).
    #[method]
    fn get_rematch_status(&self) -> String {
        self.rematch_status.as_str().to_string()
    }

    /// Offer a rematch on the existing connection — or, when the
    /// peer has already offered (`incoming`), accept theirs. On
    /// agreement both sides reset their board and play again
    /// without any new session/host/join; the side that accepts
    /// starts immediately and the side that offered starts when
    /// the accept arrives. Returns `false` when unavailable or
    /// already waiting on the peer.
    #[method]
    fn request_rematch(&mut self, #[base] owner: &Node) -> bool {
        if !self.rematch_available() {
            return false;
        }
        use checkers_network::RematchMessage;
        match self.rematch_status {
            RematchStatus::Requested => false,
            RematchStatus::Incoming => {
                if self.send_rematch(RematchMessage::Accept) {
                    self.start_rematch_game(owner);
                    true
                } else {
                    false
                }
            }
            RematchStatus::None => {
                if self.send_rematch(RematchMessage::Request) {
                    self.set_rematch_status(owner, RematchStatus::Requested);
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Decline the peer's pending rematch offer. Returns `false`
    /// when no offer is incoming.
    #[method]
    fn decline_rematch(&mut self, #[base] owner: &Node) -> bool {
        if !self.rematch_available() || self.rematch_status != RematchStatus::Incoming {
            return false;
        }
        if self.send_rematch(checkers_network::RematchMessage::Decline) {
            self.set_rematch_status(owner, RematchStatus::None);
            true
        } else {
            false
        }
    }

    // -- Board queries for the Godot board/HUD scenes -----------

    /// Current app state: "menu", "playing" or "game_over".
    #[method]
    fn get_app_state(&self) -> String {
        self.app_state.as_str().to_string()
    }

    /// Piece on a logical square as a code: 0 empty, 1 light man,
    /// 2 light king, 3 dark man, 4 dark king.
    #[method]
    fn get_piece_code(&self, file: i64, rank: i64) -> i64 {
        if !(0..BOARD_SIZE as i64).contains(&file) || !(0..BOARD_SIZE as i64).contains(&rank) {
            return 0;
        }
        piece_code(self.game.piece_at((file as usize, rank as usize)))
    }

    /// Colour to move: "light" or "dark".
    #[method]
    fn get_current_color(&self) -> String {
        color_name(self.game.current_player).to_string()
    }

    /// Local player's colour in a network game ("light"/"dark"),
    /// or "" in a local game.
    #[method]
    fn get_local_color(&self) -> String {
        match &self.net {
            Some(n) => color_name(n.local_color).to_string(),
            None => String::new(),
        }
    }

    /// True when the board scene should draw from the opponent's
    /// side: the networked Dark player, or a local human-vs-AI
    /// game where the human plays Dark — either way the human
    /// ends up at the bottom.
    #[method]
    fn is_board_flipped(&self) -> bool {
        self.board_is_flipped()
    }

    #[method]
    fn is_game_over(&self) -> bool {
        self.game.is_game_over()
    }

    /// Winner once the game is over ("light"/"dark"); "" while
    /// playing or for a draw (tell those apart with `is_game_over`).
    #[method]
    fn get_winner(&self) -> String {
        self.game
            .winner()
            .map_or_else(String::new, |w| color_name(w).to_string())
    }

    #[method]
    fn must_jump_again(&self) -> bool {
        self.game.must_jump_again()
    }

    #[method]
    fn get_moves_made(&self) -> i64 {
        self.game.moves_made as i64
    }

    /// Pieces of `color` ("light"/"dark"; anything else is light) on
    /// the board.
    #[method]
    fn get_piece_count(&self, color: String) -> i64 {
        self.game.piece_count(color_from_name(&color)) as i64
    }

    /// Selected square's file, or -1 when nothing is selected.
    #[method]
    fn get_selected_file(&self) -> i64 {
        self.selected.map_or(-1, |(f, _)| f as i64)
    }

    /// Selected square's rank, or -1 when nothing is selected.
    #[method]
    fn get_selected_rank(&self) -> i64 {
        self.selected.map_or(-1, |(_, r)| r as i64)
    }

    /// Whether any hop has been applied in the current game (the
    /// board scene only highlights the last move when it has).
    #[method]
    fn has_last_move(&self) -> bool {
        self.last_move.is_some()
    }

    /// Last move's source file (logical), or -1 when none.
    #[method]
    fn get_last_move_from_file(&self) -> i64 {
        self.last_move.map_or(-1, |((f, _), _)| f as i64)
    }

    /// Last move's source rank (logical), or -1 when none.
    #[method]
    fn get_last_move_from_rank(&self) -> i64 {
        self.last_move.map_or(-1, |((_, r), _)| r as i64)
    }

    /// Last move's destination file (logical), or -1 when none.
    #[method]
    fn get_last_move_to_file(&self) -> i64 {
        self.last_move.map_or(-1, |(_, (f, _))| f as i64)
    }

    /// Last move's destination rank (logical), or -1 when none.
    #[method]
    fn get_last_move_to_rank(&self) -> i64 {
        self.last_move.map_or(-1, |(_, (_, r))| r as i64)
    }

    /// Number of legal destinations for the selected piece.
    #[method]
    fn get_destination_count(&self) -> i64 {
        self.destinations().len() as i64
    }

    /// Destination `index` for the selected piece as a Dictionary
    /// (`file`, `rank`, `is_jump`); empty when out of range.
    #[method]
    fn get_destination(&self, index: i64) -> Dictionary {
        let dict = Dictionary::new();
        if index >= 0 {
            if let Some((square, is_jump)) = self.destinations().get(index as usize) {
                dict.insert("file", square.0 as i64);
                dict.insert("rank", square.1 as i64);
                dict.insert("is_jump", *is_jump);
            }
        }
        dict.into_shared()
    }

    /// Whether a board click may move a piece right now (playing,
    /// local turn, no AI hop in flight, popup closed).
    #[method]
    fn can_player_move(&self) -> bool {
        self.player_can_move()
    }

    /// Whether the AI is to move/will move next in a local game.
    #[method]
    fn is_ai_to_move(&self) -> bool {
        self.ai_to_move()
    }

    /// Apply one board click on a logical square (select a piece
    /// or complete a hop). Returns `true` when a hop was applied.
    #[method]
    fn click_square(&mut self, #[base] owner: &Node, file: i64, rank: i64) -> bool {
        if !self.player_can_move()
            || !(0..BOARD_SIZE as i64).contains(&file)
            || !(0..BOARD_SIZE as i64).contains(&rank)
        {
            return false;
        }
        self.try_click_square(owner, (file as usize, rank as usize))
    }

    /// Undo one hop in a local game; `false` when unavailable.
    #[method]
    fn undo_move(&mut self, #[base] owner: &Node) -> bool {
        self.undo(owner)
    }

    /// Transient feedback message ("" when none is showing).
    #[method]
    fn get_message(&self) -> String {
        self.message.clone().unwrap_or_default()
    }

    // -- Start-menu player types --------------------------------

    #[method]
    fn get_light_type(&self) -> String {
        self.light_type.as_str().to_string()
    }

    #[method]
    fn get_dark_type(&self) -> String {
        self.dark_type.as_str().to_string()
    }

    #[method]
    fn toggle_light_player(&mut self) {
        self.toggle_light();
    }

    #[method]
    fn toggle_dark_player(&mut self) {
        self.toggle_dark();
    }

    // -- Online popup: host/join, hosted-games list -------------
    // (UI lives in scenes/online_popup.tscn; these methods are the
    // Rust/network half it calls. Firebase sign-in lives in the
    // shared FirebaseAuth extension node — GDScript asks it for
    // the current ID token and passes it in as `id_token`;
    // "" means signed-out, where the Firestore rules decide what
    // is allowed.)

    /// Host a game as Light (30-minute hosted window, the shared
    /// `checkers_network::DEFAULT_TIMEOUT_SECS`). Blank names fall
    /// back exactly like the ggez popup. Returns whether the
    /// handshake thread started; the popup should close on `true`
    /// (signalled via `network_game_started`).
    #[method]
    fn start_host(&mut self, #[base] owner: &Node, name: String, game_name: String, id_token: String) -> bool {
        let who = effective_name(&name, "Light");
        let published = effective_game_name(&game_name);
        match checkers_network::host_with_game_name(
            &who,
            Some(&published),
            &[],
            checkers_network::DEFAULT_TIMEOUT_SECS,
            optional_token(id_token),
        ) {
            Ok(net) => {
                self.enter_network_game(owner, net);
                true
            }
            Err(e) => {
                self.popup_status = Some(format!("Could not host a game: {e:#}"));
                false
            }
        }
    }

    /// Join the session in the popup's session field as Dark.
    #[method]
    fn start_join(&mut self, #[base] owner: &Node, name: String, session: String, id_token: String) -> bool {
        if session.trim().is_empty() {
            self.popup_status = Some("Type the host's session code first, then Join.".to_string());
            return false;
        }
        let who = effective_name(&name, "Dark");
        match checkers_network::join(
            session.trim(),
            &who,
            &[],
            checkers_network::DEFAULT_TIMEOUT_SECS,
            optional_token(id_token),
        ) {
            Ok(net) => {
                self.enter_network_game(owner, net);
                true
            }
            Err(e) => {
                self.popup_status = Some(format!("Could not join that session: {e:#}"));
                false
            }
        }
    }

    /// Refresh the hosted-games list on a background thread (no-op
    /// while a fetch is already running). `id_token` is the
    /// FirebaseAuth node's current ID token ("" = signed-out).
    #[method]
    fn refresh_hosted_games(&mut self, #[base] owner: &Node, id_token: String) {
        if self.games_rx.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.games_rx = Some(rx);
        self.listing_games = true;
        self.list_status = None;
        self.emit_games_list_changed(owner);
        let id_token = optional_token(id_token);
        // wasm32 has no threads: the stub fetch resolves instantly
        // (always an "unavailable on web" error), so deliver it
        // through the same channel without spawning.
        #[cfg(not(target_family = "wasm"))]
        std::thread::spawn(move || {
            let result = checkers_network::fetch_hosted_games(id_token).map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
        });
        #[cfg(target_family = "wasm")]
        {
            let result = checkers_network::fetch_hosted_games(id_token).map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
        }
    }

    /// A fresh autogenerated "<Adjective> <Noun>" game name, for
    /// the popup's Random button / pre-fill.
    #[method]
    fn generate_game_name(&self) -> String {
        checkers_network::generate_game_name()
    }

    #[method]
    fn get_popup_status(&self) -> String {
        self.popup_status.clone().unwrap_or_default()
    }

    #[method]
    fn get_list_status(&self) -> String {
        self.list_status.clone().unwrap_or_default()
    }

    #[method]
    fn is_listing_games(&self) -> bool {
        self.listing_games
    }

    /// Bumped every time the hosted-games list is replaced, so
    /// GDScript knows when to rebuild its list rows.
    #[method]
    fn get_hosted_games_version(&self) -> i64 {
        self.games_version
    }

    #[method]
    fn get_hosted_game_count(&self) -> i64 {
        self.hosted_games.len() as i64
    }

    /// One hosted game as a Dictionary: `session`, `game_name`
    /// (display name), `host_name`, `created_at`. Empty when the
    /// index is out of range.
    #[method]
    fn get_hosted_game(&self, index: i64) -> Dictionary {
        let dict = Dictionary::new();
        if let Some(game) = self.hosted_games.get(index as usize) {
            dict.insert("session", game.session.clone());
            dict.insert("game_name", game.display_name().to_string());
            dict.insert("host_name", game.host_name.clone());
            dict.insert("created_at", game.created_at.clone());
        }
        dict.into_shared()
    }
}

fn init(handle: InitHandle) {
    handle.add_class::<CheckersCore>();
}

godot_init!(init);
