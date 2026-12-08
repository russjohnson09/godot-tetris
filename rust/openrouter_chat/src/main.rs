use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Serialize)]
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model =
        env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "openrouter/openrouter/free".to_string());
    let api_key = env::var("OPENROUTER_API_KEY").ok();

    let client = Client::new();
    let mut request = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .json(&ChatRequest {
            model,
            messages: vec![ChatMessage {
                role: "user".to_string(),
                content: "Hello, OpenRouter!".to_string(),
            }],
        });

    if let Some(key) = api_key {
        request = request.header("Authorization", format!("Bearer {}", key));
    }

    let response = request.send()?.error_for_status()?;
    let body: ChatResponse = response.json()?;
    let content = match body.choices.first() {
        Some(choice) => choice.message.content.clone(),
        None => "No choices in response".to_string(),
    };
    println!("Response: {}", content);
    Ok(())
}