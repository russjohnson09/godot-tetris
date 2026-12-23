// The `#[godot_api]` macro generates registration closures returning
// `Result<_, godot::meta::error::CallError>`; that error type is large
// but generated code we cannot shrink, so allow the lint.
#![allow(clippy::result_large_err)]

use godot::classes::{INode, Node, ProjectSettings};
use godot::prelude::*;
use secure_password_store_core as core;

// Option A: on Android, lazily initialize `ndk-context` from inside the
// extension so the core store's `SharedPreferences` backend works in a
// stock Godot export. See `../ANDROID_SETUP.MD`.
#[cfg(target_os = "android")]
mod android_context_init;

struct SecurePasswordStoreExtension;

#[gdextension]
unsafe impl ExtensionLibrary for SecurePasswordStoreExtension {}

#[derive(GodotClass)]
#[class(base = Node)]
pub struct SecurePasswordStore {
    base: Base<Node>,

    #[export]
    service_name: GString,

    last_error: GString,
}

#[godot_api]
impl INode for SecurePasswordStore {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            service_name: "".into(),
            last_error: "".into(),
        }
    }

    fn ready(&mut self) {
        // Option A: initialize the Android context before any store call.
        // A failure is harmless — the core crate converts the missing-context
        // panic into a normal error surfaced via `get_last_error()`.
        #[cfg(target_os = "android")]
        if let Err(e) = android_context_init::ensure_android_context() {
            godot_print!("SecurePasswordStore: ndk-context init failed: {e}");
        }
        godot_print!("SecurePasswordStore ready");
    }
}

#[godot_api]
impl SecurePasswordStore {
    #[signal]
    fn stored(entry_name: GString);

    #[signal]
    fn deleted(entry_name: GString);

    fn resolve_service_name(&self) -> String {
        let s = self.service_name.to_string();
        let trimmed = s.trim();
        if trimmed.is_empty() {
            let app_name = std::panic::catch_unwind(|| {
                ProjectSettings::singleton()
                    .get_setting("application/config/name")
                    .try_to::<GString>()
                    .map(|s| s.to_string())
                    .unwrap_or_default()
            })
            .unwrap_or_default();

            let sanitized: String = app_name
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let sanitized = sanitized.trim_matches('_').to_string();
            if sanitized.is_empty() {
                "godot_passwords".to_string()
            } else {
                sanitized
            }
        } else {
            trimmed.to_string()
        }
    }

    #[func]
    fn is_supported(&self) -> bool {
        core::is_supported()
    }

    #[func]
    fn store_password(&mut self, entry: GString, password: GString) -> bool {
        let service = self.resolve_service_name();
        let entry_str = entry.to_string();
        let pw_str = password.to_string();

        match core::store_password(&service, &entry_str, &pw_str) {
            Ok(()) => {
                self.last_error = "".into();
                let entry_variant = entry_str.clone().to_variant();
                let signal_name = StringName::from("stored");
                self.base_mut().emit_signal(&signal_name, &[entry_variant]);
                true
            }
            Err(e) => {
                self.last_error = GString::from(&e);
                false
            }
        }
    }

    #[func]
    fn get_password(&mut self, entry: GString) -> GString {
        let service = self.resolve_service_name();
        let entry_str = entry.to_string();

        match core::load_password(&service, &entry_str) {
            Ok(Some(pw)) => {
                self.last_error = "".into();
                GString::from(&pw)
            }
            Ok(None) => {
                self.last_error = "".into();
                "".into()
            }
            Err(e) => {
                self.last_error = GString::from(&e);
                "".into()
            }
        }
    }

    #[func]
    fn has_password(&mut self, entry: GString) -> bool {
        let service = self.resolve_service_name();
        let entry_str = entry.to_string();

        match core::has_password(&service, &entry_str) {
            Ok(has) => {
                self.last_error = "".into();
                has
            }
            Err(e) => {
                self.last_error = GString::from(&e);
                false
            }
        }
    }

    #[func]
    fn delete_password(&mut self, entry: GString) -> bool {
        let service = self.resolve_service_name();
        let entry_str = entry.to_string();

        match core::delete_password(&service, &entry_str) {
            Ok(()) => {
                self.last_error = "".into();
                let entry_variant = entry_str.clone().to_variant();
                let signal_name = StringName::from("deleted");
                self.base_mut().emit_signal(&signal_name, &[entry_variant]);
                true
            }
            Err(e) => {
                self.last_error = GString::from(&e);
                false
            }
        }
    }

    #[func]
    fn get_last_error(&self) -> GString {
        self.last_error.clone()
    }
}
