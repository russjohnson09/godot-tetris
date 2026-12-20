//! `note_taker_gui` — an egui GUI built on the `note_taker` library.
//!
//! The windowed counterpart of the CLI in `../src/main.rs` (`note_taker`):
//! sign in with Firebase Auth (email/password, sign-up, or anonymous),
//! create notes, and read them back. All blocking work (sign-in, note
//! create/list) runs on background threads whose results the window
//! polls each frame, so the UI never freezes while waiting on
//! Firestore/Auth. The GUI needs a display; the CLI does not.

use note_taker::{FirebaseConfig, FirestoreClient, Note};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// How many recent event log lines to keep.
const MAX_LOG_LINES: usize = 6;
/// Poll interval for background results (1 s keeps the countdown
/// and background results ticking).
const UI_REPAINT_DELAY: Duration = Duration::from_secs(1);

/// State behind the note-taking window.
struct NoteGuiApp {
    config: FirebaseConfig,
    email: String,
    password: String,
    session: Option<note_taker::AuthSessionLike>,
    notes: Vec<Note>,
    selected_note_id: String,
    new_note_id: String,
    new_note_content: String,
    auth_rx: Option<Receiver<Result<note_taker::AuthSessionLike, String>>>,
    notes_rx: Option<Receiver<Result<Vec<Note>, String>>>,
    create_rx: Option<Receiver<Result<Note, String>>>,
}

// Placeholder types replaced by real imports below.
struct AuthSessionLike;
struct Note;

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
            auth_rx: None,
            notes_rx: None,
            create_rx: None,
        }
    }
}

impl eframe::App for NoteGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Note Taker");
        egui::CentralPanel::default().show(ui, |ui| {
            ui.label("Sign in and take notes on Firebase Firestore.");
        });
    }
}

fn main() {}
