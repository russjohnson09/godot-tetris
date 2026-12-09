//! Secure storage of API keys, keyed by chat provider.
//!
//! Keys are stored in the operating system's native credential store instead
//! of in a plaintext file or environment variable:
//!
//! - **Windows**: Windows Credential Manager, via
//!   [`windows-native-keyring-store`](https://docs.rs/windows-native-keyring-store).
//! - **Android**: SharedPreferences whose values are encrypted with an Android
//!   Keystore key, via
//!   [`android-native-keyring-store`](https://docs.rs/android-native-keyring-store).
//!   The Android host app must have initialized `ndk-context` (a `Context`)
//!   before the store can be opened; if it has not, these functions return an
//!   error instead of panicking.
//! - **Linux** (development fallback): the kernel keyutils keyring, via
//!   [`linux-keyutils-keyring-store`](https://docs.rs/linux-keyutils-keyring-store).
//!
//! Other platforms have no native store wired up: [`is_supported`] returns
//! `false` and the storage functions return an error. Callers are expected to
//! fall back to environment variables there.
//!
//! One entry is stored per provider: the service is [`SERVICE_NAME`] and the
//! user is the normalized provider name (`"openrouter"` or `"google"`), so the
//! OpenRouter and Google keys never overwrite each other.
//!
//! Error strings never contain API key material.

/// Service name under which per-provider API keys are stored.
pub const SERVICE_NAME: &str = "godot_openrouter_chat";

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
const UNSUPPORTED_MESSAGE: &str = "secure API key storage is only available on Windows and Android";

/// Whether this platform has a native secure store wired up.
pub fn is_supported() -> bool {
    cfg!(any(windows, target_os = "android", target_os = "linux"))
}

/// Normalizes a provider name to its canonical storage form.
///
/// Accepts the display names used by the front-ends (`"OpenRouter"`,
/// `"Google"`) case-insensitively and trims surrounding whitespace. Only
/// providers the chat core knows about are accepted; anything else is an
/// error so a typo (or a path-like string) can never become a storage key.
pub fn normalize_provider(provider: &str) -> Result<String, String> {
    match provider.trim().to_ascii_lowercase().as_str() {
        "openrouter" => Ok("openrouter".to_string()),
        "google" => Ok("google".to_string()),
        other => Err(format!(
            "unsupported provider '{other}': expected 'OpenRouter' or 'Google'"
        )),
    }
}

/// Stores `key` for `provider` in the OS credential store, replacing any
/// previously stored key for that provider.
///
/// An empty (whitespace-only) key is rejected; use [`delete_api_key`] to
/// remove a stored key instead.
pub fn store_api_key(provider: &str, key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("API key must not be empty".to_string());
    }
    let user = normalize_provider(provider)?;
    platform_store_password(&user, key)
}

/// Loads the stored key for `provider`, if one exists.
///
/// Returns `Ok(None)` when no key has been stored for that provider.
pub fn load_api_key(provider: &str) -> Result<Option<String>, String> {
    let user = normalize_provider(provider)?;
    platform_load_password(&user)
}

/// Deletes the stored key for `provider`.
///
/// Deleting a provider that has no stored key is not an error.
pub fn delete_api_key(provider: &str) -> Result<(), String> {
    let user = normalize_provider(provider)?;
    platform_delete_password(&user)
}

/// Whether a key is stored for `provider`.
pub fn has_api_key(provider: &str) -> Result<bool, String> {
    Ok(load_api_key(provider)?.is_some())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_store_password(user: &str, key: &str) -> Result<(), String> {
    entry(user)?.set_password(key).map_err(|e| e.to_string())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_load_password(user: &str) -> Result<Option<String>, String> {
    match entry(user)?.get_password() {
        Ok(key) => Ok(Some(key)),
        Err(keyring_core::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_delete_password(user: &str) -> Result<(), String> {
    match entry(user)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring_core::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_store_password(_user: &str, _key: &str) -> Result<(), String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_load_password(_user: &str) -> Result<Option<String>, String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_delete_password(_user: &str) -> Result<(), String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn entry(user: &str) -> Result<keyring_core::Entry, String> {
    ensure_default_store()?;
    keyring_core::Entry::new(SERVICE_NAME, user).map_err(|e| e.to_string())
}

/// Installs the platform-native credential store as the keyring-core default
/// store, once. If one is already installed it is left in place.
#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn ensure_default_store() -> Result<(), String> {
    if keyring_core::get_default_store().is_some() {
        return Ok(());
    }

    #[cfg(windows)]
    let store = windows_native_keyring_store::Store::new().map_err(|e| e.to_string())?;
    #[cfg(target_os = "android")]
    let store = android_store_new()?;
    #[cfg(target_os = "linux")]
    let store = linux_keyutils_keyring_store::Store::new().map_err(|e| e.to_string())?;

    keyring_core::set_default_store(store);
    Ok(())
}

/// Creates the Android store, converting a missing `ndk-context`
/// initialization (which the underlying crate surfaces as a panic) into a
/// normal error so the host app keeps running on its environment-variable
/// fallback instead of crashing.
#[cfg(target_os = "android")]
fn android_store_new() -> Result<std::sync::Arc<keyring_core::CredentialStore>, String> {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    match catch_unwind(AssertUnwindSafe(|| {
        android_native_keyring_store::Store::new().map_err(|e| e.to_string())
    })) {
        Ok(result) => result.map(|store| store as _),
        Err(_) => Err(
            "Android secure storage is unavailable: the host app has not \
             initialized an Android context (ndk-context)"
                .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_provider_accepts_display_names() {
        assert_eq!(normalize_provider("OpenRouter").unwrap(), "openrouter");
        assert_eq!(normalize_provider("openrouter").unwrap(), "openrouter");
        assert_eq!(normalize_provider(" Google ").unwrap(), "google");
        assert_eq!(normalize_provider("GOOGLE").unwrap(), "google");
    }

    #[test]
    fn normalize_provider_rejects_unknown_providers() {
        assert!(normalize_provider("").is_err());
        assert!(normalize_provider("anthropic").is_err());
        assert!(normalize_provider("openrouter/../google").is_err());
    }

    #[test]
    fn store_api_key_rejects_empty_key() {
        assert!(store_api_key("OpenRouter", "").is_err());
        assert!(store_api_key("Google", "   ").is_err());
    }

    /// Exercises the real OS credential store. Ignored by default because it
    /// writes to (and deletes from) the developer's actual credential store;
    /// run it explicitly in a throwaway session/keyring:
    ///
    /// ```text
    /// cargo test -p openrouter_chat_core secret_store_roundtrip -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "writes to the real OS credential store; run manually"]
    fn secret_store_roundtrip() {
        delete_api_key("OpenRouter").unwrap();
        assert_eq!(load_api_key("OpenRouter").unwrap(), None);
        assert!(!has_api_key("OpenRouter").unwrap());

        store_api_key("OpenRouter", "test-key-do-not-use").unwrap();
        assert!(has_api_key("OpenRouter").unwrap());
        assert_eq!(
            load_api_key("openrouter").unwrap().as_deref(),
            Some("test-key-do-not-use")
        );

        delete_api_key("OpenRouter").unwrap();
        assert_eq!(load_api_key("OpenRouter").unwrap(), None);
    }
}
