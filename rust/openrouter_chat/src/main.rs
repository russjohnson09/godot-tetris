use ggegui::{egui, Gui};
use ggez::{
    event,
    graphics,
    Context,
    ContextBuilder,
    GameResult,
};
use ggez::conf::WindowSetup;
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
    model: String,
    api_key: Option<String>,
    messages: Vec<ChatMessage>,
    input: String,
    models: Vec<String>,
    rate_limiter: RateLimiter,
    /// Last send error, shown in the input panel so failures are visible in the GUI.
    error: Option<String>,
    /// Focus the input box once on the first frame so the user can type immediately.
    request_initial_focus: bool,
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
                std::thread::sleep(self.min_interval - elapsed);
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
        let model = std::env::var("OPENROUTER_MODEL")
            .unwrap_or_else(|_| "openrouter/free".to_string());
        let api_key = std::env::var("OPENROUTER_API_KEY").ok();

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| Client::new());

        let models = vec![
            "openrouter/free".to_string(),
            "openrouter/auto".to_string(),
            "anthropic/claude-3.5-sonnet".to_string(),
            "openai/gpt-4o-mini".to_string(),
            "google/gemini-2.0-flash".to_string(),
        ];

        Ok(ChatApp {
            gui: Gui::new(ctx),
            client,
            model,
            api_key,
            messages: Vec::new(),
            input: String::new(),
            models,
            rate_limiter: RateLimiter::new(Duration::from_millis(200)),
            error: None,
            request_initial_focus: true,
        })
    }

    fn send_message(&mut self) -> Result<String, Box<dyn std::error::Error>> {
        if self.input.trim().is_empty() {
            return Ok(String::new());
        }

        const MAX_INPUT_LENGTH: usize = 4000;
        let sanitized_input = sanitize_input(&self.input);
        if sanitized_input.chars().count() > MAX_INPUT_LENGTH {
            return Err(format!("Input exceeds maximum length of {} characters", MAX_INPUT_LENGTH).into());
        }

        let input_text = sanitized_input;

        // Client-side rate limiting: ensure a minimum interval between requests.
        self.rate_limiter.wait();

        let mut messages = self.messages.clone();
        messages.push(ChatMessage {
            role: "user".to_string(),
            content: input_text.clone(),
        });

        let build_request = |app: &ChatApp| -> reqwest::blocking::RequestBuilder {
            let mut request = app.client
                .post("https://openrouter.ai/api/v1/chat/completions")
                .json(&ChatRequest {
                    model: app.model.clone(),
                    messages: messages.clone(),
                });

            if let Some(key) = &app.api_key {
                request = request.header("Authorization", format!("Bearer {}", key));
            }

            request
        };

        let mut response = build_request(self).send()?;

        // Respect Retry-After headers on rate-limit responses.
        if response.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
            if let Some(retry_after) = parse_retry_after(response.headers()) {
                std::thread::sleep(retry_after);
            }
            response = build_request(self).send()?;
        }
        let body: ChatResponse = response.error_for_status()?.json()?;
        let content = match body.choices.first() {
            Some(choice) => choice.message.content.clone(),
            None => "No choices in response".to_string(),
        };

        messages.push(ChatMessage {
            role: "assistant".to_string(),
            content: content.clone(),
        });
        self.messages = messages;

        // Only clear the input box once the message has been sent successfully,
        // so a failed send does not lose what the user typed (they can retry/edit).
        self.input.clear();

        Ok(content)
    }
}

impl event::EventHandler for ChatApp {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        let gui_ctx = self.gui.ctx();
        let mut send_requested = false;

        // Model selector pinned to the top, chat history in the middle and the
        // message input pinned to the bottom. Using separate panels (instead of
        // stacking everything in one CentralPanel) guarantees the input box is
        // always visible: a full-height ScrollArea in the centre panel can no
        // longer push the widgets below it off-screen.
        egui::TopBottomPanel::top("model_panel").show(&gui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Model:");
                egui::ComboBox::from_id_source("model_selector")
                    .selected_text(&self.model)
                    .show_ui(ui, |ui| {
                        for model in &self.models {
                            ui.selectable_value(&mut self.model, model.clone(), model);
                        }
                    });
            });
        });

        egui::TopBottomPanel::bottom("input_panel").show(&gui_ctx, |ui| {
            // Right-to-left so the Send button is anchored to the right edge and
            // the TextEdit fills the remaining width without pushing it off-screen.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let send_clicked = ui.button("Send").clicked();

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
                    send_requested = true;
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
                    if self.messages.is_empty() {
                        ui.label("Type a message below and press Enter to send it.");
                    }
                });
        });

        if send_requested {
            match self.send_message() {
                Ok(_) => self.error = None,
                Err(e) => {
                    eprintln!("Error sending message: {}", e);
                    eprintln!("Error sending message: {:?}", e);
                    self.error = Some(e.to_string());
                }
            }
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
