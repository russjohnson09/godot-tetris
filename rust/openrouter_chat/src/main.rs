use ggez::{
    event,
    graphics,
    Context,
    ContextBuilder,
    GameResult,
};
use std::time::Duration;
use reqwest::blocking::Client;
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

        let mut messages = self.messages.clone();
        messages.push(ChatMessage {
            role: "user".to_string(),
            content: input_text.clone(),
        });

        let mut request = self.client
            .post("https://openrouter.ai/api/v1/chat/completions")
            .json(&ChatRequest {
                model: self.model.clone(),
                messages: messages.clone(),
            });

        if let Some(key) = &self.api_key {
            request = request.header("Authorization", format!("Bearer {}", key));
        }

        let response = request.send()?.error_for_status()?;
        let body: ChatResponse = response.json()?;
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
    let cb = ContextBuilder::new("openrouter_chat", "ggez")
        .window_mode(ggez::conf::WindowMode::default().dimensions(800.0, 600.0));
    let (mut ctx, event_loop) = cb.build()?;
    let state = ChatApp::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}