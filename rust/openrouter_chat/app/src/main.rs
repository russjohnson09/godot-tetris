use ggegui::{egui, Gui};
use ggez::{
    event,
    graphics,
    Context,
    ContextBuilder,
    GameResult,
};
use ggez::conf::WindowSetup;
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use reqwest::blocking::Client;
use dotenvy::dotenv;
use openrouter_chat_core::{ChatMessage, RateLimiter, perform_chat_request, sanitize_input};

struct ChatApp {
    gui: Gui,
    client: Client,
    provider: String,
    providers: Vec<String>,
    model: String,
    openrouter_model: String,
    google_model: String,
    openrouter_api_key: Option<String>,
    google_api_key: Option<String>,
    messages: Vec<ChatMessage>,
    input: String,
    models: Vec<String>,
    rate_limiter: Arc<Mutex<RateLimiter>>,
    error: Option<String>,
    request_initial_focus: bool,
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    pending_input: Option<String>,
    request_started: Option<Instant>,
}

impl ChatApp {
    fn new(ctx: &mut Context) -> GameResult<ChatApp> {
        if let Err(e) = dotenv() {
            eprintln!("Warning: could not load .env file: {}", e);
        }
        let openrouter_model = std::env::var("OPENROUTER_MODEL")
            .unwrap_or_else(|_| "openrouter/free".to_string());
        let google_model = std::env::var("GOOGLE_MODEL")
            .unwrap_or_else(|_| "gemini-2.0-flash".to_string());
        let openrouter_api_key = std::env::var("OPENROUTER_API_KEY").ok();
        let google_api_key = std::env::var("GOOGLE_GENERATIVE_AI_API_KEY").ok();

        let provider = std::env::var("CHAT_PROVIDER")
            .unwrap_or_else(|_| "OpenRouter".to_string());
        let providers = vec!["OpenRouter".to_string(), "Google".to_string()];

        let client = Client::builder()
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap_or_else(|_| Client::new());

        let (models, model) = if provider == "Google" {
            let models = vec![
                "gemini-flash-lite-latest".to_string(),
                "gemini-1.5-flash".to_string(),
                "gemini-1.5-pro".to_string(),
            ];
            let m = if models.contains(&google_model) { google_model.clone() } else { models[0].clone() };
            (models, m)
        } else {
            let models = vec![
                "openrouter/free".to_string(),
                "openrouter/auto".to_string(),
                "anthropic/claude-3.5-sonnet".to_string(),
                "openai/gpt-4o-mini".to_string(),
                "google/gemini-2.0-flash".to_string(),
            ];
            let m = if models.contains(&openrouter_model) { openrouter_model.clone() } else { models[0].clone() };
            (models, m)
        };

        Ok(ChatApp {
            gui: Gui::new(ctx),
            client,
            provider: provider.clone(),
            providers,
            model: model.clone(),
            openrouter_model: if provider == "OpenRouter" { model.clone() } else { openrouter_model },
            google_model: if provider == "Google" { model.clone() } else { google_model },
            openrouter_api_key,
            google_api_key,
            messages: Vec::new(),
            input: String::new(),
            models,
            rate_limiter: Arc::new(Mutex::new(RateLimiter::new(Duration::from_millis(200)))),
            error: None,
            request_initial_focus: true,
            pending: None,
            pending_input: None,
            request_started: None,
        })
    }

    fn is_loading(&self) -> bool {
        self.pending.is_some()
    }

    fn start_send(&mut self) {
        if self.is_loading() || self.input.trim().is_empty() {
            return;
        }

        const MAX_INPUT_LENGTH: usize = 4000;
        let sanitized_input = sanitize_input(&self.input);
        if sanitized_input.chars().count() > MAX_INPUT_LENGTH {
            self.error = Some(format!(
                "Input exceeds maximum length of {} characters",
                MAX_INPUT_LENGTH
            ));
            return;
        }
        self.error = None;

        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: sanitized_input.clone(),
        });
        self.pending_input = Some(sanitized_input);
        self.input.clear();
        self.request_started = Some(Instant::now());

        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);

        let client = self.client.clone();
        let provider = self.provider.clone();
        let openrouter_api_key = self.openrouter_api_key.clone();
        let google_api_key = self.google_api_key.clone();
        let model = self.model.clone();
        let messages = self.messages.clone();
        let rate_limiter = Arc::clone(&self.rate_limiter);
        thread::spawn(move || {
            let result = perform_chat_request(
                &client,
                &provider,
                &openrouter_api_key,
                &google_api_key,
                &model,
                messages,
                &rate_limiter,
            )
            .map_err(|e| e.to_string());
            let _ = tx.send(result);
        });
    }

    fn poll_pending(&mut self) {
        enum Outcome {
            Done(Result<String, String>),
            Waiting,
            Gone,
        }
        let outcome = match &self.pending {
            Some(receiver) => match receiver.try_recv() {
                Ok(result) => Outcome::Done(result),
                Err(mpsc::TryRecvError::Empty) => Outcome::Waiting,
                Err(mpsc::TryRecvError::Disconnected) => Outcome::Gone,
            },
            None => return,
        };

        match outcome {
            Outcome::Waiting => {}
            Outcome::Done(Ok(content)) => {
                self.messages.push(ChatMessage {
                    role: "assistant".to_string(),
                    content,
                });
                self.pending = None;
                self.pending_input = None;
                self.request_started = None;
            }
            Outcome::Done(Err(error)) => self.fail_pending(error),
            Outcome::Gone => {
                self.fail_pending("Request thread terminated unexpectedly".to_string())
            }
        }
    }

    fn fail_pending(&mut self, error: String) {
        if let Some(text) = self.pending_input.take() {
            let is_ours = matches!(
                self.messages.last(),
                Some(msg) if msg.role == "user" && msg.content == text
            );
            if is_ours {
                self.messages.pop();
            }
            if self.input.is_empty() {
                self.input = text;
            }
        }
        eprintln!("Error sending message: {}", error);
        self.error = Some(error);
        self.pending = None;
        self.request_started = None;
    }
}

impl event::EventHandler for ChatApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        self.poll_pending();

        let gui_ctx = self.gui.ctx();
        let mut send_requested = false;

        egui::TopBottomPanel::top("model_panel").show(&gui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Provider:");
                let old_provider = self.provider.clone();
                egui::ComboBox::from_id_source("provider_selector")
                    .selected_text(&self.provider)
                    .show_ui(ui, |ui| {
                        for provider in &self.providers {
                            ui.selectable_value(&mut self.provider, provider.clone(), provider);
                        }
                    });

                if self.provider != old_provider {
                    if self.provider == "Google" {
                        self.models = vec![
                            "gemini-flash-lite-latest".to_string(),
                            "gemini-1.5-flash".to_string(),
                            "gemini-1.5-pro".to_string(),
                        ];
                        self.model = self.google_model.clone();
                        if !self.models.contains(&self.model) {
                            self.model = self.models[0].clone();
                        }
                    } else {
                        self.models = vec![
                            "openrouter/free".to_string(),
                            "openrouter/auto".to_string(),
                            "anthropic/claude-3.5-sonnet".to_string(),
                            "openai/gpt-4o-mini".to_string(),
                            "google/gemini-2.0-flash".to_string(),
                        ];
                        self.model = self.openrouter_model.clone();
                        if !self.models.contains(&self.model) {
                            self.model = self.models[0].clone();
                        }
                    }
                }

                ui.add_space(16.0);
                ui.label("Model:");
                egui::ComboBox::from_id_source("model_selector")
                    .selected_text(&self.model)
                    .show_ui(ui, |ui| {
                        for model in &self.models {
                            ui.selectable_value(&mut self.model, model.clone(), model);
                        }
                    });

                if self.provider == "Google" {
                    self.google_model = self.model.clone();
                } else {
                    self.openrouter_model = self.model.clone();
                }
            });
        });

        egui::TopBottomPanel::bottom("input_panel").show(&gui_ctx, |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let send_clicked = ui
                    .add_enabled(!self.is_loading(), egui::Button::new("Send"))
                    .clicked();

                let input_response = ui.add(
                    egui::TextEdit::singleline(&mut self.input)
                        .hint_text("Type a message and press Enter...")
                        .desired_width(f32::INFINITY),
                );

                if self.request_initial_focus {
                    input_response.request_focus();
                    self.request_initial_focus = false;
                }

                let enter_pressed =
                    input_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if send_clicked || enter_pressed {
                    input_response.request_focus();
                    if !self.is_loading() {
                        send_requested = true;
                    }
                }
            });

            if let Some(error) = &self.error {
                ui.label(egui::RichText::new(error).color(egui::Color32::RED));
            }
        });

        egui::CentralPanel::default().show(&gui_ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    for msg in &self.messages {
                        let label = if msg.role == "user" { "You:" } else { "Assistant:" };
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new(label).strong());
                        });
                        ui.label(&msg.content);
                        ui.add_space(8.0);
                    }
                    if let Some(started) = self.request_started {
                        let dots = (started.elapsed().as_millis() / 400 % 3 + 1) as usize;
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Assistant:").strong());
                        });
                        ui.label(format!("chat {}", ".".repeat(dots)));
                        ui.add_space(8.0);
                    }
                    if self.messages.is_empty() {
                        ui.label("Type a message below and press Enter to send it.");
                    }
                });
        });

        if send_requested {
            self.start_send();
        }

        self.gui.update(ctx);
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(
            ctx,
            graphics::Color::from_rgb(240, 248, 255),
        );
        canvas.draw(&self.gui, graphics::DrawParam::default());
        canvas.finish(ctx)?;
        Ok(())
    }

    fn text_input_event(
        &mut self,
        _ctx: &mut Context,
        character: char,
    ) -> GameResult {
        self.gui.input.text_input_event(character);
        Ok(())
    }

    fn mouse_wheel_event(
        &mut self,
        _ctx: &mut Context,
        x: f32,
        y: f32,
    ) -> GameResult {
        self.gui.input.mouse_wheel_event(x, y);
        Ok(())
    }

    fn resize_event(
        &mut self,
        _ctx: &mut Context,
        width: f32,
        height: f32,
    ) -> GameResult {
        self.gui.input.resize_event(width, height);
        Ok(())
    }
}

pub fn main() -> GameResult {
    let window_mode = ggez::conf::WindowMode::default().dimensions(800.0, 600.0);
    let window_setup = WindowSetup::default().title("chat");
    let cb = ContextBuilder::new("chat", "ggez")
        .window_mode(window_mode);
    let (mut ctx, event_loop) = cb.window_setup(window_setup).build()?;
    let state = ChatApp::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
