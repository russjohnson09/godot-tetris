use godot::prelude::*;
use openrouter_chat_core::{
    ChatMessage, ChatRequestParams, RateLimiter, build_client, default_rate_limiter,
    sanitize_input, secret_store, spawn_chat_request,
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
            // A key saved in the OS credential store takes precedence over
            // the environment variable, which remains as a fallback (and is
            // the only source on platforms without a secure store).
            openrouter_api_key: secret_store::load_api_key("OpenRouter")
                .ok()
                .flatten()
                .or_else(|| std::env::var("OPENROUTER_API_KEY").ok()),
            google_api_key: secret_store::load_api_key("Google")
                .ok()
                .flatten()
                .or_else(|| std::env::var("GOOGLE_GENERATIVE_AI_API_KEY").ok()),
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
        self.openrouter_api_key = non_empty(key.to_string());
    }

    #[func]
    fn set_google_api_key(&mut self, key: GString) {
        self.google_api_key = non_empty(key.to_string());
    }

    /// Whether the running platform has a native secure credential store
    /// (Windows Credential Manager / Android Keystore) available.
    #[func]
    fn secure_storage_supported(&self) -> bool {
        secret_store::is_supported()
    }

    /// Persists the in-memory key for `provider` ("OpenRouter" or "Google")
    /// to the OS credential store. Returns `false` (with `get_last_error()`
    /// describing why) if no key has been entered or storage fails.
    #[func]
    fn store_api_key(&mut self, provider: GString) -> bool {
        let provider = provider.to_string();
        let normalized = match secret_store::normalize_provider(&provider) {
            Ok(normalized) => normalized,
            Err(e) => {
                self.last_error = e.into();
                return false;
            }
        };
        let key = match self.api_key_slot(&normalized) {
            Some(Some(key)) => key.clone(),
            _ => {
                self.last_error = format!("No API key entered to save for {provider}.").into();
                return false;
            }
        };
        match secret_store::store_api_key(&normalized, &key) {
            Ok(()) => {
                self.last_error = "".into();
                true
            }
            Err(e) => {
                self.last_error = format!("Could not save API key securely: {e}").into();
                false
            }
        }
    }

    /// Loads the stored key for `provider` into memory, replacing any
    /// in-memory key for that provider. Returns `false` if none is stored.
    #[func]
    fn load_api_key(&mut self, provider: GString) -> bool {
        let provider_name = provider.to_string();
        match secret_store::load_api_key(&provider_name) {
            Ok(Some(key)) => {
                if let Some(slot) = self.api_key_slot(&provider_name) {
                    *slot = non_empty(key);
                }
                self.last_error = "".into();
                true
            }
            Ok(None) => false,
            Err(e) => {
                self.last_error = format!("Could not load saved API key: {e}").into();
                false
            }
        }
    }

    /// Deletes the stored key for `provider` from the OS credential store and
    /// clears the in-memory copy for that provider.
    #[func]
    fn delete_api_key(&mut self, provider: GString) -> bool {
        let provider_name = provider.to_string();
        match secret_store::delete_api_key(&provider_name) {
            Ok(()) => {
                if let Some(slot) = self.api_key_slot(&provider_name) {
                    *slot = None;
                }
                self.last_error = "".into();
                true
            }
            Err(e) => {
                self.last_error = format!("Could not delete saved API key: {e}").into();
                false
            }
        }
    }

    /// Whether a key for `provider` exists in the OS credential store.
    /// Never sets `last_error`; safe to poll when switching providers.
    #[func]
    fn has_stored_api_key(&self, provider: GString) -> bool {
        matches!(secret_store::has_api_key(&provider.to_string()), Ok(true))
    }

    fn api_key_slot(&mut self, provider: &str) -> Option<&mut Option<String>> {
        match secret_store::normalize_provider(provider).ok()?.as_str() {
            "openrouter" => Some(&mut self.openrouter_api_key),
            "google" => Some(&mut self.google_api_key),
            _ => None,
        }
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

/// Trims a key entered in the UI; an empty entry means "no key".
fn non_empty(key: String) -> Option<String> {
    let trimmed = key.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}
