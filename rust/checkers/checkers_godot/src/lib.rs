//! `CheckersCore` Godot node: the Godot front-end for English
//! draughts, mirroring the ggez app in `rust/checkers/app`.
//!
//! All rules decisions live in `checkers_core`; this node turns
//! Godot input into core API calls, draws the board/menu with
//! Godot's `_draw` canvas API, plays the same synthesized knock
//! sounds as the ggez app (`sound.rs`), runs the greedy AI with
//! paced hop playback, and polls the shared `checkers_network`
//! WebRTC connection in `_process`. The online-play popup (auth
//! form, hosted-games list, Host/Join) is Godot UI built in
//! GDScript (`godot/checkers/main.gd`); it calls the `#[func]`
//! methods at the bottom of this file and reads status back
//! through the getters, while this node emits `open_online_popup`
//! when the menu's online row / `O` key is used and
//! `network_game_started` once a host/join succeeds.
//!
//! Board geometry and the menu layout constants mirror
//! `rust/checkers/app/src/layout.rs` (880x720 window, 64px cells,
//! board at (184, 96)) so the Godot board looks and hit-tests
//! exactly like the ggez one, including the 180-degree rotation
//! for a networked Black player.

mod sound;

use std::collections::VecDeque;
use std::f32::consts::TAU;

use godot::classes::audio_stream_wav::Format as WavFormat;
use godot::classes::{
    AudioStreamPlayer, AudioStreamWav, Font, INode2D, InputEvent, InputEventKey,
    InputEventMouseButton, Node, Node2D, ThemeDb,
};
use godot::global::{HorizontalAlignment, Key, MouseButton};
use godot::prelude::*;
// The glob above also brings in godot's `Color`; this file's plain
// `Color` is checkers_core's player colour, so alias godot's.
use godot::prelude::Color as GColor;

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

// Board geometry, mirroring rust/checkers/app/src/layout.rs.
const WINDOW_WIDTH: f32 = 880.0;
const CELL_SIZE: f32 = 64.0;
const BOARD_SIZE: usize = 8;
const BOARD_X: f32 = (WINDOW_WIDTH - CELL_SIZE * BOARD_SIZE as f32) / 2.0;
const BOARD_Y: f32 = 96.0;
const PIECE_RADIUS: f32 = 24.0;

// Start-menu row centres (layout.rs MENU_*_Y), for draw + hit test.
const MENU_RED_Y: f32 = 166.0;
const MENU_BLACK_Y: f32 = 206.0;
const MENU_ONLINE_Y: f32 = 254.0;
const MENU_SIGNED_IN_Y: f32 = 294.0;
const MENU_START_Y: f32 = 340.0;
const MENU_ROW_HALF_HEIGHT: f32 = 17.0;

fn rgb(r: u8, g: u8, b: u8) -> GColor {
    GColor::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}
fn window_bg() -> GColor {
    rgb(21, 60, 40)
}
fn light_square() -> GColor {
    rgb(238, 214, 175)
}
fn dark_square() -> GColor {
    rgb(122, 79, 48)
}
fn red_piece() -> GColor {
    rgb(198, 52, 40)
}
fn black_piece() -> GColor {
    rgb(32, 32, 38)
}
fn piece_edge() -> GColor {
    rgb(20, 16, 12)
}
fn highlight_selected() -> GColor {
    rgb(255, 200, 40)
}
fn highlight_dest() -> GColor {
    rgb(255, 220, 90)
}
fn highlight_capture() -> GColor {
    rgb(255, 90, 50)
}
fn text_color() -> GColor {
    GColor::WHITE
}
fn label_color() -> GColor {
    rgb(240, 220, 180)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlayerType {
    Human,
    Ai,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

/// Which side is at the bottom (layout.rs `Orientation`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Orientation {
    RedBottom,
    BlackBottom,
}

impl Orientation {
    fn for_local_color(local_color: Option<Color>) -> Orientation {
        match local_color {
            Some(Color::Black) => Orientation::BlackBottom,
            _ => Orientation::RedBottom,
        }
    }
    fn display_square(self, square: (usize, usize)) -> (usize, usize) {
        match self {
            Orientation::RedBottom => square,
            Orientation::BlackBottom => (BOARD_SIZE - 1 - square.0, BOARD_SIZE - 1 - square.1),
        }
    }
    fn logical_square(self, display: (usize, usize)) -> (usize, usize) {
        self.display_square(display)
    }
}

fn square_center(square: (usize, usize), orientation: Orientation) -> Vector2 {
    let (file, rank) = orientation.display_square(square);
    Vector2::new(
        BOARD_X + file as f32 * CELL_SIZE + CELL_SIZE / 2.0,
        BOARD_Y + rank as f32 * CELL_SIZE + CELL_SIZE / 2.0,
    )
}

fn hit_test(point: Vector2, orientation: Orientation) -> Option<(usize, usize)> {
    let file = ((point.x - BOARD_X) / CELL_SIZE) as i32;
    let rank = ((point.y - BOARD_Y) / CELL_SIZE) as i32;
    if (0..BOARD_SIZE as i32).contains(&file) && (0..BOARD_SIZE as i32).contains(&rank) {
        Some(orientation.logical_square((file as usize, rank as usize)))
    } else {
        None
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
#[derive(GodotClass)]
#[class(base = Node2D)]
pub struct CheckersCore {
    base: Base<Node2D>,
    game: CheckersGame,
    app_state: AppState,
    red_type: PlayerType,
    black_type: PlayerType,
    selected: Option<(usize, usize)>,
    hover: Option<(usize, usize)>,
    message: Option<String>,
    message_timer: f32,
    ai_hops: VecDeque<((usize, usize), (usize, usize))>,
    ai_timer: f32,
    step_player: Option<Gd<AudioStreamPlayer>>,
    capture_player: Option<Gd<AudioStreamPlayer>>,
    net: Option<Network>,
    net_status: Option<String>,
    // Online-popup state, driven by GDScript through the #[func]s.
    popup_open: bool,
    id_token: Option<String>,
    signed_in_email: Option<String>,
    signing_in: bool,
    popup_status: Option<String>,
    pending_auth_signup: bool,
    auth_rx: Option<std::sync::mpsc::Receiver<Result<(String, String, u64), String>>>,
    games_rx: Option<std::sync::mpsc::Receiver<Result<Vec<HostedGame>, String>>>,
    hosted_games: Vec<HostedGame>,
    games_version: i32,
    listing_games: bool,
    list_status: Option<String>,
}

#[godot_api]
impl INode2D for CheckersCore {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            base,
            game: CheckersGame::new(),
            app_state: AppState::StartMenu,
            red_type: PlayerType::Human,
            black_type: PlayerType::Human,
            selected: None,
            hover: None,
            message: None,
            message_timer: 0.0,
            ai_hops: VecDeque::new(),
            ai_timer: 0.0,
            step_player: None,
            capture_player: None,
            net: None,
            net_status: None,
            popup_open: false,
            id_token: None,
            signed_in_email: None,
            signing_in: false,
            popup_status: None,
            pending_auth_signup: false,
            auth_rx: None,
            games_rx: None,
            hosted_games: Vec::new(),
            games_version: 0,
            listing_games: false,
            list_status: None,
        }
    }

    fn ready(&mut self) {
        self.base_mut().set_process(true);
        self.base_mut().set_process_unhandled_input(true);
        self.step_player = Some(self.make_player(&sound::knock_pcm(720.0, 0.09, 0.55)));
        self.capture_player = Some(self.make_player(&sound::knock_pcm(240.0, 0.16, 0.9)));
        godot_print!("CheckersCore ready");
    }

    fn process(&mut self, delta: f64) {
        let dt = delta as f32;
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }
        // Hover follows the mouse while playing (the ggez app's
        // mouse-motion handler, via polling instead of an event).
        let new_hover = if self.app_state == AppState::Playing {
            hit_test(
                self.base().get_global_mouse_position(),
                self.board_orientation(),
            )
        } else {
            None
        };
        if new_hover != self.hover {
            self.hover = new_hover;
            self.base_mut().queue_redraw();
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(dt);
        }
        self.poll_network();
        self.poll_auth();
        self.poll_games();
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        // While the GDScript online popup is open it owns input
        // (its fields/buttons consume events before they get here,
        // and this flag is a backstop for anything that falls through).
        if self.popup_open {
            return;
        }
        if let Ok(key) = event.clone().try_cast::<InputEventKey>() {
            if key.is_pressed() && !key.is_echo() {
                let code = key.get_keycode();
                match self.app_state {
                    AppState::StartMenu => match code {
                        Key::KEY_1 => self.toggle_red(),
                        Key::KEY_2 => self.toggle_black(),
                        Key::O => self.open_online_popup(),
                        Key::ENTER | Key::KP_ENTER => self.start_game(),
                        Key::ESCAPE | Key::Q => self.quit(),
                        _ => {}
                    },
                    AppState::Playing => match code {
                        Key::ESCAPE | Key::Q => {
                            if self.net.is_some() {
                                self.quit()
                            } else {
                                self.go_to_menu()
                            }
                        }
                        Key::SPACE if self.net.is_none() => self.start_game(),
                        Key::U => self.undo(),
                        _ => {}
                    },
                    AppState::GameOverSummary => match code {
                        Key::R | Key::SPACE => {
                            if self.net.is_none() {
                                self.start_game()
                            }
                        }
                        Key::M | Key::ESCAPE => {
                            if self.net.is_some() {
                                self.quit()
                            } else {
                                self.go_to_menu()
                            }
                        }
                        Key::U => self.undo(),
                        _ => {}
                    },
                }
            }
        } else if let Ok(mouse) = event.try_cast::<InputEventMouseButton>() {
            if !mouse.is_pressed() || mouse.get_button_index() != MouseButton::LEFT {
                return;
            }
            let pos = mouse.get_position();
            match self.app_state {
                AppState::StartMenu => match menu_hit(pos) {
                    Some(true) => self.open_online_popup(),
                    Some(false) => self.start_game(),
                    None => {}
                },
                AppState::Playing => {
                    if self.ai_to_move()
                        || !self.is_local_turn()
                        || !self.ai_hops.is_empty()
                        || self.game.is_game_over()
                    {
                        return;
                    }
                    if let Some(square) = hit_test(pos, self.board_orientation()) {
                        self.click_square(square);
                    }
                }
                AppState::GameOverSummary => {}
            }
        }
    }

    fn draw(&mut self) {
        let viewport = self.base().get_viewport_rect().size;
        self.base_mut()
            .draw_rect(Rect2::new(Vector2::ZERO, viewport), window_bg());
        match self.app_state {
            AppState::StartMenu => self.draw_menu(),
            AppState::Playing => self.draw_game_view(),
            AppState::GameOverSummary => self.draw_game_over(),
        }
    }
}
impl CheckersCore {
    fn make_player(&mut self, pcm: &[u8]) -> Gd<AudioStreamPlayer> {
        let mut stream = AudioStreamWav::new_gd();
        stream.set_format(WavFormat::FORMAT_16_BITS);
        stream.set_mix_rate(sound::SAMPLE_RATE as i32);
        stream.set_stereo(false);
        stream.set_data(&PackedByteArray::from(pcm));
        let mut player = AudioStreamPlayer::new_alloc();
        player.set_stream(&stream);
        self.base_mut().add_child(&player.clone().upcast::<Node>());
        player
    }

    fn play_step_sound(&mut self) {
        if let Some(p) = &mut self.step_player {
            p.play();
        }
    }

    fn play_capture_sound(&mut self) {
        if let Some(p) = &mut self.capture_player {
            p.play();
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

    fn board_orientation(&self) -> Orientation {
        Orientation::for_local_color(self.net.as_ref().map(|n| n.local_color))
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

    fn start_game(&mut self) {
        self.game = CheckersGame::new();
        self.selected = None;
        self.hover = None;
        self.message = None;
        self.message_timer = 0.0;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.app_state = AppState::Playing;
        self.base_mut().queue_redraw();
    }

    fn go_to_menu(&mut self) {
        self.selected = None;
        self.hover = None;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.popup_open = false;
        self.app_state = AppState::StartMenu;
        self.base_mut().queue_redraw();
    }

    fn toggle_red(&mut self) {
        self.red_type = match self.red_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
        self.base_mut().queue_redraw();
    }

    fn toggle_black(&mut self) {
        self.black_type = match self.black_type {
            PlayerType::Human => PlayerType::Ai,
            PlayerType::Ai => PlayerType::Human,
        };
        self.base_mut().queue_redraw();
    }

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

    fn click_square(&mut self, square: (usize, usize)) {
        if self.game.must_jump_again() {
            if self.destinations().iter().any(|(to, _)| *to == square) {
                let from = self.selected.unwrap();
                self.apply_step(from, square);
            }
            return;
        }
        if let Some(selected) = self.selected
            && self.destinations().iter().any(|(to, _)| *to == square)
        {
            self.apply_step(selected, square);
            return;
        }
        self.selected = if self.game.piece_at(square).is_some_and(|p| {
            p.color() == self.game.current_player && !self.game.legal_steps_from(square).is_empty()
        }) {
            Some(square)
        } else {
            None
        };
        self.base_mut().queue_redraw();
    }

    fn apply_step(&mut self, from: (usize, usize), to: (usize, usize)) {
        let mover = self.game.current_player;
        let Ok(outcome) = self.game.make_step(from, to) else {
            return;
        };
        self.report_step(mover, outcome);
        if let Some(n) = &self.net {
            if mover == n.local_color {
                let _ = n.tx.send(checkers_network::format_move(from, to));
            }
        }
    }

    fn report_step(&mut self, mover: Color, outcome: StepOutcome) {
        if outcome.captured.is_some() {
            self.play_capture_sound();
        } else {
            self.play_step_sound();
        }
        self.message = outcome_message(mover, outcome);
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
        if self.game.is_game_over() {
            self.app_state = AppState::GameOverSummary;
        }
        self.base_mut().queue_redraw();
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

    fn undo(&mut self) {
        if self.net.is_some() {
            return;
        }
        if self.game.undo() {
            self.selected = None;
            self.message = None;
            self.message_timer = 0.0;
            self.ai_hops.clear();
            self.ai_timer = 0.0;
            if self.app_state == AppState::GameOverSummary {
                self.app_state = AppState::Playing;
            }
            self.base_mut().queue_redraw();
        }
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
        let had_texts = !texts.is_empty();
        for text in texts {
            if let Some(peer) = text.strip_prefix("__connected__:") {
                self.net_status = Some(format!(
                    "Connected to {peer} — {} to move",
                    self.game.current_player.name()
                ));
                self.message = Some(format!("Connected to {peer}!"));
                self.message_timer = MESSAGE_DURATION;
            } else if text == "__disconnected__" {
                self.net_status = Some("Opponent disconnected — [Esc] to quit".to_string());
            } else if let Some(err) = text.strip_prefix("__error__:") {
                self.net_status = Some(format!("Connection error: {err}"));
            } else if let Some((from, to)) = checkers_network::parse_move(&text) {
                let mover = self.game.current_player;
                match self.game.make_step(from, to) {
                    Ok(outcome) => self.report_step(mover, outcome),
                    Err(_) => {
                        self.message =
                            Some("Ignored an out-of-sync move from the opponent".to_string());
                        self.message_timer = MESSAGE_DURATION;
                    }
                }
            }
        }
        if had_texts {
            self.base_mut().queue_redraw();
        }
    }

    fn enter_network_game(&mut self, net: Network) {
        let game = if net.game_name.trim().is_empty() {
            String::new()
        } else {
            format!(" ('{}')", net.game_name.trim())
        };
        self.net_status = Some(format!(
            "Session {}{game} — waiting for opponent… (you are {})",
            net.session,
            net.local_color.name()
        ));
        self.net = Some(net);
        self.popup_open = false;
        self.start_game();
        let signal_name = StringName::from("network_game_started");
        self.base_mut().emit_signal(&signal_name, &[]);
    }

    fn open_online_popup(&mut self) {
        let signal_name = StringName::from("open_online_popup");
        self.base_mut().emit_signal(&signal_name, &[]);
    }
}
/// Minimum sign-up password length Firebase requires (mirrors
/// `online_popup::MIN_SIGNUP_PASSWORD_CHARS` in the ggez app).
const MIN_SIGNUP_PASSWORD_CHARS: usize = 6;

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

/// Menu row at `point`: `Some(true)` = online row, `Some(false)` =
/// local-start row (mirrors layout.rs `menu_hit`).
fn menu_hit(point: Vector2) -> Option<bool> {
    if !(60.0..=(WINDOW_WIDTH - 60.0)).contains(&point.x) {
        return None;
    }
    for (y, hit) in [
        (MENU_ONLINE_Y, true),
        (MENU_SIGNED_IN_Y, true),
        (MENU_START_Y, false),
    ] {
        if (point.y - y).abs() <= MENU_ROW_HALF_HEIGHT {
            return Some(hit);
        }
    }
    None
}

impl CheckersCore {
    fn poll_auth(&mut self) {
        let Some(rx) = self.auth_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok((id_token, who, expires_in_secs))) => {
                let signup = self.pending_auth_signup;
                self.id_token = Some(id_token);
                self.signed_in_email = Some(who.clone());
                self.signing_in = false;
                self.popup_status = Some(format!(
                    "{} as {who} — token ready (expires in ~{} min); host or join now",
                    if signup { "Signed up" } else { "Signed in" },
                    expires_in_secs / 60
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
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.signing_in = false;
                self.popup_status =
                    Some("Sign-in failed: the sign-in thread ended without a result".to_string());
            }
        }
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
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.listing_games = false;
                self.list_status =
                    Some("Listing failed: the fetch thread ended without a result".to_string());
            }
        }
    }
}

#[godot_api]
impl CheckersCore {
    /// GDScript signal: the menu's online row / `O` key asked for
    /// the online popup to open.
    #[signal]
    fn open_online_popup();

    /// GDScript signal: a host/join succeeded and the networked
    /// game has started (hide the popup now).
    #[signal]
    fn network_game_started();

    /// Tell the node the GDScript popup is open/closed, so game
    /// input stays out of the way while it is.
    #[func]
    fn set_popup_open(&mut self, open: bool) {
        self.popup_open = open;
    }

    #[func]
    fn is_popup_open(&self) -> bool {
        self.popup_open
    }

    /// Start a local (non-networked) game.
    #[func]
    fn start_local_game(&mut self) {
        self.net = None;
        self.net_status = None;
        self.start_game();
    }

    #[func]
    fn return_to_menu(&mut self) {
        if self.net.is_none() {
            self.go_to_menu();
        }
    }

    #[func]
    fn is_network_game(&self) -> bool {
        self.net.is_some()
    }

    #[func]
    fn get_net_status(&self) -> GString {
        self.net_status.clone().unwrap_or_default().into()
    }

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
        if self.auth_rx.is_some() {
            return false;
        }
        let email_str = email.to_string();
        let pw_str = password.to_string();
        let confirm_str = confirm.to_string();
        if email_str.trim().is_empty() {
            self.popup_status = Some("Type your email first.".to_string());
            return false;
        }
        if pw_str.is_empty() {
            self.popup_status = Some("Type your password first.".to_string());
            return false;
        }
        if sign_up {
            if pw_str.chars().count() < MIN_SIGNUP_PASSWORD_CHARS {
                self.popup_status = Some(format!(
                    "Sign-up password must be at least {MIN_SIGNUP_PASSWORD_CHARS} characters (Firebase requirement)."
                ));
                return false;
            }
            if pw_str != confirm_str {
                self.popup_status = Some("The confirmation password does not match.".to_string());
                return false;
            }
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
                        s.email.clone().unwrap_or_else(|| trimmed_email.clone()),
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
    /// handshake thread started; the popup should close on `true`.
    #[func]
    fn start_host(&mut self, name: GString, game_name: GString) -> bool {
        if self.signing_in {
            self.popup_status = Some("Wait for sign-in to finish, then host.".to_string());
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
        let (tx, rx) = std::sync::mpsc::channel();
        self.games_rx = Some(rx);
        self.listing_games = true;
        self.list_status = None;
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
impl CheckersCore {
    fn draw_centered(
        &mut self,
        font: &Gd<Font>,
        center: Vector2,
        text: &str,
        size: i32,
        color: GColor,
    ) {
        let width = font.get_string_size_ex(text).font_size(size).done().x;
        self.base_mut()
            .draw_string_ex(
                font,
                Vector2::new(center.x - width / 2.0, center.y + size as f32 * 0.35),
                text,
            )
            .alignment(HorizontalAlignment::LEFT)
            .font_size(size)
            .modulate(color)
            .done();
    }

    fn draw_left(&mut self, font: &Gd<Font>, pos: Vector2, text: &str, size: i32, color: GColor) {
        self.base_mut()
            .draw_string_ex(font, pos, text)
            .alignment(HorizontalAlignment::LEFT)
            .font_size(size)
            .modulate(color)
            .done();
    }

    fn stroke_circle(&mut self, center: Vector2, radius: f32, width: f32, color: GColor) {
        self.base_mut()
            .draw_arc_ex(center, radius, 0.0, TAU, 48, color)
            .width(width)
            .done();
    }

    fn draw_menu(&mut self) {
        let Some(font) = ThemeDb::singleton().get_fallback_font() else {
            return;
        };
        let cx = WINDOW_WIDTH / 2.0;
        self.draw_centered(&font, Vector2::new(cx, 60.0), "CHECKERS", 64, text_color());
        self.draw_centered(
            &font,
            Vector2::new(cx, 114.0),
            "English draughts: 8x8 board, 12 men per side",
            24,
            label_color(),
        );
        let red_kind = if self.red_is_ai() { "AI" } else { "Human" };
        let black_kind = if self.black_is_ai() { "AI" } else { "Human" };
        self.draw_centered(
            &font,
            Vector2::new(cx, MENU_RED_Y),
            &format!("Red (bottom): {red_kind}  [1]"),
            28,
            text_color(),
        );
        self.draw_centered(
            &font,
            Vector2::new(cx, MENU_BLACK_Y),
            &format!("Black (top): {black_kind}  [2]"),
            28,
            text_color(),
        );
        self.draw_centered(
            &font,
            Vector2::new(cx, MENU_ONLINE_Y),
            "[O] Online play… — browse open games, sign in / sign up, host or join",
            26,
            text_color(),
        );
        let (signed_in_line, signed_in_color) = if self.signing_in {
            ("Signing in…".to_string(), label_color())
        } else if let Some(email) = &self.signed_in_email {
            (
                format!("Signed in as {email} (click to manage host/join)"),
                highlight_selected(),
            )
        } else {
            (
                "Not signed in — login is optional for host/join".to_string(),
                label_color(),
            )
        };
        self.draw_centered(
            &font,
            Vector2::new(cx, MENU_SIGNED_IN_Y),
            &signed_in_line,
            22,
            signed_in_color,
        );
        self.draw_centered(
            &font,
            Vector2::new(cx, MENU_START_Y),
            "Press ENTER to start a local game",
            30,
            highlight_selected(),
        );
        let (hint, hint_color) = match &self.popup_status {
            Some(status) => (status.clone(), highlight_capture()),
            None => (
                "O online play (popup)   1/2 Red/Black Human-AI".to_string(),
                label_color(),
            ),
        };
        self.draw_centered(&font, Vector2::new(cx, 384.0), &hint, 19, hint_color);
        let rules = [
            "Men move diagonally forward; kings move and jump both ways.",
            "Jumping is mandatory, and a multi-jump must be completed.",
            "Reach the far rank to be crowned — crowning ends the turn.",
            "Capture every enemy piece, or leave them with no move, to win.",
        ];
        for (i, line) in rules.iter().enumerate() {
            self.draw_centered(
                &font,
                Vector2::new(cx, 424.0 + i as f32 * 28.0),
                line,
                19,
                text_color(),
            );
        }
    }

    fn draw_game_view(&mut self) {
        self.draw_board();
        let Some(font) = ThemeDb::singleton().get_fallback_font() else {
            return;
        };
        let current = self.game.current_player;
        let suffix = match current {
            Color::Red if self.red_is_ai() => " (AI)",
            Color::Black if self.black_is_ai() => " (AI)",
            _ => "",
        };
        let middle = if self.game.must_jump_again() {
            " — jump again!"
        } else {
            ""
        };
        let status = format!(
            "Turn: {}{suffix}{middle}    Red pieces: {}    Black pieces: {}    Moves: {}",
            current.name(),
            self.game.piece_count(Color::Red),
            self.game.piece_count(Color::Black),
            self.game.moves_made
        );
        self.draw_left(
            &font,
            Vector2::new(BOARD_X, 40.0),
            &status,
            24,
            text_color(),
        );
        let cx = WINDOW_WIDTH / 2.0;
        if let Some(text) = &self.message {
            let text = text.clone();
            self.draw_centered(
                &font,
                Vector2::new(cx, 636.0),
                &text,
                26,
                highlight_selected(),
            );
        }
        if let Some(text) = &self.net_status {
            let text = text.clone();
            self.draw_centered(&font, Vector2::new(cx, 668.0), &text, 20, label_color());
        } else {
            self.draw_centered(
                &font,
                Vector2::new(cx, 668.0),
                "Click a piece, then a highlighted square.    [Space] new game    [U] undo    [Esc] menu",
                20,
                text_color(),
            );
        }
    }

    fn draw_game_over(&mut self) {
        self.draw_board();
        let Some(font) = ThemeDb::singleton().get_fallback_font() else {
            return;
        };
        let board_rect = Rect2::new(
            Vector2::new(BOARD_X - 10.0, BOARD_Y - 10.0),
            Vector2::new(532.0, 532.0),
        );
        self.base_mut()
            .draw_rect(board_rect, GColor::from_rgba(0.0, 0.0, 0.0, 120.0 / 255.0));
        let panel = Rect2::new(Vector2::new(200.0, 260.0), Vector2::new(480.0, 200.0));
        self.base_mut().draw_rect(
            panel,
            GColor::from_rgba(40.0 / 255.0, 40.0 / 255.0, 40.0 / 255.0, 225.0 / 255.0),
        );
        self.base_mut()
            .draw_rect_ex(panel, label_color())
            .filled(false)
            .width(3.0)
            .done();
        let headline = match self.game.state {
            checkers_core::GameState::GameOver {
                winner: Some(winner),
            } => format!("{} Wins!", winner.name()),
            checkers_core::GameState::GameOver { winner: None } => "It's a Draw!".to_string(),
            checkers_core::GameState::Playing => "Game Over".to_string(),
        };
        let cx = WINDOW_WIDTH / 2.0;
        self.draw_centered(&font, Vector2::new(cx, 310.0), &headline, 40, text_color());
        let score_line = format!(
            "Remaining — Red: {}   Black: {}",
            self.game.piece_count(Color::Red),
            self.game.piece_count(Color::Black)
        );
        self.draw_centered(
            &font,
            Vector2::new(cx, 366.0),
            &score_line,
            26,
            label_color(),
        );
        self.draw_centered(
            &font,
            Vector2::new(cx, 418.0),
            "[R] Play again    [M] Menu",
            24,
            text_color(),
        );
    }

    fn draw_board(&mut self) {
        let orientation = self.board_orientation();
        for file in 0..BOARD_SIZE {
            for rank in 0..BOARD_SIZE {
                let color = if (file + rank) % 2 == 1 {
                    dark_square()
                } else {
                    light_square()
                };
                let (df, dr) = orientation.display_square((file, rank));
                let rect = Rect2::new(
                    Vector2::new(
                        BOARD_X + df as f32 * CELL_SIZE,
                        BOARD_Y + dr as f32 * CELL_SIZE,
                    ),
                    Vector2::new(CELL_SIZE, CELL_SIZE),
                );
                self.base_mut().draw_rect(rect, color);
            }
        }
        // Destination markers.
        for (square, is_jump) in self.destinations() {
            let center = square_center(square, orientation);
            if is_jump {
                self.stroke_circle(center, PIECE_RADIUS + 4.0, 4.0, highlight_capture());
            } else {
                self.base_mut().draw_circle(center, 8.0, highlight_dest());
            }
        }
        // Pieces.
        for file in 0..BOARD_SIZE {
            for rank in 0..BOARD_SIZE {
                if let Some(piece) = self.game.piece_at((file, rank)) {
                    self.draw_piece((file, rank), piece, orientation);
                }
            }
        }
        // Selection / hover rings.
        if let Some(selected) = self.selected {
            let center = square_center(selected, orientation);
            self.stroke_circle(center, CELL_SIZE / 2.0 - 3.0, 4.0, highlight_selected());
        }
        if let Some(hover) = self.hover
            && self
                .game
                .piece_at(hover)
                .is_some_and(|p| p.color() == self.game.current_player)
        {
            let center = square_center(hover, orientation);
            self.stroke_circle(center, PIECE_RADIUS + 6.0, 3.0, text_color());
        }
    }

    fn draw_piece(&mut self, square: (usize, usize), piece: Piece, orientation: Orientation) {
        let center = square_center(square, orientation);
        let base = match piece.color() {
            Color::Red => red_piece(),
            Color::Black => black_piece(),
        };
        self.base_mut()
            .draw_circle(center, PIECE_RADIUS + 2.0, piece_edge());
        self.base_mut().draw_circle(center, PIECE_RADIUS, base);
        self.stroke_circle(center, PIECE_RADIUS - 7.0, 2.5, light_square());
        if piece.is_king() {
            for i in 0..5 {
                let angle = std::f32::consts::PI * (0.15 + 0.175 * i as f32);
                let dot = center + Vector2::new(angle.cos() * 9.0, -angle.sin() * 9.0);
                self.base_mut().draw_circle(dot, 2.6, light_square());
            }
        }
    }
}
