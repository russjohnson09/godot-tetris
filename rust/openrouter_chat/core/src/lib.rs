use reqwest::blocking::Client;
use reqwest::header::HeaderMap;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

pub mod secret_store;

/// Default timeout applied to chat HTTP requests.
pub const DEFAULT_REQUEST_TIMEOUT: Duration = Duration::from_secs(300);
/// Default minimum interval enforced between outbound chat requests.
pub const DEFAULT_RATE_LIMIT_INTERVAL: Duration = Duration::from_millis(200);

/// Builds the blocking HTTP client used for chat requests with the default
/// request timeout, falling back to a default client if configuration fails.
pub fn build_client() -> Client {
    Client::builder()
        .timeout(DEFAULT_REQUEST_TIMEOUT)
        .build()
        .unwrap_or_else(|_| Client::new())
}

/// Creates a [`RateLimiter`] using the default request interval, wrapped for
/// shared use across threads.
pub fn default_rate_limiter() -> Arc<Mutex<RateLimiter>> {
    Arc::new(Mutex::new(RateLimiter::new(DEFAULT_RATE_LIMIT_INTERVAL)))
}

/// Owned inputs required to execute a chat request on a background thread.
pub struct ChatRequestParams {
    pub client: Client,
    pub provider: String,
    pub openrouter_api_key: Option<String>,
    pub google_api_key: Option<String>,
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub rate_limiter: Arc<Mutex<RateLimiter>>,
}

/// Spawns a chat request on a worker thread and returns a receiver for the
/// result. This avoids duplicating the thread + mpsc channel pattern across
/// front-ends (ggez, Godot, etc.).
pub fn spawn_chat_request(params: ChatRequestParams) -> mpsc::Receiver<Result<String, String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = perform_chat_request(
            &params.client,
            &params.provider,
            &params.openrouter_api_key,
            &params.google_api_key,
            &params.model,
            params.messages,
            &params.rate_limiter,
        )
        .map_err(|e| e.to_string());
        let _ = tx.send(result);
    });
    rx
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Serialize, Clone)]
pub struct GoogleContent {
    pub role: String,
    pub parts: Vec<GooglePart>,
}

#[derive(Debug, Serialize, Clone)]
pub struct GooglePart {
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct GoogleChatRequest {
    pub contents: Vec<GoogleContent>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleChatResponse {
    pub candidates: Option<Vec<GoogleCandidate>>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleCandidate {
    pub content: Option<GoogleContentResponse>,
}

#[derive(Debug, Deserialize)]
pub struct GoogleContentResponse {
    pub parts: Option<Vec<GooglePartResponse>>,
}

#[derive(Debug, Deserialize)]
pub struct GooglePartResponse {
    pub text: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ChatResponse {
    pub choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
pub struct ChatChoice {
    pub message: ChatMessageResponse,
}

#[derive(Debug, Deserialize)]
pub struct ChatMessageResponse {
    pub content: String,
}

/// Client-side rate limiter: enforces a minimum interval between API requests.
pub struct RateLimiter {
    min_interval: Duration,
    last_request: Option<Instant>,
}

impl RateLimiter {
    pub fn new(min_interval: Duration) -> Self {
        RateLimiter {
            min_interval,
            last_request: None,
        }
    }

    /// Sleeps until the minimum interval has elapsed since the last request,
    /// then records the current time as the new last request.
    pub fn wait(&mut self) {
        if let Some(last) = self.last_request {
            let elapsed = last.elapsed();
            if elapsed < self.min_interval {
                thread::sleep(self.min_interval - elapsed);
            }
        }
        self.last_request = Some(Instant::now());
    }
}

pub fn sanitize_input(input: &str) -> String {
    let mut result = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{0000}'..='\u{0008}'
            | '\u{000b}'
            | '\u{000c}'
            | '\u{000e}'..='\u{001f}'
            | '\u{007f}' => {
                continue;
            }
            _ => result.push(ch),
        }
    }
    result
}

/// Parses a `Retry-After` header value into a delay.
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
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let mut parts: Vec<&str> = value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect();
    if !parts.is_empty() && WEEKDAYS.iter().any(|d| d.eq_ignore_ascii_case(parts[0])) {
        parts.remove(0);
    }
    if parts.len() != 5 {
        return None;
    }
    let day: i64 = parts[0].parse().ok()?;
    let month = MONTHS
        .iter()
        .position(|m| m.eq_ignore_ascii_case(parts[1]))? as i64
        + 1;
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

fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 };
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Performs the blocking chat request on a worker thread.
pub fn perform_chat_request(
    client: &Client,
    provider: &str,
    openrouter_api_key: &Option<String>,
    google_api_key: &Option<String>,
    model: &str,
    messages: Vec<ChatMessage>,
    rate_limiter: &Arc<Mutex<RateLimiter>>,
) -> Result<String, Box<dyn std::error::Error>> {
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
