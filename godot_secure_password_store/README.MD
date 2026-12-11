# Secure Password Store Godot Demo

Minimal Godot project exercising the `SecurePasswordStore` GDExtension.

## Usage

```bash
cargo build --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml
godot-4 --headless --import --path godot_secure_password_store
godot-4 --headless --path godot_secure_password_store --quit-after 120
```

## Android

Android exports need the one-time `ndk-context` initialization
described in
[`rust/secure_password_store/ANDROID_SETUP.MD`](../rust/secure_password_store/ANDROID_SETUP.MD)
(copy-ready examples in
[`rust/secure_password_store/examples/`](../rust/secure_password_store/examples/)).
Without it, storage calls on Android return the "not initialized"
error via `get_last_error()` instead of storing.
