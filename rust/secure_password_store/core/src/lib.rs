//! Secure password and credential storage core logic.
//!
//! Keys are stored in the operating system's native credential store:
//! - **Windows**: Windows Credential Manager
//! - **Android**: SharedPreferences encrypted with an Android Keystore key.
//!   Requires the host app to initialize `ndk-context` with a `Context`
//!   first (see `rust/secure_password_store/ANDROID_SETUP.MD`); without
//!   it, store calls return an error instead of panicking.
//! - **Linux**: freedesktop Secret Service (gnome-keyring/KWallet) when a
//!   secret-service daemon is available — secrets persist across reboots,
//!   encrypted at rest. Falls back to the kernel keyutils keyring
//!   (memory-only, lost on reboot) on headless/minimal systems.

/// Validates and normalizes an entry name.
/// Must be non-empty, at most 128 bytes, free of `/`, `\`, and control characters.
pub fn normalize_entry(entry: &str) -> Result<String, String> {
    let trimmed = entry.trim();
    if trimmed.is_empty() {
        return Err("entry name must not be empty".to_string());
    }
    if trimmed.len() > 128 {
        return Err("entry name must be at most 128 bytes".to_string());
    }
    if trimmed
        .bytes()
        .any(|b| b == b'/' || b == b'\\' || b.is_ascii_control())
    {
        return Err("entry name must not contain '/', '\\', or control characters".to_string());
    }
    Ok(trimmed.to_string())
}

/// Validates a password.
/// Must be non-empty after trimming, at most 4096 bytes.
pub fn validate_password(password: &str) -> Result<(), String> {
    if password.trim().is_empty() {
        return Err("password must not be empty".to_string());
    }
    if password.len() > 4096 {
        return Err("password must be at most 4096 bytes".to_string());
    }
    Ok(())
}

/// Whether this platform has a native secure store wired up.
pub fn is_supported() -> bool {
    cfg!(any(windows, target_os = "android", target_os = "linux"))
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
const UNSUPPORTED_MESSAGE: &str =
    "secure password storage is only available on Windows, Android, and Linux";

pub fn store_password(service: &str, entry: &str, password: &str) -> Result<(), String> {
    let user = normalize_entry(entry)?;
    validate_password(password)?;
    let service = service.trim();
    if service.is_empty() {
        return Err("service name must not be empty".to_string());
    }
    platform_store_password(service, &user, password)
}

pub fn load_password(service: &str, entry: &str) -> Result<Option<String>, String> {
    let user = normalize_entry(entry)?;
    let service = service.trim();
    if service.is_empty() {
        return Err("service name must not be empty".to_string());
    }
    platform_load_password(service, &user)
}

pub fn delete_password(service: &str, entry: &str) -> Result<(), String> {
    let user = normalize_entry(entry)?;
    let service = service.trim();
    if service.is_empty() {
        return Err("service name must not be empty".to_string());
    }
    platform_delete_password(service, &user)
}

pub fn has_password(service: &str, entry: &str) -> Result<bool, String> {
    Ok(load_password(service, entry)?.is_some())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_store_password(service: &str, user: &str, password: &str) -> Result<(), String> {
    entry(service, user)?
        .set_password(password)
        .map_err(|e| e.to_string())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_load_password(service: &str, user: &str) -> Result<Option<String>, String> {
    match entry(service, user)?.get_password() {
        Ok(pw) => Ok(Some(pw)),
        Err(keyring_core::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn platform_delete_password(service: &str, user: &str) -> Result<(), String> {
    match entry(service, user)?.delete_credential() {
        Ok(()) => Ok(()),
        Err(keyring_core::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_store_password(_service: &str, _user: &str, _password: &str) -> Result<(), String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_load_password(_service: &str, _user: &str) -> Result<Option<String>, String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(not(any(windows, target_os = "android", target_os = "linux")))]
fn platform_delete_password(_service: &str, _user: &str) -> Result<(), String> {
    Err(UNSUPPORTED_MESSAGE.to_string())
}

#[cfg(any(windows, target_os = "android", target_os = "linux"))]
fn entry(service: &str, user: &str) -> Result<keyring_core::Entry, String> {
    ensure_default_store()?;
    keyring_core::Entry::new(service, user).map_err(|e| e.to_string())
}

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
    let store = linux_store_new()?;

    keyring_core::set_default_store(store);
    Ok(())
}

#[cfg(target_os = "linux")]
fn linux_store_new() -> Result<std::sync::Arc<keyring_core::CredentialStore>, String> {
    // Prefer the freedesktop Secret Service (gnome-keyring/KWallet): secrets
    // persist across reboots, encrypted at rest, unlocked at login. Probe it
    // once; when no daemon answers (headless, minimal installs, CI), fall
    // back to the kernel keyutils keyring, which is memory-only.
    if let Ok(store) = zbus_secret_service_keyring_store::Store::new()
        && secret_service_reachable(store.as_ref())
    {
        return Ok(store as _);
    }
    linux_keyutils_keyring_store::Store::new()
        .map(|store| store as _)
        .map_err(|e| e.to_string())
}

/// A `NoEntry` result proves the daemon answered; any other error means
/// the Secret Service is unreachable and we should use keyutils instead.
#[cfg(target_os = "linux")]
fn secret_service_reachable(store: &dyn keyring_core::api::CredentialStoreApi) -> bool {
    let Ok(entry) = store.build("secure_password_store_probe", "probe", None) else {
        return false;
    };
    match entry.get_password() {
        Ok(_) | Err(keyring_core::Error::NoEntry) => true,
        Err(_) => false,
    }
}

#[cfg(target_os = "android")]
fn android_store_new() -> Result<std::sync::Arc<keyring_core::CredentialStore>, String> {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    match catch_unwind(AssertUnwindSafe(|| {
        android_native_keyring_store::Store::new().map_err(|e| e.to_string())
    })) {
        Ok(result) => result.map(|store| store as _),
        Err(_) => Err(
            "Android secure storage is unavailable: the host app has not \
             initialized an Android context (ndk-context). See \
             rust/secure_password_store/ANDROID_SETUP.MD"
                .to_string(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_entry() {
        assert_eq!(normalize_entry("my_key").unwrap(), "my_key");
        assert_eq!(normalize_entry("  key-123  ").unwrap(), "key-123");
        assert!(normalize_entry("").is_err());
        assert!(normalize_entry("   ").is_err());
        assert!(normalize_entry("key/name").is_err());
        assert!(normalize_entry("key\\name").is_err());
        assert!(normalize_entry("key\nname").is_err());
    }

    #[test]
    fn test_validate_password() {
        assert!(validate_password("secret123").is_ok());
        assert!(validate_password("").is_err());
        assert!(validate_password("   ").is_err());
    }

    #[test]
    fn test_normalize_entry_length_boundaries() {
        let max_name = "a".repeat(128);
        let too_long_name = "a".repeat(129);
        assert_eq!(normalize_entry(&max_name).unwrap(), max_name);
        assert!(normalize_entry(&too_long_name).is_err());
    }

    #[test]
    fn test_normalize_entry_rejects_control_characters() {
        assert!(normalize_entry("key\tname").is_err());
        assert!(normalize_entry("key\0name").is_err());
        assert!(normalize_entry("key\x7Fname").is_err());
    }

    #[test]
    fn test_validate_password_length_boundaries() {
        assert!(validate_password(&"p".repeat(4096)).is_ok());
        assert!(validate_password(&"p".repeat(4097)).is_err());
        // Interior whitespace is part of the password, not padding.
        assert!(validate_password("  spaced  ").is_ok());
    }

    /// Invalid arguments fail validation before any platform credential
    /// store is touched, so these run headless without a keyring.
    #[test]
    fn test_invalid_arguments_error_before_platform_store() {
        assert!(store_password("svc", "bad/name", "pw").is_err());
        assert!(store_password("svc", "ok", "").is_err());
        assert!(store_password("", "ok", "pw").is_err());
        assert!(store_password("   ", "ok", "pw").is_err());
        assert!(load_password("svc", "").is_err());
        assert!(load_password("", "ok").is_err());
        assert!(delete_password("svc", "a/b").is_err());
        assert!(delete_password("", "ok").is_err());
        assert!(has_password("svc", "bad\\name").is_err());
    }

    #[test]
    fn test_is_supported_matches_platform() {
        let expected = cfg!(any(windows, target_os = "android", target_os = "linux"));
        assert_eq!(is_supported(), expected);
    }

    #[test]
    #[ignore = "writes to real OS credential store"]
    fn test_roundtrip() {
        let service = "test_password_store_service";
        let entry = "test_entry";
        let pw = "super-secret-password";

        let _ = delete_password(service, entry);
        assert!(!has_password(service, entry).unwrap());

        store_password(service, entry, pw).unwrap();
        assert!(has_password(service, entry).unwrap());
        assert_eq!(load_password(service, entry).unwrap().as_deref(), Some(pw));

        delete_password(service, entry).unwrap();
        assert!(!has_password(service, entry).unwrap());
    }
}
