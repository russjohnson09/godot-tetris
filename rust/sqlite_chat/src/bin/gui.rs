//! GUI front end for `sqlite_chat`.
//!
//! Lets the user set a username, enter or create a chat room, read
//! that room's messages from the shared local SQLite file, and send
//! new messages. There is intentionally no security: usernames and
//! room names are used exactly as typed, matching the CLI.

use eframe::egui;
use sqlite_chat::{ChatMessage, ChatStore, DEFAULT_ROOM};
use std::time::{Duration, Instant};

const MESSAGE_LIMIT: i64 = 200;
const REFRESH_INTERVAL: Duration = Duration::from_secs(1);

struct SqliteChatGuiApp {
    db_path: String,
    store: Option<ChatStore>,
    username: String,
    rooms: Vec<String>,
    selected_room: String,
    new_room: String,
    draft: String,
    messages: Vec<ChatMessage>,
    status: String,
    last_refresh: Instant,
}

impl SqliteChatGuiApp {
    fn new(db_path: String) -> Self {
        let mut app = Self {
            db_path,
            store: None,
            username: String::new(),
            rooms: Vec::new(),
            selected_room: DEFAULT_ROOM.to_string(),
            new_room: String::new(),
            draft: String::new(),
            messages: Vec::new(),
            status: String::new(),
            last_refresh: Instant::now(),
        };
        app.connect();
        app
    }

    fn connect(&mut self) {
        match ChatStore::open(&self.db_path) {
            Ok(store) => {
                self.store = Some(store);
                self.status = format!("Connected to {}", self.db_path);
                self.refresh();
            }
            Err(err) => {
                self.store = None;
                self.rooms.clear();
                self.messages.clear();
                self.status = format!("Could not open database: {err}");
            }
        }
    }

    fn refresh(&mut self) {
        self.last_refresh = Instant::now();
        let Some(store) = self.store.as_ref() else {
            return;
        };
        match store.list_rooms() {
            Ok(rooms) => {
                self.rooms = rooms;
                if !self.rooms.iter().any(|room| room == &self.selected_room) {
                    self.selected_room = self
                        .rooms
                        .iter()
                        .find(|room| *room == DEFAULT_ROOM)
                        .or_else(|| self.rooms.first())
                        .cloned()
                        .unwrap_or_else(|| DEFAULT_ROOM.to_string());
                }
            }
            Err(err) => {
                self.status = format!("Could not list rooms: {err}");
                return;
            }
        }
        match store.list_messages(&self.selected_room, MESSAGE_LIMIT) {
            Ok(messages) => self.messages = messages,
            Err(err) => self.status = format!("Could not load messages: {err}"),
        }
    }

    fn enter_room(&mut self, name: &str) {
        let Some(store) = self.store.as_ref() else {
            self.status = "Connect to a database first.".to_string();
            return;
        };
        match store.create_room(name) {
            Ok(room) => {
                self.selected_room = room.clone();
                self.new_room.clear();
                self.status = format!("Entered #{room}");
                self.refresh();
            }
            Err(err) => self.status = format!("Could not enter room: {err}"),
        }
    }

    fn send_current(&mut self) {
        if self.username.trim().is_empty() {
            self.status = "Enter a username first.".to_string();
            return;
        }
        if self.draft.trim().is_empty() {
            self.status = "Type a message first.".to_string();
            return;
        }
        let Some(store) = self.store.as_ref() else {
            self.status = "Connect to a database first.".to_string();
            return;
        };
        match store.send_message(&self.selected_room, &self.username, &self.draft) {
            Ok(_) => {
                self.draft.clear();
                self.status = "Message sent.".to_string();
                self.refresh();
            }
            Err(err) => self.status = format!("Could not send message: {err}"),
        }
    }

    fn show(&mut self, ui: &mut egui::Ui) {
        // Poll the shared SQLite file so messages from other local
        // clients appear without restarting the GUI.
        ui.ctx().request_repaint_after(REFRESH_INTERVAL);
        if self.last_refresh.elapsed() >= REFRESH_INTERVAL {
            self.refresh();
        }

        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("SQLite Chat");
            ui.label("Local shared-file chat. No login or room security — names are used as typed.");

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Database:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.db_path)
                        .desired_width(280.0)
                        .hint_text("chat.db"),
                );
                if ui.button("Connect").clicked() {
                    self.connect();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Username:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.username)
                        .desired_width(220.0)
                        .hint_text("e.g. Alice"),
                );
            });
            ui.label(&self.status);
            ui.separator();

            ui.horizontal(|ui| {
                // Room list / creation.
                ui.vertical(|ui| {
                    ui.set_min_width(180.0);
                    ui.heading("Rooms");
                    egui::ScrollArea::vertical()
                        .id_salt("sqlite_chat_rooms")
                        .max_height(250.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for room in self.rooms.clone() {
                                let selected = room == self.selected_room;
                                if ui.selectable_label(selected, format!("#{room}")).clicked() {
                                    self.selected_room = room.clone();
                                    self.new_room.clear();
                                    self.refresh();
                                }
                            }
                        });
                    ui.add_space(8.0);
                    ui.label("Enter / create room:");
                    let room_response = ui.add(
                        egui::TextEdit::singleline(&mut self.new_room)
                            .desired_width(160.0)
                            .hint_text("e.g. random"),
                    );
                    let enter_pressed = room_response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if enter_pressed || ui.button("Enter / create").clicked() {
                        let room = self.new_room.clone();
                        self.enter_room(&room);
                    }
                });

                ui.separator();

                // Messages for the selected room.
                ui.vertical(|ui| {
                    ui.heading(format!("#{}", self.selected_room));
                    egui::ScrollArea::vertical()
                        .id_salt("sqlite_chat_messages")
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .max_height(330.0)
                        .show(ui, |ui| {
                            if self.store.is_none() {
                                ui.label("Connect to a database to load messages.");
                            } else if self.messages.is_empty() {
                                ui.label("No messages yet in this room.");
                            } else {
                                for message in &self.messages {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            egui::RichText::new(&message.created_at)
                                                .color(egui::Color32::GRAY),
                                        );
                                        ui.label(egui::RichText::new(&message.sender).strong());
                                        ui.label(&message.message);
                                    });
                                }
                            }
                        });
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.draft)
                        .desired_width(430.0)
                        .hint_text("Type a message…"),
                );
                let send_on_enter = response.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if send_on_enter || ui.button("Send").clicked() {
                    self.send_current();
                }
            });
        });
    }
}

impl eframe::App for SqliteChatGuiApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn main() -> eframe::Result {
    let db_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "chat.db".to_string());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(egui::vec2(760.0, 560.0))
            .with_title("SQLite Chat"),
        ..Default::default()
    };
    eframe::run_native(
        "SQLite Chat",
        options,
        Box::new(move |_creation_context| Ok(Box::new(SqliteChatGuiApp::new(db_path)))),
    )
}
