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
use std::time::{Duration, Instant, SystemTime};
use reqwest::blocking::Client;
use reqwest::header::HeaderMap;
use serde::{Deserialize, Serialize};
use dotenvy::dotenv;

#[derive(Debug, Serialize, Clone)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Serialize, Clone)]
struct GoogleContent {
    role: String,
    parts: Vec<GooglePart>,
}

#[derive(Debug, Serialize, Clone)]
struct GooglePart {
    text: String,
}

#[derive(Debug, Serialize)]
struct GoogleChatRequest {
    contents: Vec<GoogleContent>,
}

#[derive(Debug, Deserialize)]
struct GoogleChatResponse {
    candidates: Option<Vec<GoogleCandidate>>,
}

#[derive(Debug, Deserialize)]
struct GoogleCandidate {
    content: Option<GoogleContentResponse>,
}

#[derive(Debug, Deserialize)]
struct GoogleContentResponse {
    parts: Option<Vec<GooglePartResponse>>,
}

#[derive(Debug, Deserialize)]
struct GooglePartResponse {
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessageResponse,
}

#[derive(Debug, Deserialize)]
struct ChatMessageResponse {
    content: String,
}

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
    /// Shared with the background request thread so rate limiting (which may
    /// sleep) never blocks the UI thread.
    rate_limiter: Arc<Mutex<RateLimiter>>,
    /// Last send error, shown in the input panel so failures are visible in the GUI.
    error: Option<String>,
    /// Focus the input box once on the first frame so the user can type immediately.
    request_initial_focus: bool,
    /// Receiver for the in-flight chat request running on a worker thread.
    /// `Some` while waiting for the assistant's reply; polled once per frame
    /// with `try_recv` so the window stays responsive (no blocking recv).
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    /// Sanitized text of the user message currently in flight. Kept so a
    /// failed request can roll back the optimistic user message in the
    /// history and restore the text into the input box for a retry.
    pending_input: Option<String>,
    /// When the in-flight request was started; drives the animated
    /// "chat ..." loading indicator. `Some` exactly while `pending` is.
    request_started: Option<Instant>,
}

/// Client-side rate limiter: enforces a minimum interval between API requests.
struct RateLimiter {
    min_interval: Duration,
    last_request: Option<Instant>,
}

impl RateLimiter {
    fn new(min_interval: Duration) -> Self {
        RateLimiter {
            min_interval,
            last_request: None,
        }
    }

    /// Sleeps until the minimum interval has elapsed since the last request,
    /// then records the current time as the new last request.
    fn wait(&mut self) {
        if let Some(last) = self.last_request {
            let elapsed = last.elapsed();
            if elapsed < self.min_interval {
                thread::sleep(self.min_interval - elapsed);
            }
        }
        self.last_request = Some(Instant::now());
    }
}

fn sanitize_input(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{0000}'..='\u{0008}' | '\u{000b}' | '\u{000c}' | '\u{000e}'..='\u{001f}' | '\u{007f}' => {
                continue;
            }
            _ => result.push(ch),
        }
    }
    result
}

/// Parses a `Retry-After` header value into a delay.
///
/// The header may either be a delta in seconds (e.g. `120`) or an HTTP-date
/// (e.g. `Sun, 06 Nov 1994 08:49:37 GMT`). Returns `None` if the header is
/// missing or cannot be parsed.
fn parse_retry_after(headers: &HeaderMap) -> Option<Duration> {
    let value = headers.get("retry-after")?.to_str().ok()?;
    if let Ok(secs) = value.trim().parse::<u64>() {
        return Some(Duration::from_secs(secs));
    }
    let target = parse_http_date(value)?;
    target.duration_since(SystemTime::now()).ok()
}

/// Parses an HTTP-date in IMF-fixdate format (`Sun, 06 Nov 1994 08:49:37 GMT`)
/// into a `SystemTime`.
fn parse_http_date(value: &str) -> Option<SystemTime> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let mut parts: Vec<&str> = value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();
    // Skip the leading weekday name when present: [day, mon, year, time, zone]
    if !parts.is_empty() && WEEKDAYS.iter().any(|d| d.eq_ignore_ascii_case(parts[0])) {
        parts.remove(0);
    }
    if parts.len() != 5 {
        return None;
    }
    let day: i64 = parts[0].parse().ok()?;
    let month = MONTHS.iter().position(|m| m.eq_ignore_ascii_case(parts[1]))? as i64 + 1;
    let year: i64 = parts[2].parse().ok()?;
    let time: Vec<&str> = parts[3].split(':').collect();
    if time.len() != 3 {
        return None;
    }
    let hour: i64 = time[0].parse().ok()?;
    let minute: i64 = time[1].parse().ok()?;
    let second: i64 = time[2].parse().ok()?;

    let days = days_from_civil(year, month, day);
    let seconds = days * 86_400 + hour * 3600 + minute * 60 + second;
    if seconds < 0 {
        return None;
    }
    Some(SystemTime::UNIX_EPOCH + Duration::from_secs(seconds as u64))
}

/// Days since the Unix epoch for a civil (proleptic Gregorian) date.
/// Based on Howard Hinnant's date algorithms.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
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

    /// Whether a chat request is currently in flight on the worker thread.
    fn is_loading(&self) -> bool {
        self.pending.is_some()
    }

    /// Starts sending the current input as a chat request on a background
    /// thread, returning immediately so the UI stays responsive.
    ///
    /// The user message is shown in the history right away (and the input
    /// box cleared so the user can type ahead); if the request later fails,
    /// [`ChatApp::fail_pending`] rolls the message back and restores the
    /// text for a retry. Validation errors (empty / over-length input) are
    /// reported synchronously via `self.error` since they cost nothing.
    /// Does nothing while a previous request is still in flight.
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

        // Optimistically show the user's message; rolled back on failure.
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

    /// Polls the in-flight request (if any) without blocking: appends the
    /// assistant reply on success, or rolls back on failure. Called once per
    /// frame from `update`; while still waiting it does nothing and the
    /// "chat ..." indicator stays on screen.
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

    /// Ends the in-flight request as failed: removes the optimistic user
    /// message from the history, restores its text into the input box (if
    /// the user has not typed something new in the meantime) so it can be
    /// retried/edited, and surfaces the error in the input panel.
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

/// Performs the blocking chat request on a worker thread.
///
/// Kept off the UI thread (see `ChatApp::start_send`) so rate-limit and
/// `Retry-After` sleeps plus the network wait can never freeze the window;
/// the result is delivered back over an mpsc channel. Returns the
/// assistant's reply text.
fn perform_chat_request(
    client: &Client,
    provider: &str,
    openrouter_api_key: &Option<String>,
    google_api_key: &Option<String>,
    model: &str,
    messages: Vec<ChatMessage>,
    rate_limiter: &Arc<Mutex<RateLimiter>>,
) -> Result<String, Box<dyn std::error::Error>> {
    // Client-side rate limiting: ensure a minimum interval between requests.
    // Runs here so the sleep happens on the worker thread, not the UI thread.
    {
        let mut limiter = rate_limiter
            .lock()
            .map_err(|_| "rate limiter unavailable")?;
        limiter.wait();
    }

    if provider == "Google" {
        let google_contents: Vec<GoogleContent> = messages
            .iter()
            .map(|msg| {
                let role = if msg.role == "assistant" {
                    "model".to_string()
                } else {
                    "user".to_string()
                };
                GoogleContent {
                    role,
                    parts: vec![GooglePart {
                        text: msg.content.clone(),
                    }],
                }
            })
            .collect();

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            model
        );
        let build_request = |contents: &Vec<GoogleContent>| -> reqwest::blocking::RequestBuilder {
            let mut req = client.post(&url).json(&GoogleChatRequest {
                contents: contents.clone(),
            });
            if let Some(key) = google_api_key {
                req = req.query(&[("key", key)]);
            }
            req
        };

        let mut response = build_request(&google_contents).send()?;
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            if let Some(retry_after) = parse_retry_after(response.headers()) {
                thread::sleep(retry_after);
            }
            response = build_request(&google_contents).send()?;
        }
        let body: GoogleChatResponse = response.error_for_status()?.json()?;
        let text = body
            .candidates
            .and_then(|c| c.into_iter().next())
            .and_then(|c| c.content)
            .and_then(|c| c.parts)
            .and_then(|parts| parts.into_iter().next())
            .and_then(|p| p.text)
            .unwrap_or_else(|| "No text in response".to_string());
        Ok(text)
    } else {
        let build_request = |messages: &Vec<ChatMessage>| -> reqwest::blocking::RequestBuilder {
            let mut request = client
                .post("https://openrouter.ai/api/v1/chat/completions")
                .json(&ChatRequest {
                    model: model.to_string(),
                    messages: messages.clone(),
                });

            if let Some(key) = openrouter_api_key {
                request = request.header("Authorization", format!("Bearer {}", key));
            }

            request
        };

        let mut response = build_request(&messages).send()?;

        // Respect Retry-After headers on rate-limit responses.
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            if let Some(retry_after) = parse_retry_after(response.headers()) {
                thread::sleep(retry_after);
            }
            response = build_request(&messages).send()?;
        }
        let body: ChatResponse = response.error_for_status()?.json()?;
        Ok(match body.choices.first() {
            Some(choice) => choice.message.content.clone(),
            None => "No choices in response".to_string(),
        })
    }
}

impl event::EventHandler for ChatApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        // Collect the worker thread's reply (if it has arrived) without
        // blocking, so the window never freezes waiting on the network.
        self.poll_pending();

        let gui_ctx = self.gui.ctx();
        let mut send_requested = false;

        // Model selector pinned to the top, chat history in the middle and the
        // message input pinned to the bottom. Using separate panels (instead of
        // stacking everything in one CentralPanel) guarantees the input box is
        // always visible: a full-height ScrollArea in the centre panel can no
        // longer push the widgets below it off-screen.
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
            // Right-to-left so the Send button is anchored to the right edge and
            // the TextEdit fills the remaining width without pushing it off-screen.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Disabled while a request is in flight: one request at a time.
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

                // Canonical egui singleline submit pattern: pressing Enter makes a
                // singleline TextEdit surrender focus (see egui::TextEdit docs).
                let enter_pressed =
                    input_response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

                if send_clicked || enter_pressed {
                    // Keep focus in the box so the user can type the next message
                    // straight away (also after a failed send, to retry/edit it).
                    input_response.request_focus();
                    // While the previous reply is still on its way, Enter just
                    // keeps focus; the typed text stays for the next send.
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
            // Chat display in a scroll area filling the space between the panels.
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
                        // Animated "chat ..." indicator while the reply is on
                        // its way; cycles through 1-3 dots every 400 ms.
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
            // Fire-and-forget: the request runs on a worker thread and the
            // result is picked up by poll_pending() on a later frame, so this
            // never blocks the UI.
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
