//! `chat_firebase_gui` — an egui GUI built on the `chat_firebase` library.
//!
//! The windowed counterpart of the CLI in `../src/main.rs` (`chat_firebase`):
//! sign in with Firebase Auth (email/password, sign-up, or anonymous),
//! pick or enter a Firestore chat room, read its messages, and send new
//! ones — over the same REST client the CLI uses (`FirestoreClient`).
//!
//! Two things the CLI cannot do are the point of this window:
//!
//! - **The token expiration time is always on screen.** The auth panel
//!   shows the wall-clock expiry of the current ID token (UTC) and a
//!   live countdown of the time remaining. The line turns orange
//!   within 15 minutes of expiry and red once expired.
//! - **Tokens rotate automatically.** Firebase ID tokens live about an
//!   hour. When the remaining lifetime drops to 15 minutes or less,
//!   the GUI exchanges the stored refresh token for a fresh ID token
//!   in the background (`FirestoreClient::refresh_session`) and adopts
//!   the new expiry — no re-sign-in, no restart. A manual **Refresh
//!   token** button is there too.
//!
//! ```sh
//! cargo run -p chat_firebase_gui              # egui window (from rust/chat_firebase)
//! cargo run -p chat_firebase_gui -- --check   # print the resolved config once; exit 1 if invalid
//! ```
//!
//! All blocking work (sign-in, token refresh, room/message loads,
//! sending) runs on background threads whose results the window polls
//! each frame, so the UI never freezes while waiting on the network.
//! Unlike the demo binary it needs a display and the system libraries
//! eframe's native backend links against (see `README.MD` in this
//! directory); `--check`/`--help` need neither.
//!
//! The screen state (`ChatFirebaseGuiApp`), the active session with
//! its computed expiry (`ActiveSession`), and the pure token helpers
//! (expiry/remaining/refresh-threshold formatting) are kept separate
//! from egui drawing and are covered by unit tests that need no
//! display and no network, mirroring the `p2p_chat_gui` split.

use chat_firebase::{
    AuthSession, ChatMessage, ChatRoom, FirebaseConfig, FirestoreClient, DEFAULT_ROOM,
};
use chrono::{DateTime, TimeDelta, Utc};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// How many recent events the window keeps in its event log.
const MAX_LOG_LINES: usize = 6;
/// How many messages of the current room to load at once.
const MESSAGE_LIMIT: i64 = 200;
/// How often the current room's messages are reloaded in the
/// background while signed in (so other clients' messages appear).
const MESSAGE_POLL_INTERVAL: Duration = Duration::from_secs(5);
/// Remaining token lifetime at (or below) which the token is rotated:
/// 15 minutes. The requirement: "rotate tokens once 15 minutes away
/// from expiring".
const REFRESH_THRESHOLD_SECS: i64 = 15 * 60;
/// Minimum gap between automatic refresh attempts, so a failing
/// refresh endpoint is retried politely instead of every frame.
const REFRESH_RETRY_DELAY: Duration = Duration::from_secs(30);
/// How often the window repaints while open (so the token countdown
/// ticks and background results land promptly).
const UI_REPAINT_DELAY: Duration = Duration::from_secs(1);

/// Wall-clock instant at which a token obtained at `obtained_at`
/// expires, given its lifetime in seconds (Firebase ID tokens: ~3600).
fn compute_expiry(obtained_at: DateTime<Utc>, expires_in_secs: u64) -> DateTime<Utc> {
    obtained_at + TimeDelta::seconds(expires_in_secs as i64)
}

/// Whole seconds until `expires_at` as seen at `now` (negative once
/// the token has expired).
fn remaining_secs(expires_at: DateTime<Utc>, now: DateTime<Utc>) -> i64 {
    (expires_at - now).num_seconds()
}

/// Whether a token with `remaining` seconds of lifetime left should
/// be rotated now: at or below the 15-minute threshold (an already
/// expired token qualifies too — refreshing is how it is recovered).
fn needs_refresh(remaining: i64) -> bool {
    remaining <= REFRESH_THRESHOLD_SECS
}

/// `3661` -> `"1h 01m"`, `754` -> `"12m 34s"`, `45` -> `"45s"`.
/// Only called with non-negative values (see [`format_remaining`]).
fn format_duration_positive(secs: i64) -> String {
    if secs >= 3600 {
        format!("{}h {:02}m", secs / 3600, (secs % 3600) / 60)
    } else if secs >= 60 {
        format!("{}m {:02}s", secs / 60, secs % 60)
    } else {
        format!("{secs}s")
    }
}

/// Human remaining-time text: `"42m 17s"` while valid,
/// `"expired 3m 12s ago"` once past expiry.
fn format_remaining(remaining: i64) -> String {
    if remaining < 0 {
        format!("expired {} ago", format_duration_positive(-remaining))
    } else {
        format_duration_positive(remaining)
    }
}

/// `HH:MM:SS` clock text (UTC) for the on-screen expiration time.
fn format_clock(instant: DateTime<Utc>) -> String {
    instant.format("%H:%M:%S").to_string()
}

/// Which sign-in operation the auth buttons start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AuthAction {
    SignIn,
    SignUp,
    Anonymous,
}

/// A signed-in session plus the wall-clock instant its ID token
/// expires. The expiry is derived once, when the session is adopted
/// (`obtained_at + expires_in_secs`), so every frame can show the
/// same expiration time and a shrinking countdown.
#[derive(Debug, Clone)]
struct ActiveSession {
    session: AuthSession,
    expires_at: DateTime<Utc>,
}

impl ActiveSession {
    fn from_session(session: AuthSession, obtained_at: DateTime<Utc>) -> Self {
        let expires_at = compute_expiry(obtained_at, session.expires_in_secs);
        Self {
            session,
            expires_at,
        }
    }

    /// Seconds of ID-token lifetime left at `now` (negative if expired).
    fn remaining_secs(&self, now: DateTime<Utc>) -> i64 {
        remaining_secs(self.expires_at, now)
    }

    /// Whether the token should be rotated at `now` (15 min or less left).
    fn needs_refresh(&self, now: DateTime<Utc>) -> bool {
        needs_refresh(self.remaining_secs(now))
    }
}

/// State behind the Firebase chat window.
///
/// Holds the Firebase config, the sign-in form fields, the active
/// session (with its token expiry), the chat state (username, rooms,
/// messages, draft), and the result channels of any background
/// operation in flight. Action methods (`start_sign_in`,
/// `start_load_messages`, `send_current`, `check_token_refresh`, ...)
/// do not touch egui, which keeps them unit-testable without a
/// display or network; `eframe::App::ui` only draws this state,
/// forwards widget events to it, and polls the background channels.
struct ChatFirebaseGuiApp {
    config: FirebaseConfig,
    // Sign-in form.
    email: String,
    password: String,
    // Active session (None while signed out).
    session: Option<ActiveSession>,
    // Chat.
    username: String,
    rooms: Vec<ChatRoom>,
    selected_room: String,
    new_room: String,
    messages: Vec<ChatMessage>,
    draft: String,
    // Background-operation result channels (polled in `show`).
    auth_rx: Option<Receiver<Result<AuthSession, String>>>,
    refresh_rx: Option<Receiver<Result<AuthSession, String>>>,
    rooms_rx: Option<Receiver<Result<Vec<ChatRoom>, String>>>,
    messages_rx: Option<Receiver<Result<Vec<ChatMessage>, String>>>,
    send_rx: Option<Receiver<Result<ChatMessage, String>>>,
    // Throttles: last automatic message reload and last refresh attempt.
    last_message_poll: Instant,
    last_refresh_attempt: Option<Instant>,
    log: Vec<String>,
}

impl ChatFirebaseGuiApp {
    /// A fresh window state: signed out, nothing in flight, config
    /// resolved from the environment/defaults (the same resolution
    /// the CLI's `show-config` prints). Starting the app performs no
    /// network I/O, so tests can construct one freely.
    fn empty() -> Self {
        ChatFirebaseGuiApp {
            config: FirebaseConfig::from_env(),
            email: String::new(),
            password: String::new(),
            session: None,
            username: String::new(),
            rooms: Vec::new(),
            selected_room: DEFAULT_ROOM.to_string(),
            new_room: String::new(),
            messages: Vec::new(),
            draft: String::new(),
            auth_rx: None,
            refresh_rx: None,
            rooms_rx: None,
            messages_rx: None,
            send_rx: None,
            last_message_poll: Instant::now(),
            last_refresh_attempt: None,
            log: Vec::new(),
        }
    }

    fn is_signed_in(&self) -> bool {
        self.session.is_some()
    }

    /// Sign-in/up/anonymous buttons are offered while no auth or
    /// refresh operation is in flight.
    fn can_sign_in(&self) -> bool {
        self.auth_rx.is_none() && self.refresh_rx.is_none()
    }

    /// **Refresh token** is offered while signed in with a refresh
    /// token available and no refresh already running.
    fn can_refresh_now(&self) -> bool {
        self.refresh_rx.is_none()
            && matches!(self.session.as_ref(), Some(active) if active.session.refresh_token.is_some())
    }

    /// **Send** needs a session, no send already in flight, a
    /// non-blank username, and non-blank draft text (the library
    /// would reject blank values anyway; the button avoids the
    /// pointless round-trip).
    fn can_send(&self) -> bool {
        self.is_signed_in()
            && self.send_rx.is_none()
            && !self.username.trim().is_empty()
            && !self.draft.trim().is_empty()
    }

    /// One-line status for the top of the window.
    fn status_text(&self) -> String {
        if self.auth_rx.is_some() {
            return "Signing in…".to_string();
        }
        match &self.session {
            Some(active) => {
                let who = active.session.email.as_deref().unwrap_or("anonymous user");
                format!("Signed in as {who} — chatting in #{}", self.selected_room)
            }
            None => "Not signed in — sign in below to chat.".to_string(),
        }
    }

    /// The on-screen token expiration line: expiry clock time (UTC)
    /// plus the live countdown, with a "(refreshing…)" suffix while a
    /// rotation is in flight. Empty-ish guidance while signed out.
    fn token_line(&self, now: DateTime<Utc>) -> String {
        match &self.session {
            None => "No active token — sign in to get one.".to_string(),
            Some(active) => {
                let clock = format_clock(active.expires_at);
                let raw = active.remaining_secs(now);
                let body = if raw < 0 {
                    format!("Token expired at {clock} UTC — {}", format_remaining(raw))
                } else {
                    format!(
                        "Token expires at {clock} UTC — {} remaining",
                        format_remaining(raw)
                    )
                };
                if self.refresh_rx.is_some() {
                    format!("{body} (refreshing…)")
                } else {
                    body
                }
            }
        }
    }

    fn log(&mut self, message: String) {
        self.log.push(message);
        let excess = self.log.len().saturating_sub(MAX_LOG_LINES);
        if excess > 0 {
            self.log.drain(..excess);
        }
    }

    /// Adopts a freshly obtained session, freezing its token expiry
    /// from `obtained_at` and the session's stated lifetime.
    fn adopt_session(&mut self, session: AuthSession, obtained_at: DateTime<Utc>) {
        self.session = Some(ActiveSession::from_session(session, obtained_at));
    }

    /// Discards the session locally (no server call: the ID token is
    /// simply forgotten) and drops any in-flight results.
    fn sign_out(&mut self) {
        self.session = None;
        self.messages.clear();
        self.auth_rx = None;
        self.refresh_rx = None;
        self.rooms_rx = None;
        self.messages_rx = None;
        self.send_rx = None;
        self.last_refresh_attempt = None;
        self.log("signed out — token discarded".to_string());
    }

    /// Starts a sign-in/up/anonymous operation in the background.
    /// A no-op while another auth operation is in flight.
    fn start_sign_in(&mut self, action: AuthAction) {
        if !self.can_sign_in() {
            return;
        }
        let config = self.config.clone();
        let email = self.email.clone();
        let password = self.password.clone();
        // Built before the spawn: `email` moves into the thread closure.
        let note = match action {
            AuthAction::SignIn => format!("signing in as {}…", email.trim()),
            AuthAction::SignUp => format!("creating account for {}…", email.trim()),
            AuthAction::Anonymous => "signing in anonymously…".to_string(),
        };
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<AuthSession, String> {
                let mut client = FirestoreClient::new(config).map_err(|error| error.to_string())?;
                let session = match action {
                    AuthAction::SignIn => client.sign_in_with_email(&email, &password),
                    AuthAction::SignUp => client.sign_up_with_email(&email, &password),
                    AuthAction::Anonymous => client.sign_in_anonymously(),
                };
                session.map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
        self.log(note);
    }

    /// Starts exchanging `refresh_token` for a fresh ID token in the
    /// background. A no-op while a refresh is already running.
    fn start_refresh(&mut self, refresh_token: String) {
        if self.refresh_rx.is_some() {
            return;
        }
        let config = self.config.clone();
        let (tx, rx) = channel();
        self.refresh_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<AuthSession, String> {
                let mut client = FirestoreClient::new(config).map_err(|error| error.to_string())?;
                client
                    .refresh_session(&refresh_token)
                    .map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
    }

    /// Rotates the token if it is within the 15-minute threshold of
    /// expiring (and a refresh token is available, and the last
    /// attempt was at least [`REFRESH_RETRY_DELAY`] ago). Called once
    /// per frame; the guards make repeated calls harmless no-ops
    /// until a rotation is actually due.
    fn check_token_refresh(&mut self, now: DateTime<Utc>) {
        if self.refresh_rx.is_some() {
            return;
        }
        let Some(active) = &self.session else {
            return;
        };
        if !active.needs_refresh(now) {
            return;
        }
        if let Some(last) = self.last_refresh_attempt {
            if last.elapsed() < REFRESH_RETRY_DELAY {
                return;
            }
        }
        let Some(refresh_token) = active.session.refresh_token.clone() else {
            // Nothing to rotate with (e.g. a pasted ID token): the
            // user must sign in again once it expires. Stay quiet;
            // the token line shows the countdown turning red.
            return;
        };
        self.last_refresh_attempt = Some(Instant::now());
        self.start_refresh(refresh_token);
        self.log("token within 15 minutes of expiry — refreshing…".to_string());
    }

    /// **Refresh token** button: rotates immediately, regardless of
    /// the remaining lifetime (still one at a time).
    fn refresh_now(&mut self) {
        let refresh_token = match &self.session {
            Some(active) => active.session.refresh_token.clone(),
            None => None,
        };
        match refresh_token {
            Some(token) => {
                self.start_refresh(token);
                self.log("refreshing token…".to_string());
            }
            None => self.log("no refresh token available — sign in again".to_string()),
        }
    }

    /// Loads the room list in the background (needs a session).
    fn start_load_rooms(&mut self) {
        if self.rooms_rx.is_some() {
            return;
        }
        let Some(session) = self.session.as_ref().map(|active| active.session.clone()) else {
            return;
        };
        let config = self.config.clone();
        let (tx, rx) = channel();
        self.rooms_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<Vec<ChatRoom>, String> {
                let client = FirestoreClient::new(config)
                    .map_err(|error| error.to_string())?
                    .with_session(&session);
                client.list_rooms().map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
    }

    /// Loads the selected room's messages in the background.
    fn start_load_messages(&mut self) {
        if self.messages_rx.is_some() || self.selected_room.trim().is_empty() {
            return;
        }
        let Some(session) = self.session.as_ref().map(|active| active.session.clone()) else {
            return;
        };
        let config = self.config.clone();
        let room = self.selected_room.clone();
        let (tx, rx) = channel();
        self.messages_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<Vec<ChatMessage>, String> {
                let client = FirestoreClient::new(config)
                    .map_err(|error| error.to_string())?
                    .with_session(&session);
                client
                    .list_messages(&room, MESSAGE_LIMIT)
                    .map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
    }

    /// Sends the draft as the current username to the selected room
    /// in the background. The library creates the room on first send,
    /// exactly like the CLI's `send`.
    fn send_current(&mut self) {
        if !self.can_send() {
            return;
        }
        let Some(session) = self.session.as_ref().map(|active| active.session.clone()) else {
            return;
        };
        let config = self.config.clone();
        let room = self.selected_room.clone();
        let sender = self.username.clone();
        let text = self.draft.clone();
        let (tx, rx) = channel();
        self.send_rx = Some(rx);
        // Logged before the spawn: `room` moves into the thread closure.
        self.log(format!("sending to #{room}…"));
        std::thread::spawn(move || {
            let result = (|| -> Result<ChatMessage, String> {
                let client = FirestoreClient::new(config)
                    .map_err(|error| error.to_string())?
                    .with_session(&session);
                client
                    .send_message(&room, &sender, &text)
                    .map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
    }

    /// Takes the sign-in thread's result, if it has landed. On
    /// success the session (and its expiry) is adopted and the room
    /// list + current room's messages load right away.
    fn poll_auth(&mut self) {
        let Some(rx) = self.auth_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(session)) => {
                let who = session
                    .email
                    .clone()
                    .unwrap_or_else(|| "anonymous user".to_string());
                self.adopt_session(session, Utc::now());
                self.last_refresh_attempt = None;
                self.log(format!("signed in as {who}"));
                self.start_load_rooms();
                self.start_load_messages();
            }
            Ok(Err(error)) => self.log(format!("sign-in failed: {error}")),
            Err(TryRecvError::Empty) => self.auth_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("sign-in ended without a result".to_string())
            }
        }
    }

    /// Takes the token-refresh thread's result, if it has landed.
    /// On success the fresh session replaces the old one — new ID
    /// token, new expiry; the chat simply continues.
    fn poll_refresh(&mut self) {
        let Some(rx) = self.refresh_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(session)) => {
                self.adopt_session(session, Utc::now());
                let clock = self
                    .session
                    .as_ref()
                    .map(|active| format_clock(active.expires_at));
                match clock {
                    Some(clock) => self.log(format!("token refreshed — new expiry {clock} UTC")),
                    None => self.log("token refreshed".to_string()),
                }
            }
            Ok(Err(error)) => {
                self.log(format!("token refresh failed: {error}"));
                // Retry is throttled by `last_refresh_attempt`.
            }
            Err(TryRecvError::Empty) => self.refresh_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("token refresh ended without a result".to_string())
            }
        }
    }

    /// Takes the room-list thread's result, if it has landed.
    fn poll_rooms(&mut self) {
        let Some(rx) = self.rooms_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(rooms)) => {
                let count = rooms.len();
                self.rooms = rooms;
                self.log(format!(
                    "{count} room{} loaded",
                    if count == 1 { "" } else { "s" }
                ));
            }
            Ok(Err(error)) => self.log(format!("could not list rooms: {error}")),
            Err(TryRecvError::Empty) => self.rooms_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("room list ended without a result".to_string())
            }
        }
    }

    /// Takes the message-load thread's result, if it has landed.
    fn poll_messages(&mut self) {
        let Some(rx) = self.messages_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(messages)) => self.messages = messages,
            Ok(Err(error)) => self.log(format!("could not load messages: {error}")),
            Err(TryRecvError::Empty) => self.messages_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("message load ended without a result".to_string())
            }
        }
    }

    /// Takes the send thread's result, if it has landed. On success
    /// the draft clears and the room reloads so the new line shows.
    fn poll_send(&mut self) {
        let Some(rx) = self.send_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(_sent)) => {
                self.draft.clear();
                self.log("message sent".to_string());
                self.start_load_messages();
            }
            Ok(Err(error)) => self.log(format!("could not send message: {error}")),
            Err(TryRecvError::Empty) => self.send_rx = Some(rx),
            Err(TryRecvError::Disconnected) => self.log("send ended without a result".to_string()),
        }
    }

    /// Polls every background channel (called once per frame).
    fn poll_background(&mut self) {
        self.poll_auth();
        self.poll_refresh();
        self.poll_rooms();
        self.poll_messages();
        self.poll_send();
    }

    /// Reloads the current room's messages every
    /// [`MESSAGE_POLL_INTERVAL`] while signed in, so messages from
    /// other clients appear without pressing anything.
    fn poll_messages_if_due(&mut self) {
        if !self.is_signed_in() || self.messages_rx.is_some() {
            return;
        }
        if self.last_message_poll.elapsed() >= MESSAGE_POLL_INTERVAL {
            self.last_message_poll = Instant::now();
            self.start_load_messages();
        }
    }

    /// Draws the whole window content into `ui` (called from `App::ui`).
    fn show(&mut self, ui: &mut egui::Ui) {
        // Keep the window repainting about once a second: the token
        // countdown ticks, background results land promptly, and the
        // 15-minute auto-refresh check runs regularly.
        ui.ctx().request_repaint_after(UI_REPAINT_DELAY);
        self.poll_background();
        let now = Utc::now();
        self.check_token_refresh(now);
        self.poll_messages_if_due();

        // Panels (rather than one nested flow) bound each region: the
        // message ScrollArea in the central panel takes the remaining
        // window space, so it scrolls instead of growing the layout.
        egui::Panel::top("chat_firebase_header").show(ui, |ui| self.show_auth_panel(ui, now));
        egui::Panel::left("chat_firebase_rooms_panel")
            .default_size(190.0)
            .show(ui, |ui| self.show_rooms_panel(ui));
        egui::Panel::bottom("chat_firebase_composer").show(ui, |ui| self.show_composer(ui));
        egui::CentralPanel::default().show(ui, |ui| self.show_messages(ui));
    }

    /// Header: title, status, sign-in form (or signed-in identity),
    /// the on-screen token expiration line, and the username field.
    fn show_auth_panel(&mut self, ui: &mut egui::Ui, now: DateTime<Utc>) {
        ui.heading("Firebase Chat");
        ui.label(
            "Cloud Firestore chat (same REST client as the chat_firebase \
             CLI) with Firebase Auth. ID tokens live ~1 hour; this window \
             shows when yours expires and rotates it automatically.",
        );
        ui.label(egui::RichText::new(self.status_text()).strong());

        if self.is_signed_in() {
            let (who, uid) = match &self.session {
                Some(active) => (
                    active
                        .session
                        .email
                        .clone()
                        .unwrap_or_else(|| "anonymous user".to_string()),
                    active.session.local_id.clone(),
                ),
                None => (String::new(), String::new()),
            };
            ui.horizontal(|ui| {
                ui.label(format!("Signed in as {who} (uid {uid})"));
                if ui.button("Sign out").clicked() {
                    self.sign_out();
                }
                if ui
                    .add_enabled(self.can_refresh_now(), egui::Button::new("⟳ Refresh token"))
                    .clicked()
                {
                    self.refresh_now();
                }
            });
        } else {
            ui.horizontal(|ui| {
                ui.label("Email:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.email)
                        .desired_width(220.0)
                        .hint_text("you@example.com"),
                );
                ui.label("Password:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.password)
                        .desired_width(180.0)
                        .hint_text("password")
                        .password(true),
                );
            });
            ui.horizontal(|ui| {
                let enabled = self.can_sign_in()
                    && !self.email.trim().is_empty()
                    && !self.password.trim().is_empty();
                if ui
                    .add_enabled(enabled, egui::Button::new("🔑 Sign in"))
                    .clicked()
                {
                    self.start_sign_in(AuthAction::SignIn);
                }
                if ui
                    .add_enabled(enabled, egui::Button::new("✨ Sign up"))
                    .clicked()
                {
                    self.start_sign_in(AuthAction::SignUp);
                }
                if ui
                    .add_enabled(
                        self.can_sign_in(),
                        egui::Button::new("👤 Sign in anonymously"),
                    )
                    .clicked()
                {
                    self.start_sign_in(AuthAction::Anonymous);
                }
            });
            ui.weak(
                "Email/password needs that provider enabled in the Firebase \
                 console (see ../README.MD). Anonymous sign-in does too.",
            );
        }

        // The token expiration line: always visible while signed in.
        // Orange inside the 15-minute rotation window, red once expired.
        let (token_text, token_color) = match &self.session {
            Some(active) => {
                let remaining = active.remaining_secs(now);
                let color = if remaining < 0 {
                    egui::Color32::RED
                } else if needs_refresh(remaining) {
                    egui::Color32::from_rgb(255, 165, 0)
                } else {
                    egui::Color32::GRAY
                };
                (self.token_line(now), color)
            }
            None => (self.token_line(now), egui::Color32::GRAY),
        };
        ui.label(egui::RichText::new(token_text).color(token_color));

        ui.horizontal(|ui| {
            ui.label("Username:");
            ui.add(
                egui::TextEdit::singleline(&mut self.username)
                    .desired_width(220.0)
                    .hint_text("e.g. Alice (display name in messages)"),
            );
        });
    }

    /// Left panel: the room list plus enter/create and refresh.
    fn show_rooms_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Rooms");
        if !self.is_signed_in() {
            ui.label("Sign in to list rooms.");
        } else {
            egui::ScrollArea::vertical()
                .id_salt("chat_firebase_rooms")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    let rooms_snapshot: Vec<String> =
                        self.rooms.iter().map(|room| room.name.clone()).collect();
                    for room in rooms_snapshot {
                        let selected = room == self.selected_room;
                        if ui.selectable_label(selected, format!("#{room}")).clicked() {
                            self.selected_room = room.clone();
                            self.new_room.clear();
                            self.messages.clear();
                            self.start_load_messages();
                        }
                    }
                });
            if ui
                .add_enabled(
                    self.rooms_rx.is_none(),
                    egui::Button::new("⟳ Refresh rooms"),
                )
                .clicked()
            {
                self.start_load_rooms();
            }
        }

        ui.separator();
        ui.label("Enter / create room:");
        let room_response = ui.add(
            egui::TextEdit::singleline(&mut self.new_room)
                .desired_width(160.0)
                .hint_text("e.g. random"),
        );
        let enter_pressed =
            room_response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if enter_pressed || ui.button("Enter / create").clicked() {
            let room = self.new_room.trim().to_string();
            if !room.is_empty() {
                self.selected_room = room;
                self.new_room.clear();
                self.messages.clear();
                self.start_load_messages();
            }
        }
        ui.weak("A new room is created by the first message sent to it.");

        if !self.log.is_empty() {
            ui.separator();
            ui.label(egui::RichText::new("Events:").strong());
            for entry in &self.log {
                ui.label(format!("- {entry}"));
            }
        }
    }

    /// Central panel: the selected room's scrollable messages.
    fn show_messages(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!("#{}", self.selected_room));
        egui::ScrollArea::vertical()
            .id_salt(format!("chat_firebase_messages_{}", self.selected_room))
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| self.show_message_rows(ui));
    }

    fn show_message_rows(&self, ui: &mut egui::Ui) {
        if !self.is_signed_in() {
            ui.label("Sign in to load messages.");
        } else if self.messages.is_empty() {
            ui.label("No messages yet in this room.");
        } else {
            for message in &self.messages {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&message.created_at).color(egui::Color32::GRAY));
                    ui.label(egui::RichText::new(&message.sender).strong());
                    ui.label(&message.message);
                });
            }
        }
    }

    /// Bottom panel: the message composer. Enter sends.
    fn show_composer(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let response = ui.add(
                egui::TextEdit::singleline(&mut self.draft)
                    .desired_width(430.0)
                    .hint_text("Type a message…"),
            );
            let send_on_enter =
                response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            if send_on_enter || ui.button("Send").clicked() {
                self.send_current();
            }
        });
        if !self.is_signed_in() {
            ui.weak("Sign in above, then type here to chat.");
        }
    }
}

impl eframe::App for ChatFirebaseGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window. Returns `Err` only if the native
/// window/event loop cannot be created (e.g. no display); network
/// and auth problems are states shown inside the window, not errors.
fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(760.0, 560.0))
            .with_title("Firebase Chat"),
        ..Default::default()
    };
    eframe::run_native(
        "Firebase Chat",
        options,
        Box::new(|_creation_context| Ok(Box::new(ChatFirebaseGuiApp::empty()))),
    )
}

/// One-shot, non-interactive config report (the `--check` mode).
/// Prints the resolved Firebase config the GUI would use (the GUI
/// counterpart of the CLI's `show-config`, apiKey shown as `…last4`)
/// and exits `0`; exits `1` if the config is invalid. Makes no
/// network calls and needs no display.
fn run_check() -> i32 {
    let config = FirebaseConfig::from_env();
    if let Err(error) = config.validate() {
        eprintln!("error: {error}");
        return 1;
    }
    let key_tail: String = config
        .api_key
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    println!("chat_firebase_gui --check");
    println!("projectId: {}", config.project_id);
    println!("databaseId: {}", config.database_id);
    println!("authDomain: {}", config.auth_domain);
    println!("storageBucket: {}", config.storage_bucket);
    println!("messagingSenderId: {}", config.messaging_sender_id);
    println!("appId: {}", config.app_id);
    println!("apiKey: …{key_tail}");
    println!("(No network call made; sign-in happens in the GUI window.)");
    0
}

fn usage() -> &'static str {
    "Usage:\n\
     \x20 chat_firebase_gui            egui window (default)\n\
     \x20 chat_firebase_gui --check    print the resolved Firebase config once; exit 1 if invalid\n\
     \x20 chat_firebase_gui --help     show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the Firebase Chat GUI: {error}");
                std::process::exit(1);
            }
        }
        Some("--check" | "check") => std::process::exit(run_check()),
        Some("--help" | "-h" | "help") => println!("{}", usage()),
        Some(other) => {
            eprintln!("Unknown argument '{other}'\n\n{}", usage());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    /// Fixed wall-clock instant for deterministic expiry math.
    fn at(hour: u32, min: u32, sec: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 14, hour, min, sec)
            .single()
            .expect("valid fixed test time")
    }

    fn session(expires_in_secs: u64, email: Option<&str>) -> AuthSession {
        AuthSession {
            id_token: "id-token".to_string(),
            refresh_token: Some("refresh-token".to_string()),
            local_id: "uid123".to_string(),
            email: email.map(str::to_string),
            expires_in_secs,
        }
    }

    #[test]
    fn compute_expiry_adds_the_lifetime() {
        let obtained = at(12, 0, 0);
        assert_eq!(compute_expiry(obtained, 3600), at(13, 0, 0));
        assert_eq!(compute_expiry(obtained, 0), obtained);
    }

    #[test]
    fn remaining_secs_counts_down_and_goes_negative() {
        let expires = at(13, 0, 0);
        assert_eq!(remaining_secs(expires, at(12, 0, 0)), 3600);
        assert_eq!(remaining_secs(expires, at(13, 0, 0)), 0);
        assert_eq!(remaining_secs(expires, at(13, 5, 0)), -300);
    }

    #[test]
    fn needs_refresh_threshold_is_15_minutes() {
        assert!(!needs_refresh(901));
        assert!(!needs_refresh(3600));
        assert!(needs_refresh(900));
        assert!(needs_refresh(899));
        assert!(needs_refresh(0));
        assert!(needs_refresh(-120));
    }

    #[test]
    fn format_remaining_covers_hours_minutes_seconds_and_expiry() {
        assert_eq!(format_remaining(3725), "1h 02m");
        assert_eq!(format_remaining(3600), "1h 00m");
        assert_eq!(format_remaining(754), "12m 34s");
        assert_eq!(format_remaining(60), "1m 00s");
        assert_eq!(format_remaining(45), "45s");
        assert_eq!(format_remaining(0), "0s");
        assert_eq!(format_remaining(-45), "expired 45s ago");
        assert_eq!(format_remaining(-3725), "expired 1h 02m ago");
    }

    #[test]
    fn active_session_freezes_expiry_and_counts_down() {
        let active = ActiveSession::from_session(session(3600, Some("a@x.com")), at(12, 0, 0));
        assert_eq!(active.expires_at, at(13, 0, 0));
        assert_eq!(active.remaining_secs(at(12, 30, 0)), 1800);
        assert!(!active.needs_refresh(at(12, 30, 0)));
        // 14 minutes left: inside the 15-minute rotation window.
        assert!(active.needs_refresh(at(12, 46, 0)));
        // Exactly at expiry: rotation is due too.
        assert!(active.needs_refresh(at(13, 0, 0)));
    }

    #[test]
    fn empty_app_is_signed_out_and_cannot_send() {
        let mut app = ChatFirebaseGuiApp::empty();
        assert!(!app.is_signed_in());
        assert!(app.can_sign_in());
        assert!(!app.can_refresh_now());
        assert_eq!(app.selected_room, DEFAULT_ROOM);
        assert!(app.status_text().contains("Not signed in"));
        assert!(app.token_line(at(12, 0, 0)).contains("No active token"));

        app.username = "Alice".to_string();
        app.draft = "hello".to_string();
        assert!(!app.can_send(), "no session yet");

        app.adopt_session(session(3600, Some("a@x.com")), at(12, 0, 0));
        assert!(app.is_signed_in());
        assert!(app.can_send());
        app.draft = "   ".to_string();
        assert!(!app.can_send(), "blank draft does not send");
    }

    #[test]
    fn token_line_shows_expiry_clock_and_countdown() {
        let mut app = ChatFirebaseGuiApp::empty();
        app.adopt_session(session(3600, None), at(12, 0, 0));
        let line = app.token_line(at(12, 30, 0));
        assert!(line.contains("Token expires at 13:00:00 UTC"), "{line}");
        assert!(line.contains("30m 00s remaining"), "{line}");

        let expired = app.token_line(at(13, 5, 0));
        assert!(
            expired.contains("Token expired at 13:00:00 UTC"),
            "{expired}"
        );
        assert!(expired.contains("expired 5m 00s ago"), "{expired}");
    }

    #[test]
    fn status_text_names_the_signed_in_user_and_room() {
        let mut app = ChatFirebaseGuiApp::empty();
        app.adopt_session(session(3600, Some("ada@example.com")), at(12, 0, 0));
        app.selected_room = "random".to_string();
        let status = app.status_text();
        assert!(status.contains("ada@example.com"), "{status}");
        assert!(status.contains("#random"), "{status}");
    }

    #[test]
    fn check_token_refresh_is_a_noop_until_rotation_is_due() {
        let mut app = ChatFirebaseGuiApp::empty();
        // Signed out: nothing to rotate.
        app.check_token_refresh(at(12, 0, 0));
        assert!(app.refresh_rx.is_none());

        // Fresh token (60 min left): no rotation started.
        app.adopt_session(session(3600, Some("a@x.com")), at(12, 0, 0));
        app.check_token_refresh(at(12, 0, 0));
        assert!(app.refresh_rx.is_none());
        // 15m 01s left: still outside the rotation window.
        app.check_token_refresh(at(12, 44, 59));
        assert!(app.refresh_rx.is_none());
        // The "rotation due" branch itself spawns a network thread,
        // so it is covered by the `needs_refresh` predicate tests
        // above and by running the GUI; here we only assert that no
        // refresh starts early.
    }

    #[test]
    fn sign_out_clears_session_and_messages() {
        let mut app = ChatFirebaseGuiApp::empty();
        app.adopt_session(session(3600, Some("a@x.com")), at(12, 0, 0));
        app.messages = vec![ChatMessage {
            id: "1".to_string(),
            room: DEFAULT_ROOM.to_string(),
            sender: "Bob".to_string(),
            sender_id: String::new(),
            message: "hi".to_string(),
            created_at: "2026-12-14T00:00:00Z".to_string(),
        }];
        app.sign_out();
        assert!(!app.is_signed_in());
        assert!(app.messages.is_empty());
        assert!(app.log.iter().any(|entry| entry.contains("signed out")));
    }

    #[test]
    fn log_is_capped_at_the_last_lines() {
        let mut app = ChatFirebaseGuiApp::empty();
        for index in 0..(MAX_LOG_LINES + 3) {
            app.log(format!("line {index}"));
        }
        assert_eq!(app.log.len(), MAX_LOG_LINES);
        assert_eq!(app.log[0], "line 3");
        assert_eq!(
            app.log[MAX_LOG_LINES - 1],
            format!("line {}", MAX_LOG_LINES + 2)
        );
    }

    #[test]
    fn usage_lists_window_check_and_help_modes() {
        let usage = usage();
        assert!(usage.contains("chat_firebase_gui"));
        assert!(usage.contains("--check"));
        assert!(usage.contains("--help"));
    }

    #[test]
    fn run_check_reports_zero_for_the_default_config() {
        // No network, no display: just validates the resolved config.
        assert_eq!(run_check(), 0);
    }
}
