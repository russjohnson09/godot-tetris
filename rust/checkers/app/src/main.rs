//! Checkers (English draughts) ggez front-end, with optional
//! WebRTC peer-to-peer play (see `network` module).
//!
//! All rules decisions live in `checkers_core`; this file only turns
//! mouse and key input into core API calls and asks `render` to draw
//! the resulting state. Each side can be human or the greedy AI
//! (toggled from the start menu), so a game can be played, watched,
//! or demoed AI-versus-AI. Human play is click-to-select then
//! click-to-move, one hop at a time (which makes mandatory
//! multi-jumps natural to follow); AI turns are queued hop by hop
//! so a multi-jump plays out at a watchable pace.
//!
//! Networked play: the start (main) menu offers it directly —
//! type a name (`N`) and a session code (`S`), then `[H]` hosts a
//! unique `checkers_…` session (printed at startup, shown on the
//! game screen) and plays Red, or `[J]` joins one as Black; the
//! menu rows are also clickable. The menu also offers an
//! email/password sign-in (`E`/`P` fields, `[L]`) which obtains a
//! Firebase ID token (via `rust/chat_firebase`) for the next
//! host/join's signalling calls; `--email`/`--password` give the
//! same sign-in on the CLI. The equivalent CLI flags
//! (`--host` / `--join <session>`) skip the menu, as before.
//! Signalling reuses `rust/webrtc_firebase` (Firestore
//! offer/answer documents); once connected, every hop crosses the
//! WebRTC data channel and is replayed through the same core rules
//! on the far side. With no flags and no host/join choice the app
//! behaves exactly as before (local menu/AI game).

mod layout;
mod network;
mod render;
mod sound;

use std::collections::VecDeque;

use checkers_core::{CheckersGame, Color, StepOutcome, best_turn};
use clap::Parser;
use ggez::event::{self, EventHandler};
use ggez::graphics;
use ggez::input::keyboard::{Key, KeyInput};
use ggez::winit::event::MouseButton;
use ggez::winit::keyboard::NamedKey;
use ggez::{Context, ContextBuilder, GameResult};
use std::path::{Path, PathBuf};

/// Pause before each AI hop, so AI turns stay watchable.
const AI_HOP_DELAY: f32 = 0.45;
/// Seconds a move message ("Red captured!") stays on screen.
const MESSAGE_DURATION: f32 = 2.5;
/// Environment variable that turns a run into a screenshot capture:
/// when set to an output PNG path, the app draws a few frames of a
/// fresh game, renders one frame off-screen, saves it to that path,
/// and quits. See `capture_screenshot`.
const SCREENSHOT_ENV_VAR: &str = "GGEZ_SCREENSHOT";
/// Frames drawn normally before the screenshot frame, so meshes and
/// text are fully built on the captured frame.
const SCREENSHOT_FRAME: u32 = 3;

/// Command-line options. With neither `--host` nor `--join` the app
/// starts the usual local menu game (backwards compatible).
#[derive(Parser, Debug)]
#[command(name = "checkers", about = "Checkers (English draughts), optionally over WebRTC")]
struct Cli {
    /// Host a networked game: creates a unique `checkers_…` session
    /// and plays Red. Prints the session name to share with the joiner.
    #[arg(long, conflicts_with = "join")]
    host: bool,
    /// Join a hosted game by session name (full `checkers_…` name or
    /// bare code). Plays Black.
    #[arg(long, value_name = "SESSION")]
    join: Option<String>,
    /// Display name published in the signalling document.
    #[arg(short, long)]
    name: Option<String>,
    /// STUN server URL(s); repeatable. Default: Google's public STUN.
    #[arg(long = "stun")]
    stun_servers: Vec<String>,
    /// Seconds to wait for the other side during the handshake.
    #[arg(long, default_value = "120")]
    timeout_secs: u64,
    /// Existing Firebase ID token to authorize signalling calls
    /// (or $FIREBASE_ID_TOKEN; mint one with `chat_firebase sign-in`).
    #[arg(long, env = "FIREBASE_ID_TOKEN")]
    id_token: Option<String>,
    /// Email for Firebase email/password sign-in (or $FIREBASE_EMAIL).
    /// With `--password`, and together with `--host`/`--join`, the
    /// app signs in before starting the handshake and uses the
    /// resulting ID token for signalling; without `--host`/`--join`
    /// it only pre-fills the menu's email field.
    #[arg(long, env = "FIREBASE_EMAIL")]
    email: Option<String>,
    /// Password for `--email` (or $FIREBASE_PASSWORD; prefer the
    /// environment variable — a CLI argument is visible in process
    /// listings). Prefills the menu's masked password field.
    #[arg(long, env = "FIREBASE_PASSWORD")]
    password: Option<String>,
}

impl Cli {
    /// Start the WebRTC background thread for `--host`/`--join`, or
    /// `None` for a local game.
    fn network(&self) -> Option<Result<network::Network, anyhow::Error>> {
        let name = self.name.clone().unwrap_or_else(|| {
            if self.join.is_some() { "Black".into() } else { "Red".into() }
        });
        if self.host {
            Some(network::host(&name, &self.stun_servers, self.timeout_secs, self.id_token.clone()))
        } else if let Some(session) = &self.join {
            Some(network::join(session, &name, &self.stun_servers, self.timeout_secs, self.id_token.clone()))
        } else {
            None
        }
    }
}

/// Sign in to Firebase Auth with email/password (blocking REST
/// call via `chat_firebase`, the same client `chat_firebase_gui`
/// uses). Returns the session whose `id_token` authorizes the
/// Firestore signalling calls in `network`. Called on the main
/// thread for the CLI `--host/--join --email/--password` path, and
/// on a background thread for the menu login (never on the ggez
/// event thread, so a slow network cannot freeze the window). The
/// Firebase project/config comes from `chat_firebase`'s
/// `FirebaseConfig::from_env` — the same built-in defaults and
/// `FIREBASE_*` overrides as the signalling client's config in
/// `webrtc_firebase`, so both sides talk to the same project.
fn sign_in_with_email_blocking(
    email: &str,
    password: &str,
) -> Result<chat_firebase::AuthSession, anyhow::Error> {
    let mut client =
        chat_firebase::FirestoreClient::new(chat_firebase::FirebaseConfig::from_env())?;
    Ok(client.sign_in_with_email(email, password)?)
}

/// Launch settings for a networked game, kept after startup so the
/// start menu can host/join later (not just via CLI flags). Built
/// from the CLI (`--stun`/`--timeout-secs`/`--id-token`) in `main`;
/// a successful menu sign-in replaces `id_token` with the fresh
/// Firebase ID token.
#[derive(Clone)]
struct NetConfig {
    stun_servers: Vec<String>,
    timeout_secs: u64,
    id_token: Option<String>,
}

/// Which start-menu text field is currently being typed into.
/// Declaration order is the on-screen (top-to-bottom) order and
/// the `Tab` cycle order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuField {
    /// "Your name" — published in the signalling document.
    Name,
    /// "Email" — Firebase Auth sign-in identity.
    Email,
    /// "Password" — Firebase Auth sign-in secret (masked on screen,
    /// cleared after a successful sign-in, never logged).
    Password,
    /// "Session to join" — the host's `checkers_…` code.
    Session,
}

impl MenuField {
    /// The next field (`Tab` while typing cycles through them all).
    fn next(self) -> MenuField {
        match self {
            MenuField::Name => MenuField::Email,
            MenuField::Email => MenuField::Password,
            MenuField::Password => MenuField::Session,
            MenuField::Session => MenuField::Name,
        }
    }
}

/// Maximum characters accepted into the name field.
const MENU_NAME_MAX_CHARS: usize = 24;
/// Maximum characters accepted into the email field.
const MENU_EMAIL_MAX_CHARS: usize = 64;
/// Maximum characters accepted into the password field.
const MENU_PASSWORD_MAX_CHARS: usize = 128;
/// Maximum characters accepted into the session field (a full
/// `checkers_XXXXXX` name is 15; this leaves room for bare codes
/// and longer hand-made session names).
const MENU_SESSION_MAX_CHARS: usize = 48;

/// Text-entry state of the start menu: the name/session fields and
/// the email/password sign-in fields, which one is being typed
/// into (`None` = menu keys like `H`/`J`/`L`/`1`/`2` act as
/// commands instead of text), the sign-in state, and the last menu
/// status/error line. Deliberately no `Debug` derive: the password
/// must never end up in a log line via a stray `{:?}`.
#[derive(Clone)]
struct MenuState {
    name: String,
    session: String,
    email: String,
    password: String,
    /// Email of the account most recently signed in with, shown on
    /// the login row; `None` until a menu/CLI sign-in succeeds.
    signed_in_email: Option<String>,
    /// A background sign-in request is in flight.
    signing_in: bool,
    editing: Option<MenuField>,
    status: Option<String>,
}

impl MenuState {
    fn new(name: String, session: String) -> MenuState {
        MenuState {
            name,
            session,
            email: String::new(),
            password: String::new(),
            signed_in_email: None,
            signing_in: false,
            editing: None,
            status: None,
        }
    }

    /// The field being edited, if any.
    fn active_mut(&mut self) -> Option<&mut String> {
        match self.editing {
            Some(MenuField::Name) => Some(&mut self.name),
            Some(MenuField::Email) => Some(&mut self.email),
            Some(MenuField::Password) => Some(&mut self.password),
            Some(MenuField::Session) => Some(&mut self.session),
            None => None,
        }
    }

    /// Append one typed character to the active field. The name and
    /// password fields accept any printable character (including
    /// spaces); the email field rejects whitespace; the session
    /// field only accepts the characters a session name can contain
    /// (`checkers_XXXXXX`: letters, digits, `_`, `-`), so a stray
    /// space can never be pasted into a code that would then never
    /// match the host's document. All fields are capped in length.
    /// Returns whether the character was accepted.
    fn push_char(&mut self, c: char) -> bool {
        let Some(field) = self.editing else {
            return false;
        };
        if c.is_control() {
            return false;
        }
        let (text, max) = match field {
            MenuField::Name => (&mut self.name, MENU_NAME_MAX_CHARS),
            MenuField::Email => {
                if c.is_whitespace() {
                    return false;
                }
                (&mut self.email, MENU_EMAIL_MAX_CHARS)
            }
            MenuField::Password => (&mut self.password, MENU_PASSWORD_MAX_CHARS),
            MenuField::Session => {
                if !(c.is_ascii_alphanumeric() || c == '_' || c == '-') {
                    return false;
                }
                (&mut self.session, MENU_SESSION_MAX_CHARS)
            }
        };
        if text.chars().count() >= max {
            return false;
        }
        text.push(c);
        true
    }

    /// Remove the last character of the active field (no-op when not
    /// editing or the field is empty).
    fn backspace(&mut self) {
        if let Some(text) = self.active_mut() {
            text.pop();
        }
    }

    /// `Tab`: start typing in the name field, or switch to the next
    /// field while already typing.
    fn cycle_field(&mut self) {
        self.editing = Some(match self.editing {
            None => MenuField::Name,
            Some(field) => field.next(),
        });
        self.status = None;
    }

    /// How the password field is drawn: one `*` per character, so
    /// the password itself is never displayed (only its length
    /// leaks, exactly as in most login forms).
    fn password_display(&self) -> String {
        "*".repeat(self.password.chars().count())
    }

    /// The first sign-in field that still needs input, if any:
    /// `Email` when the email is blank, else `Password` when the
    /// password is blank, else `None` (ready to sign in).
    fn missing_login_field(&self) -> Option<MenuField> {
        if self.email.trim().is_empty() {
            Some(MenuField::Email)
        } else if self.password.is_empty() {
            Some(MenuField::Password)
        } else {
            None
        }
    }

    /// The name to publish in signalling: the typed name, or
    /// `fallback` ("Red" for a host, "Black" for a joiner — the same
    /// defaults as the CLI) when the field is blank.
    fn effective_name(&self, fallback: &str) -> String {
        let trimmed = self.name.trim();
        if trimmed.is_empty() {
            fallback.to_string()
        } else {
            trimmed.to_string()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlayerType {
    Human,
    Ai,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppState {
    StartMenu,
    Playing,
    GameOverSummary,
}

struct CheckersApp {
    app_state: AppState,
    red_type: PlayerType,
    black_type: PlayerType,
    game: CheckersGame,
    /// Piece selected by the human (kept on the landing square while
    /// a multi-jump continues).
    selected: Option<(usize, usize)>,
    hover: Option<(usize, usize)>,
    message: Option<String>,
    message_timer: f32,
    /// AI turn hops queued for playback, one every [`AI_HOP_DELAY`].
    ai_hops: VecDeque<((usize, usize), (usize, usize))>,
    ai_timer: f32,
    sounds: sound::BoardSounds,
    /// Destination PNG when [`SCREENSHOT_ENV_VAR`] requested a
    /// screenshot at startup; `None` in normal play.
    screenshot_path: Option<PathBuf>,
    /// Frames drawn so far, used to time the screenshot capture.
    screenshot_frames: u32,
    /// Off-screen image rendered in the previous frame whose PNG
    /// is read back on the next draw — ggez only submits a frame's
    /// GPU commands when the frame ends, so the pixels cannot be
    /// read in the same frame they were drawn.
    pending_screenshot: Option<(graphics::Image, PathBuf)>,
    /// Live WebRTC connection in `--host`/`--join` mode; `None` locally.
    /// When present the far side is a remote human: AI playback, undo
    /// and local restart are disabled (they would desync the boards).
    net: Option<network::Network>,
    /// Persistent network status line ("waiting for opponent…",
    /// "connected to Bob", …), drawn above the help line.
    net_status: Option<String>,
    /// Start-menu text fields (name/session) and typing state.
    menu: MenuState,
    /// STUN/timeout/token settings reused when hosting/joining from
    /// the menu (from the CLI flags, exactly as `--host` uses them).
    net_config: NetConfig,
    /// Receiver for an in-flight menu sign-in (background thread →
    /// `poll_auth`); `Some` exactly while `menu.signing_in` holds.
    auth_rx: Option<std::sync::mpsc::Receiver<Result<chat_firebase::AuthSession, String>>>,
}

impl CheckersApp {
    fn new(
        ctx: &Context,
        net: Option<network::Network>,
        menu: MenuState,
        net_config: NetConfig,
    ) -> CheckersApp {
        // Networked games skip the menu: the host is Red and moves
        // first, the joiner (Black) waits for the host's first hop.
        let (app_state, net_status) = match &net {
            Some(n) => (
                AppState::Playing,
                Some(format!(
                    "Session {} — waiting for opponent… (you are {})",
                    n.session,
                    n.local_color.name()
                )),
            ),
            None => (AppState::StartMenu, None),
        };
        let mut app = CheckersApp {
            app_state,
            red_type: PlayerType::Human,
            black_type: PlayerType::Human,
            game: CheckersGame::new(),
            selected: None,
            hover: None,
            message: None,
            message_timer: 0.0,
            ai_hops: VecDeque::new(),
            ai_timer: 0.0,
            sounds: sound::BoardSounds::new(ctx),
            screenshot_path: screenshot_destination(),
            screenshot_frames: 0,
            pending_screenshot: None,
            net,
            net_status,
            menu,
            net_config,
            auth_rx: None,
        };
        // A screenshot should show a game in progress, not the menu.
        if app.screenshot_path.is_some() {
            app.start_game();
        }
        app
    }

    fn red_is_ai(&self) -> bool {
        self.red_type == PlayerType::Ai
    }

    fn black_is_ai(&self) -> bool {
        self.black_type == PlayerType::Ai
    }

    /// Which way round to draw (and click) the board from this
    /// process's seat: Black at the bottom in a networked game
    /// where we play Black, Red at the bottom otherwise (local
    /// games, and a networked host). Purely presentational — the
    /// logical board and the wire format are unaffected.
    fn board_orientation(&self) -> layout::Orientation {
        layout::Orientation::for_local_color(self.net.as_ref().map(|n| n.local_color))
    }

    /// Whether local input may act now: always locally; in a networked
    /// game only on our colour's turn (the peer's hops arrive via
    /// `poll_network` and are applied without clicking).
    fn is_local_turn(&self) -> bool {
        match &self.net {
            None => true,
            Some(n) => self.game.current_player == n.local_color,
        }
    }

    /// Whether the side to move is computer-controlled and no AI
    /// turn is already being played out. Never in a networked game:
    /// the opponent is the remote human, not the local AI.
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
    }

    /// Enter a networked game launched from the menu: a fresh board
    /// plus the same "waiting for opponent…" status the CLI
    /// `--host`/`--join` path shows. Typing always stops.
    fn enter_network_game(&mut self, net: network::Network) {
        self.menu.editing = None;
        self.net_status = Some(format!(
            "Session {} — waiting for opponent… (you are {})",
            net.session,
            net.local_color.name()
        ));
        self.net = Some(net);
        self.start_game();
    }

    /// `[H]` on the main page: host a new session as Red using the
    /// menu's name field (blank = "Red", as with the CLI) and the
    /// CLI's STUN/timeout/token settings. The generated session
    /// code is printed by `network::host` and shown on the game
    /// screen for the joiner to type.
    fn host_from_menu(&mut self) {
        if self.menu.signing_in {
            self.menu.status =
                Some("Wait for sign-in to finish, then host.".to_string());
            return;
        }
        let name = self.menu.effective_name("Red");
        match network::host(
            &name,
            &self.net_config.stun_servers,
            self.net_config.timeout_secs,
            self.net_config.id_token.clone(),
        ) {
            Ok(net) => self.enter_network_game(net),
            Err(e) => {
                self.menu.status = Some(format!("Could not host a game: {e:#}"));
            }
        }
    }

    /// `[J]` on the main page: join the session typed into the menu
    /// as Black. With an empty session field this only prompts the
    /// user to type one (and focuses the field) instead of starting
    /// a doomed handshake.
    fn join_from_menu(&mut self) {
        if self.menu.signing_in {
            self.menu.status =
                Some("Wait for sign-in to finish, then join.".to_string());
            return;
        }
        let session = self.menu.session.trim().to_string();
        if session.is_empty() {
            self.menu.editing = Some(MenuField::Session);
            self.menu.status =
                Some("Type the host's session code first, then press ENTER or J.".to_string());
            return;
        }
        let name = self.menu.effective_name("Black");
        match network::join(
            &session,
            &name,
            &self.net_config.stun_servers,
            self.net_config.timeout_secs,
            self.net_config.id_token.clone(),
        ) {
            Ok(net) => self.enter_network_game(net),
            Err(e) => {
                self.menu.status = Some(format!("Could not join that session: {e:#}"));
            }
        }
    }

    /// `[L]` on the main page: sign in with the menu's email and
    /// password. The (blocking) Firebase Auth call runs on a
    /// background thread; its result is picked up by `poll_auth`.
    /// With a blank email/password this only focuses the field
    /// that needs typing. A sign-in already in flight makes this
    /// a no-op. Login itself is optional: hosting/joining without
    /// signing in still works, unauthenticated, wherever the
    /// Firestore rules allow it (as before this option existed).
    fn start_sign_in_from_menu(&mut self) {
        if self.auth_rx.is_some() {
            return;
        }
        match self.menu.missing_login_field() {
            Some(MenuField::Email) => {
                self.menu.editing = Some(MenuField::Email);
                self.menu.status =
                    Some("Type your email first, then press ENTER or L.".to_string());
                return;
            }
            Some(MenuField::Password) => {
                self.menu.editing = Some(MenuField::Password);
                self.menu.status =
                    Some("Type your password first, then press ENTER or L.".to_string());
                return;
            }
            _ => {}
        }
        let email = self.menu.email.trim().to_string();
        let password = self.menu.password.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        self.auth_rx = Some(rx);
        self.menu.signing_in = true;
        self.menu.editing = None;
        self.menu.status = Some(format!("Signing in as {email}…"));
        std::thread::spawn(move || {
            let result = sign_in_with_email_blocking(&email, &password)
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
        });
    }

    /// Pick up the background sign-in result, if it has landed. On
    /// success the session's ID token becomes the token the next
    /// host/join uses (`net_config.id_token`, replacing any
    /// `--id-token` value), the login row shows who is signed in,
    /// and the password field is cleared. On failure the typed
    /// password is kept so a typo can be fixed in place.
    fn poll_auth(&mut self) {
        let Some(rx) = self.auth_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(session)) => {
                let who = session
                    .email
                    .clone()
                    .unwrap_or_else(|| self.menu.email.trim().to_string());
                self.net_config.id_token = Some(session.id_token);
                self.menu.signed_in_email = Some(who.clone());
                self.menu.password.clear();
                self.menu.signing_in = false;
                self.menu.status = Some(format!(
                    "Signed in as {who} — token ready (expires in ~{} min); host or join now",
                    session.expires_in_secs / 60
                ));
            }
            Ok(Err(error)) => {
                self.menu.signing_in = false;
                self.menu.status = Some(format!("Sign-in failed: {error}"));
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.auth_rx = Some(rx);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.menu.signing_in = false;
                self.menu.status =
                    Some("Sign-in failed: the sign-in thread ended without a result".to_string());
            }
        }
    }

    /// Destinations the selected piece may hop to: `(square, is_jump)`.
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

    /// Handle a click on `square` during a human turn: move the
    /// selected piece there, select a new piece, or deselect.
    fn click_square(&mut self, square: (usize, usize)) {
        if self.game.must_jump_again() {
            // Only the jumping piece's destinations are clickable.
            if self.destinations().iter().any(|(to, _)| *to == square) {
                self.apply_step(self.selected.unwrap(), square);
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
    }

    /// Play one hop through the core and update feedback (sound,
    /// message, selection, and the jump-to-summary on game over).
    /// A successful hop by our own colour in a networked game is
    /// sent to the peer; remote hops (mover != our colour) are only
    /// replayed locally. Multi-jump hops are sent one by one.
    fn apply_step(&mut self, from: (usize, usize), to: (usize, usize)) {
        let mover = self.game.current_player;
        let Ok(outcome) = self.game.make_step(from, to) else {
            return;
        };
        self.report_step(mover, outcome);
        if let Some(n) = &self.net {
            if mover == n.local_color {
                let _ = n.tx.send(network::format_move(from, to));
            }
        }
    }

    /// Drain pending network messages: sentinels update the status
    /// line; `move …` hops are replayed through the core (an illegal
    /// hop means the boards have desynced — surface it, don't wedge).
    fn poll_network(&mut self) {
        // Collect first, then process: applying a remote hop mutates
        // `self`, which cannot overlap the borrow of `self.net`.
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
            if let Some(peer) = text.strip_prefix("__connected__:") {
                self.net_status = Some(format!("Connected to {peer} — {} to move", self.game.current_player.name()));
                self.message = Some(format!("Connected to {peer}!"));
                self.message_timer = MESSAGE_DURATION;
            } else if text == "__disconnected__" {
                self.net_status = Some("Opponent disconnected — [Esc] to quit".to_string());
            } else if let Some(err) = text.strip_prefix("__error__:") {
                self.net_status = Some(format!("Connection error: {err}"));
            } else if let Some((from, to)) = network::parse_move(&text) {
                let mover = self.game.current_player;
                match self.game.make_step(from, to) {
                    Ok(outcome) => self.report_step(mover, outcome),
                    Err(_) => {
                        self.message = Some("Ignored an out-of-sync move from the opponent".to_string());
                        self.message_timer = MESSAGE_DURATION;
                    }
                }
            }
            // Unknown texts are ignored (forward compatibility).
        }
    }


    /// Feedback/selection bookkeeping for a successful hop.
    fn report_step(&mut self, mover: Color, outcome: StepOutcome) {
        if outcome.captured.is_some() {
            self.sounds.play_capture();
        } else {
            self.sounds.play_step();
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
    }

    /// Queue the AI's whole turn hop by hop for paced playback.
    fn queue_ai_turn(&mut self) {
        let Some(turn) = best_turn(&self.game, self.game.current_player) else {
            return;
        };
        self.ai_hops = turn.path.windows(2).map(|hop| (hop[0], hop[1])).collect();
        self.ai_timer = AI_HOP_DELAY;
    }

    /// Play the next queued AI hop, if its pause has elapsed.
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
        // Undo is local-only: rewinding one board would desync the peer.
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
        }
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

    /// Draws the current screen onto `canvas` (the window, or an
    /// off-screen canvas when capturing a screenshot).
    fn draw_frame(&self, ctx: &mut Context, canvas: &mut graphics::Canvas) -> GameResult {
        match self.app_state {
            AppState::StartMenu => {
                render::draw_menu(ctx, canvas, self.red_is_ai(), self.black_is_ai(), &self.menu)?;
            }
            AppState::Playing => {
                let destinations = self.destinations();
                let view = render::GameView {
                    selected: self.selected,
                    destinations: &destinations,
                    hover: self.hover,
                    red_ai: self.red_is_ai(),
                    black_ai: self.black_is_ai(),
                    message: self.message.as_deref(),
                    net_status: self.net_status.as_deref(),
                    orientation: self.board_orientation(),
                };
                render::draw_game(ctx, canvas, &self.game, &view)?;
            }
            AppState::GameOverSummary => {
                render::draw_game_over(ctx, canvas, &self.game, self.board_orientation())?;
            }
        }
        Ok(())
    }

    /// Renders one frame into an off-screen RGBA image and stashes
    /// it for [`Self::finish_screenshot`] on the next draw. The
    /// read-back must wait a frame: ggez records every canvas of a
    /// frame into one command encoder and submits it as the frame
    /// ends, so reading the image in the same frame would copy
    /// out the still-empty texture. Rendering off-screen (rather
    /// than reading back the window) keeps the capture identical
    /// on windowed and headless (Xvfb) runs.
    fn capture_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some(destination) = self.screenshot_path.take() else {
            return Ok(());
        };
        let mut screen = graphics::ScreenImage::new_raw(
            ctx,
            Some(graphics::ImageFormat::Rgba8UnormSrgb),
            1.0,
            1.0,
            1,
        );
        let image = screen.image(ctx);
        let mut canvas = graphics::Canvas::from_screen_image(ctx, &mut screen, render::window_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)?;
        self.pending_screenshot = Some((image, destination));
        Ok(())
    }

    /// Encodes the previous frame's off-screen image as PNG,
    /// copies it to the requested destination, and quits.
    fn finish_screenshot(&mut self, ctx: &mut Context) -> GameResult {
        let Some((image, destination)) = self.pending_screenshot.take() else {
            return Ok(());
        };
        image.encode(ctx, graphics::ImageEncodingFormat::Png, "/screenshot.png")?;
        copy_screenshot(ctx, &destination)?;
        ctx.request_quit();
        Ok(())
    }
}

/// Short feedback line for a hop, if there is anything to report.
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

/// Output path requested via [`SCREENSHOT_ENV_VAR`], if set non-empty.
fn screenshot_destination() -> Option<PathBuf> {
    std::env::var_os(SCREENSHOT_ENV_VAR)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// Writes the PNG that `Image::encode` stored in ggez's filesystem
/// to the requested destination, creating parent directories as
/// needed, so a missing screenshot fails the run instead of
/// exiting cleanly. Reading it back through `ctx.fs` avoids
/// depending on which platform directory ggez writes to.
fn copy_screenshot(ctx: &Context, destination: &Path) -> GameResult {
    if let Some(parent) = destination.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    let encoded = ctx.fs.read("/screenshot.png")?;
    std::fs::write(destination, encoded)?;
    println!("Screenshot saved to {}", destination.display());
    Ok(())
}

impl EventHandler for CheckersApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let dt = ctx.time.delta().as_secs_f32();
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
            if self.message_timer <= 0.0 {
                self.message = None;
            }
        }
        if self.app_state == AppState::Playing && !self.game.is_game_over() {
            self.update_ai(dt);
        }
        self.poll_network();
        self.poll_auth();
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        if self.pending_screenshot.is_some() {
            return self.finish_screenshot(ctx);
        }
        self.screenshot_frames += 1;
        if self.screenshot_path.is_some() && self.screenshot_frames >= SCREENSHOT_FRAME {
            return self.capture_screenshot(ctx);
        }
        let mut canvas = graphics::Canvas::from_frame(ctx, render::window_bg());
        self.draw_frame(ctx, &mut canvas)?;
        canvas.finish(ctx)
    }

    fn key_down_event(&mut self, ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        match self.app_state {
            AppState::StartMenu => {
                if self.menu.editing.is_some() {
                    // Typing into the name/session field: printable
                    // characters go to the field instead of acting as
                    // menu commands. ENTER confirms the name, moves
                    // email -> password, signs in from the password
                    // field, or joins straight away from the session
                    // field; Tab switches field; Esc just stops typing
                    // (it does not quit).
                    match input.event.logical_key {
                        Key::Named(NamedKey::Escape) => self.menu.editing = None,
                        Key::Named(NamedKey::Enter) => {
                            let field = self.menu.editing.take();
                            match field {
                                Some(MenuField::Email) => {
                                    self.menu.editing = Some(MenuField::Password);
                                }
                                Some(MenuField::Password) => self.start_sign_in_from_menu(),
                                Some(MenuField::Session) => self.join_from_menu(),
                                _ => {}
                            }
                        }
                        Key::Named(NamedKey::Tab) => self.menu.cycle_field(),
                        Key::Named(NamedKey::Backspace) => self.menu.backspace(),
                        Key::Character(ref s) => {
                            for c in s.chars() {
                                self.menu.push_char(c);
                            }
                        }
                        _ => {}
                    }
                } else {
                    match input.event.logical_key {
                        Key::Character(ref s) if s == "1" => self.toggle_red(),
                        Key::Character(ref s) if s == "2" => self.toggle_black(),
                        Key::Character(ref s) if s == "n" || s == "N" => {
                            self.menu.editing = Some(MenuField::Name);
                            self.menu.status = None;
                        }
                        Key::Character(ref s) if s == "s" || s == "S" => {
                            self.menu.editing = Some(MenuField::Session);
                            self.menu.status = None;
                        }
                        Key::Character(ref s) if s == "e" || s == "E" => {
                            self.menu.editing = Some(MenuField::Email);
                            self.menu.status = None;
                        }
                        Key::Character(ref s) if s == "p" || s == "P" => {
                            self.menu.editing = Some(MenuField::Password);
                            self.menu.status = None;
                        }
                        Key::Character(ref s) if s == "l" || s == "L" => {
                            self.start_sign_in_from_menu()
                        }
                        Key::Character(ref s) if s == "h" || s == "H" => self.host_from_menu(),
                        Key::Character(ref s) if s == "j" || s == "J" => self.join_from_menu(),
                        Key::Named(NamedKey::Tab) => self.menu.cycle_field(),
                        Key::Named(NamedKey::Enter) => self.start_game(),
                        Key::Named(NamedKey::Escape) => ctx.request_quit(),
                        Key::Character(ref s) if s == "q" || s == "Q" => ctx.request_quit(),
                        _ => {}
                    }
                }
            }
            AppState::Playing => match input.event.logical_key {
                // In a networked game Esc/Q quits outright (going to the
                // menu would strand the peer mid-game); Space/U are
                // inert because both call guarded local-only paths.
                Key::Named(NamedKey::Escape) => {
                    if self.net.is_some() { ctx.request_quit() } else { self.go_to_menu() }
                }
                Key::Character(ref s) if s == "q" || s == "Q" => {
                    if self.net.is_some() { ctx.request_quit() } else { self.go_to_menu() }
                }
                Key::Character(ref s) if s == " " && self.net.is_none() => self.start_game(),
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
                _ => {}
            },
            AppState::GameOverSummary => match input.event.logical_key {
                Key::Character(ref s) if s == "r" || s == "R" || s == " " => {
                    if self.net.is_none() { self.start_game() }
                }
                Key::Character(ref s) if s == "m" || s == "M" => {
                    if self.net.is_some() { ctx.request_quit() } else { self.go_to_menu() }
                }
                Key::Named(NamedKey::Escape) => {
                    if self.net.is_some() { ctx.request_quit() } else { self.go_to_menu() }
                }
                Key::Character(ref s) if s == "u" || s == "U" => self.undo(),
                _ => {}
            },
        }
        Ok(())
    }

    fn mouse_button_down_event(
        &mut self,
        _ctx: &mut Context,
        button: MouseButton,
        x: f32,
        y: f32,
    ) -> GameResult {
        // Main-menu clicks: a field row selects it for typing, the
        // host/join/local-start rows act immediately, and a click
        // anywhere else just stops typing.
        if self.app_state == AppState::StartMenu {
            if button == MouseButton::Left {
                match layout::menu_hit((x, y)) {
                    Some(layout::MenuHit::Name) => {
                        self.menu.editing = Some(MenuField::Name);
                        self.menu.status = None;
                    }
                    Some(layout::MenuHit::Session) => {
                        self.menu.editing = Some(MenuField::Session);
                        self.menu.status = None;
                    }
                    Some(layout::MenuHit::Email) => {
                        self.menu.editing = Some(MenuField::Email);
                        self.menu.status = None;
                    }
                    Some(layout::MenuHit::Password) => {
                        self.menu.editing = Some(MenuField::Password);
                        self.menu.status = None;
                    }
                    Some(layout::MenuHit::Login) => self.start_sign_in_from_menu(),
                    Some(layout::MenuHit::Host) => self.host_from_menu(),
                    Some(layout::MenuHit::Join) => self.join_from_menu(),
                    Some(layout::MenuHit::StartLocal) => {
                        self.menu.editing = None;
                        self.start_game();
                    }
                    None => self.menu.editing = None,
                }
            }
            return Ok(());
        }
        if self.app_state != AppState::Playing
            || self.ai_to_move()
            || !self.is_local_turn()
            || !self.ai_hops.is_empty()
            || self.game.is_game_over()
        {
            return Ok(());
        }
        if button == MouseButton::Left
            && let Some(square) = layout::hit_test_oriented((x, y), self.board_orientation())
        {
            self.click_square(square);
        }
        Ok(())
    }

    fn mouse_motion_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
        _dx: f32,
        _dy: f32,
    ) -> GameResult {
        self.hover = if self.app_state == AppState::Playing {
            layout::hit_test_oriented((x, y), self.board_orientation())
        } else {
            None
        };
        Ok(())
    }
}

impl CheckersApp {
    fn go_to_menu(&mut self) {
        self.selected = None;
        self.ai_hops.clear();
        self.ai_timer = 0.0;
        self.menu.editing = None;
        self.app_state = AppState::StartMenu;
    }
}

pub fn main() -> GameResult {
    let mut cli = Cli::parse();
    // CLI email/password sign-in: with `--host`/`--join` (which skip
    // the menu) both credentials sign in *before* the handshake
    // starts and the resulting ID token replaces any `--id-token`;
    // a failed sign-in is fatal here rather than silently falling
    // back to unauthenticated signalling the user did not ask for.
    // Without `--host`/`--join` the credentials only pre-fill the
    // menu fields below. Exactly one half is always an error in
    // the host/join case, so a stray FIREBASE_EMAIL in the
    // environment cannot be silently ignored there.
    let mut signed_in_email: Option<String> = None;
    if cli.host || cli.join.is_some() {
        match (&cli.email, &cli.password) {
            (Some(email), Some(password)) => {
                match sign_in_with_email_blocking(email, password) {
                    Ok(session) => {
                        println!("Signed in as {} — using its ID token for signalling.", session.email.as_deref().unwrap_or(email));
                        signed_in_email =
                            Some(session.email.clone().unwrap_or_else(|| email.clone()));
                        cli.id_token = Some(session.id_token);
                    }
                    Err(e) => {
                        eprintln!("error: sign-in failed: {e:#}");
                        std::process::exit(2);
                    }
                }
            }
            (None, None) => {}
            _ => {
                eprintln!("error: --email and --password must be given together to sign in");
                std::process::exit(2);
            }
        }
    }
    let net = match cli.network() {
        Some(Ok(n)) => Some(n),
        Some(Err(e)) => {
            eprintln!("error: {e:#}");
            std::process::exit(2);
        }
        None => None,
    };
    let cb = ContextBuilder::new("checkers", "ggez")
        .window_setup(ggez::conf::WindowSetup::default().title("Checkers"))
        .window_mode(
            ggez::conf::WindowMode::default()
                .dimensions(layout::WINDOW_WIDTH, layout::WINDOW_HEIGHT),
        );
    let (ctx, event_loop) = cb.build()?;
    // The menu's fields start from any `--name`/`--join`/
    // `--email`/`--password` values (the `--host`/`--join` network
    // game itself skips the menu, as before); the network settings
    // are kept so hosting/joining from the menu uses the same STUN
    // servers, timeout and ID token (a menu sign-in later replaces
    // the token). `signed_in_email` is only set on the CLI
    // sign-in path above, which skips the menu — it is carried
    // into the menu state for completeness if the play ever came
    // back to it.
    let mut menu = MenuState::new(
        cli.name.clone().unwrap_or_default(),
        cli.join.clone().unwrap_or_default(),
    );
    menu.email = cli.email.clone().unwrap_or_default();
    menu.password = cli.password.clone().unwrap_or_default();
    menu.signed_in_email = signed_in_email;
    if cli.id_token.is_some() && menu.signed_in_email.is_none() {
        menu.status = Some(
            "Firebase ID token supplied (--id-token/$FIREBASE_ID_TOKEN) — host/join will use it"
                .to_string(),
        );
    }
    let net_config = NetConfig {
        stun_servers: cli.stun_servers.clone(),
        timeout_secs: cli.timeout_secs,
        id_token: cli.id_token.clone(),
    };
    let app = CheckersApp::new(&ctx, net, menu, net_config);
    event::run(ctx, event_loop, app)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typing(field: MenuField) -> MenuState {
        let mut menu = MenuState::new(String::new(), String::new());
        menu.editing = Some(field);
        menu
    }

    #[test]
    fn name_field_accepts_printable_text_including_spaces() {
        let mut menu = typing(MenuField::Name);
        for c in "Alice Smith".chars() {
            assert!(menu.push_char(c), "{c:?}");
        }
        assert_eq!(menu.name, "Alice Smith");
    }

    #[test]
    fn session_field_accepts_only_session_characters() {
        let mut menu = typing(MenuField::Session);
        for c in "checkers_ABC123".chars() {
            assert!(menu.push_char(c), "{c:?}");
        }
        // Spaces, slashes and punctuation can never be session codes.
        for c in [' ', '/', '.', '@'] {
            assert!(!menu.push_char(c), "{c:?}");
        }
        assert_eq!(menu.session, "checkers_ABC123");
    }

    #[test]
    fn typing_is_rejected_when_no_field_is_active_or_past_the_cap() {
        let mut idle = MenuState::new(String::new(), String::new());
        assert!(!idle.push_char('a'));
        assert_eq!(idle.name, "");

        let mut menu = typing(MenuField::Name);
        for _ in 0..MENU_NAME_MAX_CHARS {
            assert!(menu.push_char('x'));
        }
        assert!(!menu.push_char('x'));
        assert_eq!(menu.name.chars().count(), MENU_NAME_MAX_CHARS);
        // Control characters are never accepted either.
        assert!(!menu.push_char('\n'));
    }

    #[test]
    fn backspace_edits_only_the_active_field_and_is_safe_when_empty() {
        let mut menu = MenuState::new("Al".to_string(), "checkers_X".to_string());
        menu.backspace(); // not editing: no-op
        assert_eq!(menu.name, "Al");

        menu.editing = Some(MenuField::Session);
        menu.backspace();
        assert_eq!(menu.session, "checkers_");

        menu.editing = Some(MenuField::Name);
        menu.backspace();
        menu.backspace();
        menu.backspace(); // empty: still a safe no-op
        assert_eq!(menu.name, "");
    }

    #[test]
    fn tab_cycles_through_all_fields_in_display_order() {
        let mut menu = MenuState::new(String::new(), String::new());
        for expected in [
            MenuField::Name,
            MenuField::Email,
            MenuField::Password,
            MenuField::Session,
            MenuField::Name,
        ] {
            menu.cycle_field();
            assert_eq!(menu.editing, Some(expected));
        }
        assert_eq!(MenuField::Name.next(), MenuField::Email);
        assert_eq!(MenuField::Email.next(), MenuField::Password);
        assert_eq!(MenuField::Password.next(), MenuField::Session);
        assert_eq!(MenuField::Session.next(), MenuField::Name);
    }

    #[test]
    fn email_field_rejects_whitespace_but_accepts_an_address() {
        let mut menu = typing(MenuField::Email);
        for c in "alice+dev@example.co.uk".chars() {
            assert!(menu.push_char(c), "{c:?}");
        }
        assert!(!menu.push_char(' '));
        assert!(!menu.push_char('\t'));
        assert_eq!(menu.email, "alice+dev@example.co.uk");
    }

    #[test]
    fn password_field_accepts_spaces_and_symbols_and_displays_masked() {
        let mut menu = typing(MenuField::Password);
        for c in "p@ss phrase!1".chars() {
            assert!(menu.push_char(c), "{c:?}");
        }
        assert_eq!(menu.password, "p@ss phrase!1");
        // The on-screen form is only stars: the password itself
        // must never be what the menu draws (or logs).
        assert_eq!(menu.password_display(), "*************");
        assert!(!menu.password_display().contains("p@ss"));
    }

    #[test]
    fn missing_login_field_reports_the_first_blank_credential() {
        let mut menu = MenuState::new(String::new(), String::new());
        assert_eq!(menu.missing_login_field(), Some(MenuField::Email));
        menu.email = "  ".to_string();
        assert_eq!(menu.missing_login_field(), Some(MenuField::Email));
        menu.email = "alice@example.com".to_string();
        assert_eq!(menu.missing_login_field(), Some(MenuField::Password));
        menu.password = "secret1".to_string();
        assert_eq!(menu.missing_login_field(), None);
    }

    #[test]
    fn effective_name_falls_back_when_blank() {
        let mut menu = MenuState::new("  ".to_string(), String::new());
        assert_eq!(menu.effective_name("Red"), "Red");
        assert_eq!(menu.effective_name("Black"), "Black");
        menu.name = "  Bob ".to_string();
        assert_eq!(menu.effective_name("Red"), "Bob");
    }

    #[test]
    fn menu_rows_hit_test_where_they_are_drawn() {
        // Each reported row centre hits its own row (the same y
        // constants `render::draw_menu` draws at).
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_NAME_Y)),
            Some(layout::MenuHit::Name)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_EMAIL_Y)),
            Some(layout::MenuHit::Email)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_PASSWORD_Y)),
            Some(layout::MenuHit::Password)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_LOGIN_Y)),
            Some(layout::MenuHit::Login)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_SESSION_Y)),
            Some(layout::MenuHit::Session)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_HOST_Y)),
            Some(layout::MenuHit::Host)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_JOIN_Y)),
            Some(layout::MenuHit::Join)
        );
        assert_eq!(
            layout::menu_hit((440.0, layout::MENU_START_Y)),
            Some(layout::MenuHit::StartLocal)
        );
        // The keyboard-only toggle rows and off-window points miss.
        assert_eq!(layout::menu_hit((440.0, layout::MENU_RED_Y)), None);
        assert_eq!(layout::menu_hit((10.0, layout::MENU_HOST_Y)), None);
    }
}
