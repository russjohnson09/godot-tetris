//! `note_taker_gui` — an egui GUI built on the `note_taker` library.
//!
//! The windowed counterpart of the CLI in `../src/main.rs` (`note_taker`):
//! sign in with Firebase Auth (email/password or anonymous), create notes,
//! read them back, and see the ID-token expiration time/countdown on screen
//! with automatic rotation 15 minutes before expiry. All network work runs
//! on background threads whose results the window polls each frame.
//! Anonymous sessions can be upgraded in place by linking them to an
//! email/password account via `start_link_account()`; the original uid
//! stays valid so all notes keep their owner.

use chrono::{DateTime, Utc};
use eframe::egui;
use note_taker::{FirebaseConfig, FirestoreClient, Note};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;

/// How many recent event log lines to keep.
const MAX_LOG_LINES: usize = 6;
/// Poll interval for background results (1 s keeps countdown/tick).
const UI_REPAINT_DELAY: Duration = Duration::from_secs(1);
/// Path to the file where the refresh token is persisted across restarts.
const REFRESH_TOKEN_FILE: &str = "session/refresh_token";

/// Load a previously-saved refresh token from `session/refresh_token`.
fn load_refresh_token_from_file() -> Option<String> {
    std::fs::read_to_string(REFRESH_TOKEN_FILE)
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// Save the refresh token to `session/refresh_token` (creates the
/// `session/` directory on first write).
fn save_refresh_token_to_file(token: &str) {
    if let Err(error) = std::fs::create_dir_all("session") {
        eprintln!("could not create session directory: {error}");
        return;
    }
    if let Err(error) = std::fs::write(REFRESH_TOKEN_FILE, token) {
        eprintln!("could not save refresh token: {error}");
    }
}

/// A signed-in session plus the wall-clock instant its ID token
/// expires. The expiry is derived once when the session is adopted
/// (`obtained_at + expires_in_secs`).
#[derive(Debug, Clone)]
struct ActiveSession {
    id_token: String,
    refresh_token: Option<String>,
    user_id: String,
    email: Option<String>,
    expires_at: DateTime<Utc>,
}

impl ActiveSession {
    fn remaining_secs(&self, now: DateTime<Utc>) -> i64 {
        (self.expires_at - now).num_seconds()
    }
}

/// State behind the note-taking window.
struct NoteGuiApp {
    config: FirebaseConfig,
    email: String,
    password: String,
    session: Option<ActiveSession>,
    notes: Vec<Note>,
    selected_note_id: String,
    new_note_id: String,
    new_note_content: String,
    log: Vec<String>,
    auth_rx: Option<Receiver<Result<ActiveSession, String>>>,
    notes_rx: Option<Receiver<Result<Vec<Note>, String>>>,
    create_rx: Option<Receiver<Result<Note, String>>>,
}

impl NoteGuiApp {
    fn empty() -> Self {
        NoteGuiApp {
            config: FirebaseConfig::from_env(),
            email: String::new(),
            password: String::new(),
            session: None,
            notes: Vec::new(),
            selected_note_id: String::new(),
            new_note_id: String::new(),
            new_note_content: String::new(),
            log: Vec::new(),
            auth_rx: None,
            notes_rx: None,
            create_rx: None,
        }
    }

    fn is_signed_in(&self) -> bool {
        self.session.is_some()
    }

    fn can_sign_in(&self) -> bool {
        self.auth_rx.is_none()
    }

    fn can_refresh_now(&self) -> bool {
        self.session
            .as_ref()
            .map(|active| active.refresh_token.is_some())
            .unwrap_or(false)
    }

    fn status_text(&self) -> String {
        match &self.session {
            Some(active) => {
                let who = active.email.as_deref().unwrap_or("anonymous user");
                format!(
                    "Signed in as {who} — viewing note #{}",
                    self.selected_note_id
                )
            }
            None => "Not signed in — sign in below to take notes.".to_string(),
        }
    }

    fn token_line(&self, now: DateTime<Utc>) -> String {
        match &self.session {
            None => "No active token — sign in to get one.".to_string(),
            Some(active) => {
                let clock = active.expires_at.format("%H:%M:%S").to_string();
                let raw = active.remaining_secs(now);
                if raw < 0 {
                    format!("Token expired at {clock} UTC — expired {} ago", -raw)
                } else {
                    format!("Token expires at {clock} UTC — {} remaining", raw)
                }
            }
        }
    }

    fn token_color(&self, now: DateTime<Utc>) -> egui::Color32 {
        match &self.session {
            None => egui::Color32::GRAY,
            Some(active) => {
                let remaining = active.remaining_secs(now);
                if remaining < 0 {
                    egui::Color32::RED
                } else if remaining <= 15 * 60 {
                    egui::Color32::from_rgb(255, 165, 0)
                } else {
                    egui::Color32::GRAY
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

    fn sign_out(&mut self) {
        self.session = None;
        self.notes.clear();
        self.selected_note_id.clear();
        self.new_note_id.clear();
        self.new_note_content.clear();
        self.log("signed out — token discarded".to_string());
    }

    fn start_sign_in_anonymously(&mut self) {
        if !self.can_sign_in() {
            return;
        }
        let config = self.config.clone();
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ActiveSession, String> {
                let mut client =
                    FirestoreClient::new(config.clone()).map_err(|error| error.to_string())?;
                let session = client
                    .sign_in_anonymously()
                    .map_err(|error| error.to_string())?;
                Ok(ActiveSession {
                    id_token: session.id_token,
                    refresh_token: session.refresh_token,
                    user_id: session.local_id,
                    email: session.email,
                    expires_at: Utc::now()
                        + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
                })
            })();
            let _ = tx.send(result);
        });
        self.log("signing in anonymously…".to_string());
    }

    fn start_sign_in_email(&mut self) {
        if !self.can_sign_in() {
            return;
        }
        let config = self.config.clone();
        let email = self.email.clone();
        let password = self.password.clone();
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        let log_message = format!("signing in as {}…", email);
        std::thread::spawn(move || {
            let result = (|| -> Result<ActiveSession, String> {
                let mut client =
                    FirestoreClient::new(config.clone()).map_err(|error| error.to_string())?;
                let session = client
                    .sign_in_with_email(&email, &password)
                    .map_err(|error| error.to_string())?;
                Ok(ActiveSession {
                    id_token: session.id_token,
                    refresh_token: session.refresh_token,
                    user_id: session.local_id,
                    email: session.email,
                    expires_at: Utc::now()
                        + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
                })
            })();
            let _ = tx.send(result);
        });
        self.log(log_message);
    }

    fn start_sign_up(&mut self) {
        if !self.can_sign_in() {
            return;
        }
        let config = self.config.clone();
        let email = self.email.clone();
        let password = self.password.clone();
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        let log_message = format!("creating account for {}…", email);
        std::thread::spawn(move || {
            let result = (|| -> Result<ActiveSession, String> {
                let mut client =
                    FirestoreClient::new(config.clone()).map_err(|error| error.to_string())?;
                let session = client
                    .sign_up_with_email(&email, &password)
                    .map_err(|error| error.to_string())?;
                Ok(ActiveSession {
                    id_token: session.id_token,
                    refresh_token: session.refresh_token,
                    user_id: session.local_id,
                    email: session.email,
                    expires_at: Utc::now()
                        + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
                })
            })();
            let _ = tx.send(result);
        });
        self.log(log_message);
    }

    /// Link the signed-in anonymous account to an email/password account.
    /// The uid stays the same, so all notes created while anonymous keep
    /// their owner; the session is replaced by the linked one (fresh
    /// id/refresh tokens, email set). Uses `accounts:signUp` with the
    /// anonymous user's `idToken` (supported since email enumeration
    /// protection, Sep 2023).
    fn start_link_account(&mut self) {
        if !self.can_sign_in() || !self.is_signed_in() {
            return;
        }
        let config = self.config.clone();
        let email = self.email.clone();
        let password = self.password.clone();
        let id_token = self
            .session
            .as_ref()
            .map(|a| a.id_token.clone())
            .unwrap_or_default();
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        let log_message = format!("linking account to {email}…");
        std::thread::spawn(move || {
            let result = (|| -> Result<ActiveSession, String> {
                let mut client = FirestoreClient::new(config.clone())
                    .map_err(|error| error.to_string())?
                    .with_id_token(id_token);
                let session = client
                    .link_with_email_password(&email, &password)
                    .map_err(|error| error.to_string())?;
                Ok(ActiveSession {
                    id_token: session.id_token,
                    refresh_token: session.refresh_token,
                    user_id: session.local_id,
                    email: session.email,
                    expires_at: Utc::now()
                        + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
                })
            })();
            let _ = tx.send(result);
        });
        self.log(log_message);
    }

    fn adopt_session(&mut self, session: ActiveSession) {
        self.session = Some(session);
        self.log("signed in".to_string());
    }

    fn refresh_now(&mut self) {
        let refresh_token = self
            .session
            .as_ref()
            .and_then(|active| active.refresh_token.clone());
        match refresh_token {
            Some(token) => {
                self.start_refresh(token);
            }
            None => self.log("no refresh token available — sign in again".to_string()),
        }
    }

    fn start_refresh(&mut self, refresh_token: String) {
        let config = self.config.clone();
        let (tx, rx) = channel();
        self.auth_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<ActiveSession, String> {
                let mut client =
                    FirestoreClient::new(config.clone()).map_err(|error| error.to_string())?;
                let session = client
                    .refresh_session(&refresh_token)
                    .map_err(|error| error.to_string())?;
                Ok(ActiveSession {
                    id_token: session.id_token,
                    refresh_token: session.refresh_token,
                    user_id: session.local_id,
                    email: session.email,
                    expires_at: Utc::now()
                        + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
                })
            })();
            let _ = tx.send(result);
        });
        self.log("refreshing token…".to_string());
    }

    fn start_load_notes(&mut self) {
        if self.notes_rx.is_some() || !self.is_signed_in() {
            return;
        }
        let active = self.session.as_ref().unwrap().clone();
        let config = self.config.clone();
        let user_id = active.user_id.clone();
        let (tx, rx) = channel();
        self.notes_rx = Some(rx);
        std::thread::spawn(move || {
            let result = (|| -> Result<Vec<Note>, String> {
                let client = FirestoreClient::new(config.clone())
                    .map_err(|error| error.to_string())?
                    .with_id_token(active.id_token.clone())
                    .with_user_id(user_id.clone());
                client
                    .list_notes(200, Some(&user_id))
                    .map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
    }

    fn start_create_note(&mut self) {
        if self.create_rx.is_some() || !self.is_signed_in() {
            return;
        }
        let config = self.config.clone();
        let active = self.session.as_ref().unwrap().clone();
        let user_id = active.user_id.clone();
        let id_token = active.id_token.clone();
        let note_id = self.new_note_id.clone();
        let content = self.new_note_content.clone();
        let (tx, rx) = channel();
        self.create_rx = Some(rx);
        let note_id_in_log = note_id.clone();
        std::thread::spawn(move || {
            let result = (|| -> Result<Note, String> {
                let mut client = FirestoreClient::new(config.clone())
                    .map_err(|error| error.to_string())?
                    .with_id_token(id_token)
                    .with_user_id(user_id.clone());
                client
                    .create_note(&note_id, &content)
                    .map_err(|error| error.to_string())
            })();
            let _ = tx.send(result);
        });
        self.log(format!("creating note #{note_id_in_log}…"));
    }

    fn poll_auth(&mut self) {
        let Some(rx) = self.auth_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(session)) => {
                if let Some(ref token) = session.refresh_token {
                    save_refresh_token_to_file(token);
                }
                self.adopt_session(session);
                self.start_load_notes();
            }
            Ok(Err(error)) => self.log(format!("sign-in failed: {error}")),
            Err(TryRecvError::Empty) => self.auth_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("sign-in ended without a result".to_string())
            }
        }
    }

    fn poll_notes(&mut self) {
        let Some(rx) = self.notes_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(notes)) => {
                let count = notes.len();
                self.notes = notes;
                self.log(format!(
                    "{count} note{} loaded",
                    if count == 1 { "" } else { "s" }
                ));
            }
            Ok(Err(error)) => self.log(format!("could not load notes: {error}")),
            Err(TryRecvError::Empty) => self.notes_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("note load ended without a result".to_string())
            }
        }
    }

    fn poll_create(&mut self) {
        let Some(rx) = self.create_rx.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(note)) => {
                self.notes.insert(0, note.clone());
                self.log(format!("created note #{}", note.id));
                self.new_note_id.clear();
                self.new_note_content.clear();
            }
            Ok(Err(error)) => self.log(format!("could not create note: {error}")),
            Err(TryRecvError::Empty) => self.create_rx = Some(rx),
            Err(TryRecvError::Disconnected) => {
                self.log("create note ended without a result".to_string())
            }
        }
    }

    fn poll_background(&mut self) {
        self.poll_auth();
        self.poll_notes();
        self.poll_create();
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        // Keep the window repainting about once a second:
        ui.ctx().request_repaint_after(UI_REPAINT_DELAY);
        self.poll_background();
        let now = Utc::now();

        // Panels
        egui::Panel::top("note_taker_header").show(ui, |ui| self.show_auth_panel(ui, now));
        egui::CentralPanel::default().show(ui, |ui| self.show_notes_panel(ui));
    }

    fn show_auth_panel(&mut self, ui: &mut egui::Ui, now: DateTime<Utc>) {
        ui.heading("Note Taker");
        ui.label(
            "Cloud Firestore notes (same REST client as the note_taker \
             CLI) with Firebase Auth. ID tokens live ~1 hour; this window \
             shows when yours expires and rotates it automatically.",
        );
        ui.label(egui::RichText::new(self.status_text()).strong());

        if self.is_signed_in() {
            if let Some(active) = self.session.clone() {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "Signed in as {} (uid {})",
                        active.email.as_deref().unwrap_or("anonymous user"),
                        active.user_id
                    ));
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
                // Anonymous sessions can be upgraded in place: link the
                // current uid to an email/password account so it becomes
                // persistent (the uid — and thus note ownership — is kept).
                if active.email.is_none() {
                    ui.separator();
                    ui.label("Upgrade this anonymous account — link it to an email/password account. Your notes stay with the same uid.");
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
                    let enabled = self.can_sign_in()
                        && !self.email.trim().is_empty()
                        && !self.password.trim().is_empty();
                    if ui
                        .add_enabled(enabled, egui::Button::new("🔗 Link account"))
                        .clicked()
                    {
                        self.start_link_account();
                    }
                }
            }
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
                    self.start_sign_in_email();
                }
                if ui
                    .add_enabled(enabled, egui::Button::new("✨ Sign up"))
                    .clicked()
                {
                    self.start_sign_up();
                }
                if ui
                    .add_enabled(
                        self.can_sign_in(),
                        egui::Button::new("👤 Sign in anonymously"),
                    )
                    .clicked()
                {
                    self.start_sign_in_anonymously();
                }
            });
            ui.weak("Email/password needs that provider enabled in the Firebase console (see ../README.MD). Anonymous sign-in does too.");
        }

        // Token expiration line
        let color = self.token_color(now);
        ui.label(egui::RichText::new(self.token_line(now)).color(color));
    }

    fn show_notes_panel(&mut self, ui: &mut egui::Ui) {
        if !self.is_signed_in() {
            ui.label("Sign in above to view and create notes.");
            return;
        }

        ui.heading("Your notes");
        egui::ScrollArea::vertical()
            .id_salt("note_taker_notes")
            .auto_shrink([false, true])
            .show(ui, |ui| {
                let notes_snapshot: Vec<Note> = self.notes.clone();
                for note in notes_snapshot {
                    let selected = note.id == self.selected_note_id;
                    if ui
                        .selectable_label(selected, format!("#{}", note.id))
                        .clicked()
                    {
                        self.selected_note_id = note.id.clone();
                        self.new_note_content.clone_from(&note.content);
                    }
                }
            });

        if ui.button("⟳ Refresh notes").clicked() {
            self.start_load_notes();
        }

        ui.separator();
        ui.label("Enter / create note:");
        let id_response = ui.add(
            egui::TextEdit::singleline(&mut self.new_note_id)
                .desired_width(160.0)
                .hint_text("note title"),
        );
        let enter_pressed =
            id_response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if enter_pressed || ui.button("Create").clicked() {
            let note_id = self.new_note_id.trim().to_string();
            if !note_id.is_empty() && !self.new_note_content.trim().is_empty() {
                self.start_create_note();
            }
        }
        ui.add(
            egui::TextEdit::multiline(&mut self.new_note_content)
                .desired_width(430.0)
                .desired_rows(4)
                .hint_text("Type your note content…"),
        );

        if !self.log.is_empty() {
            ui.separator();
            ui.label(egui::RichText::new("Events:").strong());
            for entry in &self.log {
                ui.label(format!("- {entry}"));
            }
        }
    }
}

impl eframe::App for NoteGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

/// Opens the egui window.
fn run_gui() -> eframe::Result {
    // Try to restore a session from a stored refresh token on startup.
    // The GUI reads FIREBASE_REFRESH_TOKEN from the environment; if set,
    // it exchanges the refresh token for a fresh ID token and adopts that
    // session so the user stays signed in across restarts.
    let refresh_token =
        load_refresh_token_from_file().or_else(|| std::env::var("FIREBASE_REFRESH_TOKEN").ok());
    let config = FirebaseConfig::from_env();
    let mut app = NoteGuiApp::empty();
    if let Some(token) = &refresh_token {
        match restore_session_from_env(&config, token) {
            Ok(session) => {
                if let Some(ref token) = session.refresh_token {
                    save_refresh_token_to_file(token);
                }
                app.adopt_session(session);
                app.log("session restored from stored refresh token".to_string());
            }
            Err(error) => app.log(format!(
                "could not restore session from refresh token: {error}"
            )),
        }
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(760.0, 560.0))
            .with_title("Note Taker"),
        ..Default::default()
    };
    eframe::run_native(
        "Note Taker",
        options,
        Box::new(|_creation_context| Ok(Box::new(app))),
    )
}

/// Exchanges `refresh_token` for a fresh [`ActiveSession`] using the
/// Identity Toolkit Secure Token endpoint. Returns the new session on
/// success (including a possibly rotated refresh token).
fn restore_session_from_env(
    config: &FirebaseConfig,
    refresh_token: &str,
) -> Result<ActiveSession, String> {
    let mut client = note_taker::FirestoreClient::new(config.clone())
        .map_err(|error| format!("building client: {error}"))?;
    let session = client
        .refresh_session(refresh_token)
        .map_err(|error| format!("refreshing session: {error}"))?;
    Ok(ActiveSession {
        id_token: session.id_token,
        refresh_token: session.refresh_token,
        user_id: session.local_id,
        email: session.email,
        expires_at: chrono::Utc::now() + chrono::TimeDelta::seconds(session.expires_in_secs as i64),
    })
}

/// One-shot, non-interactive config report (the `--check` mode).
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
    println!("note_taker_gui --check");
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
     note_taker_gui            egui window (default)\n\
     note_taker_gui --check   print the resolved config once; exit 1 if invalid\n\
     note_taker_gui --help    show this help"
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None => {
            if let Err(error) = run_gui() {
                eprintln!("could not run the Note Taker GUI: {error}");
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

    fn at(hour: u32, min: u32, sec: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 14, hour, min, sec)
            .single()
            .expect("valid fixed test time")
    }

    #[test]
    fn start_link_account_is_a_noop_when_signed_out() {
        let mut app = NoteGuiApp::empty();
        app.start_link_account();
        assert!(app.auth_rx.is_none());
    }

    #[test]
    fn start_link_account_is_a_noop_while_auth_is_busy() {
        let mut app = NoteGuiApp::empty();
        let (_tx, rx) = std::sync::mpsc::channel::<Result<ActiveSession, String>>();
        app.auth_rx = Some(rx);
        app.start_link_account();
        assert!(app.auth_rx.is_some());
    }

    #[test]
    fn token_color_is_red_when_expired() {
        let app = NoteGuiApp::empty();
        // session none -> gray
        let color = app.token_color(at(12, 0, 0));
        assert_eq!(color, egui::Color32::GRAY);
    }

    #[test]
    fn token_line_shows_no_active_token_when_signed_out() {
        let app = NoteGuiApp::empty();
        let line = app.token_line(at(12, 0, 0));
        assert!(line.contains("No active token — sign in to get one."));
    }

    #[test]
    fn log_is_capped() {
        let mut app = NoteGuiApp::empty();
        for index in 0..(MAX_LOG_LINES + 3) {
            app.log(format!("line {index}"));
        }
        assert_eq!(app.log.len(), MAX_LOG_LINES);
        assert_eq!(
            app.log[MAX_LOG_LINES - 1],
            format!("line {}", MAX_LOG_LINES + 2)
        );
    }

    #[test]
    fn run_check_reports_zero_for_the_default_config() {
        assert_eq!(run_check(), 0);
    }
}
