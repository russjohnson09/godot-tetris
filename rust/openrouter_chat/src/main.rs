use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::env;
use std::io::Write;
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

fn send_message(client: &Client, model: &str, api_key: Option<&str>, messages: &mut Vec<ChatMessage>) -> Result<String, Box<dyn std::error::Error>> {
    let mut request = client
        .post("https://openrouter.ai/api/v1/chat/completions")
        .json(&ChatRequest {
            model: model.to_string(),
            messages: messages.clone(),
        });

    // println!("{}", model.to_string());
    // println!("{}",  messages.clone());
    // println!("{}",  api_key);
    if let Some(key) = api_key {
        request = request.header("Authorization", format!("Bearer {}", key));
        // println!("{}",  key);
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

    Ok(content)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load variables from a local .env file (if it exists).
    if let Err(e) = dotenv() {
        eprintln!("Warning: could not load .env file: {}", e);
    }

    let model =
        env::var("OPENROUTER_MODEL").unwrap_or_else(|_| "openrouter/openrouter/free".to_string());
    let api_key = env::var("OPENROUTER_API_KEY").ok();

    let client = Client::new();
    let mut messages: Vec<ChatMessage> = Vec::new();
    println!("{}", model.to_string());

    loop {
        print!("You: ");
        std::io::stdout().flush().unwrap();

        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.eq_ignore_ascii_case("quit") || input.eq_ignore_ascii_case("exit") {
            break;
        }

        messages.push(ChatMessage {
            role: "user".to_string(),
            content: input.to_string(),
        });

        match send_message(&client, &model, api_key.as_deref(), &mut messages) {
            Ok(content) => println!("Assistant: {}", content),
            Err(e) => println!("Error: {:#?}", e),
        }
    }

    println!("Goodbye!");
    Ok(())
}