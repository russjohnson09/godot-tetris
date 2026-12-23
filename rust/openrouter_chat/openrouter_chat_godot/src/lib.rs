// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]
// SAFETY: `unsafe impl ExtensionLibrary` is required by godot-rust boilerplate.
// This is Tier C Godot glue per docs/CODE_COVERAGE_LINTING_AND_BEST_PRACTICES_PLAN.MD.
#![allow(unsafe_code)]

use godot::classes::ConfigFile;
use godot::prelude::*;
use openrouter_chat_core::{
    ChatMessage, ChatRequestParams, RateLimiter, build_client, default_rate_limiter,
    sanitize_input, secret_store, spawn_chat_request,
};
use reqwest::blocking::Client;
use std::sync::{Arc, Mutex, mpsc};

const CONFIG_PATH: &str = "user://api_keys.cfg";
const CONFIG_SECTION: &str = "api_keys";

struct OpenRouterChatExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OpenRouterChatExtension {}

#[derive(GodotClass)]
#[class(base = Node)]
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

        let openrouter_api_key = secret_store::load_api_key("OpenRouter")
            .ok()
            .flatten()
            .or_else(|| load_config_key("OpenRouter"))
            .or_else(|| std::env::var("OPENROUTER_API_KEY").ok());

        let google_api_key = secret_store::load_api_key("Google")
            .ok()
            .flatten()
            .or_else(|| load_config_key("Google"))
            .or_else(|| std::env::var("GOOGLE_GENERATIVE_AI_API_KEY").ok());

        Self {
            base,
            client,
            provider: "OpenRouter".into(),
            model: "openrouter/free".into(),
            openrouter_api_key,
            google_api_key,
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

    /// Whether the running platform has a native secure credential store.
    #[func]
    fn secure_storage_supported(&self) -> bool {
        secret_store::is_supported()
    }

    /// Saves the in-memory key. Tries the OS credential store first, then
    /// falls back to Godot user data if secure storage is unavailable or fails.
    /// The ConfigFile fallback is not encrypted.
    #[func]
    fn store_api_key(&mut self, provider: GString) -> bool {
        let provider_name = provider.to_string();

        let normalized = match secret_store::normalize_provider(&provider_name) {
            Ok(name) => name,
            Err(e) => {
                self.last_error = e.into();
                return false;
            }
        };

        let key = match self.api_key_slot(&normalized) {
            Some(Some(key)) => key.clone(),
            _ => {
                self.last_error = format!("No API key entered to save for {provider_name}.").into();
                return false;
            }
        };

        match secret_store::store_api_key(&normalized, &key) {
            Ok(()) => {
                // Remove any older, less-protected fallback copy.
                let _ = delete_config_key(&normalized);
                self.last_error = "".into();
                true
            }
            Err(secure_error) => match save_config_key(&normalized, &key) {
                Ok(()) => {
                    self.last_error = format!(
                        "Secure storage unavailable; saved to Godot user data instead. \
                         This fallback is not encrypted. Secure-store error: {secure_error}"
                    )
                    .into();
                    true
                }
                Err(config_error) => {
                    self.last_error = format!(
                        "Could not save API key securely: {secure_error}. \
                         Could not save to Godot user data: {config_error}"
                    )
                    .into();
                    false
                }
            },
        }
    }

    /// Loads a stored key into memory. Checks the OS credential store first,
    /// then the Godot ConfigFile fallback.
    #[func]
    fn load_api_key(&mut self, provider: GString) -> bool {
        let provider_name = provider.to_string();

        match secret_store::load_api_key(&provider_name) {
            Ok(Some(key)) => {
                if let Some(slot) = self.api_key_slot(&provider_name) {
                    *slot = non_empty(key);
                }
                self.last_error = "".into();
                return true;
            }
            Ok(None) => {}
            Err(_) => {
                // Try the Godot ConfigFile fallback below.
            }
        }

        if let Some(key) = load_config_key(&provider_name)
            && let Some(slot) = self.api_key_slot(&provider_name)
        {
            *slot = non_empty(key);
            self.last_error = "".into();
            return true;
        }

        false
    }

    /// Deletes the key from both the OS credential store and the Godot
    /// ConfigFile, and clears its in-memory copy.
    #[func]
    fn delete_api_key(&mut self, provider: GString) -> bool {
        let provider_name = provider.to_string();

        let secure_result = secret_store::delete_api_key(&provider_name);
        let config_result = delete_config_key(&provider_name);

        if let Some(slot) = self.api_key_slot(&provider_name) {
            *slot = None;
        }

        match (secure_result, config_result) {
            (Ok(()), Ok(())) => {
                self.last_error = "".into();
                true
            }
            (Err(secure_error), Ok(())) => {
                self.last_error =
                    format!("Could not delete from secure storage: {secure_error}").into();
                false
            }
            (Ok(()), Err(config_error)) => {
                self.last_error =
                    format!("Could not delete from Godot user data: {config_error}").into();
                false
            }
            (Err(secure_error), Err(config_error)) => {
                self.last_error = format!(
                    "Could not delete from secure storage: {secure_error}. \
                     Could not delete from Godot user data: {config_error}"
                )
                .into();
                false
            }
        }
    }

    /// Whether a key exists in either the OS credential store or ConfigFile.
    #[func]
    fn has_stored_api_key(&self, provider: GString) -> bool {
        matches!(secret_store::has_api_key(&provider.to_string()), Ok(true))
            || load_config_key(&provider.to_string()).is_some()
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
            content: sanitized,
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
        self.messages
            .get(index as usize)
            .map(|msg| msg.role.clone().into())
            .unwrap_or_else(|| "".into())
    }

    #[func]
    fn get_message_content(&self, index: i32) -> GString {
        self.messages
            .get(index as usize)
            .map(|msg| msg.content.clone().into())
            .unwrap_or_else(|| "".into())
    }
}

/// Reads a provider key from Godot's user-data ConfigFile.
fn load_config_key(provider: &str) -> Option<String> {
    let normalized = secret_store::normalize_provider(provider).ok()?;
    let mut config = ConfigFile::new_gd();

    if config.load(CONFIG_PATH) != godot::global::Error::OK {
        return None;
    }

    // This godot crate version exposes get_value with two arguments.
    let value = config.get_value(CONFIG_SECTION, normalized.as_str());

    value
        .try_to::<GString>()
        .ok()
        .and_then(|value| non_empty(value.to_string()))
}

/// Writes a provider key to Godot's user-data ConfigFile.
fn save_config_key(provider: &str, key: &str) -> Result<(), String> {
    let normalized = secret_store::normalize_provider(provider).map_err(|e| e.to_string())?;
    let mut config = ConfigFile::new_gd();

    // Preserve keys already saved for the other provider.
    let _ = config.load(CONFIG_PATH);

    config.set_value(CONFIG_SECTION, normalized.as_str(), &key.to_variant());

    let result = config.save(CONFIG_PATH);
    if result == godot::global::Error::OK {
        Ok(())
    } else {
        Err(format!("Godot ConfigFile save returned {result:?}"))
    }
}

/// Removes a provider key from Godot's user-data ConfigFile.
fn delete_config_key(provider: &str) -> Result<(), String> {
    let normalized = secret_store::normalize_provider(provider).map_err(|e| e.to_string())?;
    let mut config = ConfigFile::new_gd();

    // There is nothing to remove if the file does not exist yet.
    if config.load(CONFIG_PATH) != godot::global::Error::OK {
        return Ok(());
    }

    config.erase_section_key(CONFIG_SECTION, normalized.as_str());

    let result = config.save(CONFIG_PATH);
    if result == godot::global::Error::OK {
        Ok(())
    } else {
        Err(format!("Godot ConfigFile save returned {result:?}"))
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
