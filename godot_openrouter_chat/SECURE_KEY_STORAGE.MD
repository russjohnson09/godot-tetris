# Secure per-provider API key storage

`godot_openrouter_chat` stores one API key per chat provider (OpenRouter and
Google) in the operating system's native credential store, instead of asking
the user to re-enter keys or keeping them in plaintext files/environment
variables. The Rust implementation lives in
`rust/openrouter_chat/core/src/secret_store.rs` and is exposed to GDScript by
`OpenRouterChatCore` (`rust/openrouter_chat/openrouter_chat_godot/src/lib.rs`).

## How keys are stored

Each provider gets its own entry — service `godot_openrouter_chat`, user
`openrouter` or `google` — so saving one provider's key never overwrites the
other's. The platform backends are the native-store crates from the
[keyring](https://docs.rs/keyring) ecosystem, selected by `cfg(target_os)`:

| Platform | Backend | Reference |
|---|---|---|
| Windows | Windows Credential Manager (generic credential) | [windows-native-keyring-store](https://docs.rs/windows-native-keyring-store) |
| Android | Values encrypted with an Android Keystore key, kept in app-private SharedPreferences | [android-native-keyring-store](https://docs.rs/android-native-keyring-store) |
| Linux (development) | Kernel keyutils keyring | [linux-keyutils-keyring-store](https://docs.rs/linux-keyutils-keyring-store) |
| Anything else | Unsupported: storage calls return an error and the UI disables the Save/Clear buttons | — |

On unsupported platforms the existing environment-variable fallback still
works (`OPENROUTER_API_KEY`, `GOOGLE_GENERATIVE_AI_API_KEY`). Where a secure
store is available, a stored key takes precedence over the environment
variable.

> **Android note:** the Android store needs the host app to have initialized
> `ndk-context` with an Android `Context` before use. If that has not
> happened, the store functions return an error (the panic from the
> underlying crate is caught) and the app keeps running on the
> environment-variable fallback instead of crashing.

## Using it in the app

1. Pick a provider, type its API key into the (masked) API-key field.
2. Click **Save Key** (or press Enter in the field) to persist it in the OS
   credential store. Switching providers loads that provider's saved key
   into the chat core automatically.
3. A saved key is never shown in the UI: when one exists the field is left
   empty with the placeholder "Key saved securely for \<provider\> — type to
   replace".
4. **Clear Key** deletes the stored key and the in-memory copy for the
   selected provider only.

Errors (for example, no key entered, or secure storage unavailable) are
reported through the existing status line via `get_last_error()` and never
contain key material.

## Godot API (`OpenRouterChatCore`)

| Method | Description |
|---|---|
| `secure_storage_supported() -> bool` | Whether this platform has a native secure store. |
| `store_api_key(provider) -> bool` | Persist the in-memory key for `"OpenRouter"`/`"Google"` to the OS store. |
| `load_api_key(provider) -> bool` | Load the stored key for a provider into memory. |
| `delete_api_key(provider) -> bool` | Delete the stored key for a provider and clear its in-memory copy. |
| `has_stored_api_key(provider) -> bool` | Whether a key is stored for a provider (no error side effects). |

The existing `set_openrouter_api_key()` / `set_google_api_key()` setters still
only update the in-memory key; nothing is persisted until `store_api_key()`
is called.

## Building

Desktop builds are unchanged (`cargo build -p openrouter_chat_godot` in
`rust/openrouter_chat`). The `.gdextension` file now also declares Android
arm64 libraries (`android.debug.arm64` and `android.release.arm64`) at
`rust/openrouter_chat/target/debug/libopenrouter_chat_godot.so`
(`res://../rust/openrouter_chat/target/debug/libopenrouter_chat_godot.so`).
An Android build uses `cargo-ndk` (see
`example_workflows/build-godot-openrouter-chat-android.yml`). `reqwest` is
configured with `default-features = false` plus the `rustls-tls-webpki-roots`
feature in both `core/Cargo.toml` and
`openrouter_chat_godot/Cargo.toml`, so TLS is provided by rustls instead of
reqwest's default native-tls/OpenSSL — no Android-compatible OpenSSL build
is needed. The `secret_store` Android code itself only depends on
`keyring-core` and `android-native-keyring-store`.

## Verification

```bash
cd rust/openrouter_chat
cargo test -p openrouter_chat_core                                   # unit tests
cargo test -p openrouter_chat_core secret_store_roundtrip -- --ignored  # real store roundtrip (writes to your keyring!)
cargo check -p openrouter_chat_core --target x86_64-pc-windows-gnu   # Windows cfg compile check
cargo check -p openrouter_chat_godot                                 # extension builds
```

The roundtrip test is `#[ignore]`d because it writes to and deletes from the
developer's real credential store; run it in a throwaway session/keyring.
