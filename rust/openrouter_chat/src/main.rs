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
    client: Client,
    model: String,
    api_key: Option<String>,
    messages: Vec<ChatMessage>,
    input: String,
    models: Vec<String>,
    selected_model_idx: usize,
    show_models: bool,
    rate_limiter: RateLimiter,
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
    fn new(_ctx: &mut Context) -> GameResult<ChatApp> {
        if let Err(e) = dotenv() {
            eprintln!("Warning: could not load .env file: {}", e);
        }
        let model = std::env::var("OPENROUTER_MODEL")
            .unwrap_or_else(|_| "openrouter/openrouter/free".to_string());
        let api_key = std::env::var("OPENROUTER_API_KEY").ok();

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| Client::new());

        let models = vec![
            "openrouter/openrouter/free".to_string(),
            "openrouter/auto".to_string(),
            "anthropic/claude-3.5-sonnet".to_string(),
            "openai/gpt-4o-mini".to_string(),
            "google/gemini-2.0-flash".to_string(),
        ];

        let selected_model_idx = models
            .iter()
            .position(|m| m == &model)
            .unwrap_or(0);

        Ok(ChatApp {
            client,
            model,
            api_key,
            messages: Vec::new(),
            input: String::new(),
            models,
            selected_model_idx,
            show_models: false,
            rate_limiter: RateLimiter::new(Duration::from_millis(200)),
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
        self.input.clear();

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

        Ok(content)
    }
}

impl event::EventHandler for ChatApp {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(
            ctx,
            graphics::Color::from_rgb(240, 248, 255),
        );

        let mut y = 10.0;
        for msg in &self.messages {
            let mut text = graphics::Text::new(&msg.content);
            text.set_scale(24.0);
            canvas.draw(
                &text,
                graphics::DrawParam::default().dest(ggez::glam::Vec2::new(10.0, y)),
            );
            y += 30.0;
        }

        let mut model_label = graphics::Text::new(format!("Model: {}", self.model));
        model_label.set_scale(18.0);
        canvas.draw(
            &model_label,
            graphics::DrawParam::default().dest(ggez::glam::Vec2::new(10.0, y)),
        );
        y += 25.0;

        if self.show_models {
            for (i, m) in self.models.iter().enumerate() {
                let prefix = if i == self.selected_model_idx { "▶ " } else { "  " };
                let text = format!("{}{}", prefix, m);
                let mut model_text = graphics::Text::new(text);
                model_text.set_scale(18.0);
                canvas.draw(
                    &model_text,
                    graphics::DrawParam::default().dest(ggez::glam::Vec2::new(10.0, y)),
                );
                y += 22.0;
            }
        } else {
            let mut hint = graphics::Text::new("Press M to open model dropdown");
            hint.set_scale(14.0);
            canvas.draw(
                &hint,
                graphics::DrawParam::default().dest(ggez::glam::Vec2::new(10.0, y)),
            );
        }

        let input_rect = graphics::Mesh::new_rectangle(
            ctx,
            graphics::DrawMode::fill(),
            graphics::Rect::new(10.0, 540.0, 780.0, 40.0),
            graphics::Color::from_rgb(255, 255, 255),
        )?;
        canvas.draw(&input_rect, graphics::DrawParam::default());

        let mut input_text = graphics::Text::new(&self.input);
        input_text.set_scale(24.0);
        canvas.draw(
            &input_text,
            graphics::DrawParam::default().dest(ggez::glam::Vec2::new(15.0, 545.0)),
        );

        canvas.finish(ctx)?;
        Ok(())
    }

    fn key_down_event(
        &mut self,
        _ctx: &mut Context,
        input: ggez::input::keyboard::KeyInput,
        _repeat: bool,
    ) -> GameResult {
        match input.event.logical_key {
            ggez::input::keyboard::Key::Character(c) => {
                if c == "m" {
                    self.show_models = !self.show_models;
                } else if !self.show_models {
                    self.input.push_str(&c);
                }
            }
            ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::Enter) => {
                if self.show_models {
                    if let Some(model) = self.models.get(self.selected_model_idx) {
                        self.model = model.clone();
                    }
                    self.show_models = false;
                } else if let Ok(_response) = self.send_message() {}
            }
            ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::Backspace) => {
                self.input.pop();
            }
            ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::ArrowUp) => {
                if self.show_models && self.selected_model_idx > 0 {
                    self.selected_model_idx -= 1;
                }
            }
            ggez::input::keyboard::Key::Named(ggez::winit::keyboard::NamedKey::ArrowDown) => {
                if self.show_models && self.selected_model_idx + 1 < self.models.len() {
                    self.selected_model_idx += 1;
                }
            }
            _ => {}
        }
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
