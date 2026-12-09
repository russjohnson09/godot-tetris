use godot::prelude::*;
use openrouter_chat_core::{
    build_client, default_rate_limiter, sanitize_input, spawn_chat_request, ChatMessage,
    ChatRequestParams, RateLimiter,
};
use reqwest::blocking::Client;
use std::sync::{mpsc, Arc, Mutex};

struct OpenRouterChatExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OpenRouterChatExtension {}

#[derive(GodotClass)]
#[class(base=Node)]
pub struct OpenRouterChatCore {
    base: Base<Node>,
    client: Client,
    provider: GString,
    model: GString,
    openrouter_api_key: Option<String>,
    google_api_key: Option<String>,
    messages: Vec<ChatMessage>,
    rate_limiter: Arc<Mutex<RateLimiter>>,
    pending: Option<mpsc::Receiver<Result<String, String>>>,
    last_error: GString,
}

#[godot_api]
impl INode for OpenRouterChatCore {
    fn init(base: Base<Node>) -> Self {
        let client = build_client();

        Self {
            base,
            client,
            provider: "OpenRouter".into(),
            model: "openrouter/free".into(),
            openrouter_api_key: std::env::var("OPENROUTER_API_KEY").ok(),
            google_api_key: std::env::var("GOOGLE_GENERATIVE_AI_API_KEY").ok(),
            messages: Vec::new(),
            rate_limiter: default_rate_limiter(),
            pending: None,
            last_error: "".into(),
        }
    }

    fn ready(&mut self) {
        godot_print!("OpenRouterChatCore ready");
        self.base_mut().set_process(true);
    }

    fn process(&mut self, _delta: f64) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(Ok(content)) => {
                    self.messages.push(ChatMessage {
                        role: "assistant".to_string(),
                        content,
                    });
                    self.pending = None;
                    self.last_error = "".into();
                }
                Ok(Err(e)) => {
                    self.last_error = e.into();
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.last_error = "Request thread disconnected".into();
                    self.pending = None;
                }
            }
        }
    }
}

#[godot_api]
impl OpenRouterChatCore {
    #[func]
    fn set_provider(&mut self, provider: GString) {
        self.provider = provider;
    }

    #[func]
    fn set_model(&mut self, model: GString) {
        self.model = model;
    }

    #[func]
    fn set_openrouter_api_key(&mut self, key: GString) {
        self.openrouter_api_key = Some(key.to_string());
    }

    #[func]
    fn set_google_api_key(&mut self, key: GString) {
        self.google_api_key = Some(key.to_string());
    }

    #[func]
    fn send_message(&mut self, text: GString) -> bool {
        if self.pending.is_some() {
            return false;
        }
        let sanitized = sanitize_input(&text.to_string());
        if sanitized.trim().is_empty() {
            return false;
        }

        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: sanitized.clone(),
        });

        self.pending = Some(spawn_chat_request(ChatRequestParams {
            client: self.client.clone(),
            provider: self.provider.to_string(),
            openrouter_api_key: self.openrouter_api_key.clone(),
            google_api_key: self.google_api_key.clone(),
            model: self.model.to_string(),
            messages: self.messages.clone(),
            rate_limiter: Arc::clone(&self.rate_limiter),
        }));

        true
    }

    #[func]
    fn is_loading(&self) -> bool {
        self.pending.is_some()
    }

    #[func]
    fn get_last_error(&self) -> GString {
        self.last_error.clone()
    }

    #[func]
    fn get_message_count(&self) -> i32 {
        self.messages.len() as i32
    }

    #[func]
    fn get_message_role(&self, index: i32) -> GString {
        if let Some(msg) = self.messages.get(index as usize) {
            msg.role.clone().into()
        } else {
            "".into()
        }
    }

    #[func]
    fn get_message_content(&self, index: i32) -> GString {
        if let Some(msg) = self.messages.get(index as usize) {
            msg.content.clone().into()
        } else {
            "".into()
        }
    }
}
