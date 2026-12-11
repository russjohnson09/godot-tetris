# Secure Password Store GDExtension

Provides secure credential storage for Godot 4 apps across Windows,
Android, and Linux. Each entry lives in the operating system's native
credential store instead of a plaintext file:

| Platform | Backend | Reference |
|---|---|---|
| Windows | Windows Credential Manager | [windows-native-keyring-store](https://docs.rs/windows-native-keyring-store) |
| Android | Values encrypted with an Android Keystore key, kept in app-private SharedPreferences | [android-native-keyring-store](https://docs.rs/android-native-keyring-store) |
| Linux (development) | Kernel keyutils keyring | [linux-keyutils-keyring-store](https://docs.rs/linux-keyutils-keyring-store) |
| Anything else | Unsupported: `is_supported()` returns `false`, calls return errors | — |

Layout: `core/` is a plain Rust crate (`secure_password_store_core`)
with the storage logic and no Godot dependency;
`secure_password_store_godot/` is the `cdylib` GDExtension defining the
`SecurePasswordStore` node; `Dockerfile.android` cross-compiles the
Android library. The demo project is `godot_secure_password_store/` at
the repo root.

## GDScript usage

```gdscript
var vault = $SecurePasswordStore
if vault.is_supported():
    vault.store_password("api_key", "sk-...")
    if vault.has_password("api_key"):
        var key = vault.get_password("api_key")
else:
    # your fallback: env var / re-prompt
    pass
vault.delete_password("api_key")
```

`store_password`/`delete_password` return `bool`; `get_password` returns
`""` for missing *and* on error — check `get_last_error()` (never
contains password material) to tell them apart. `stored`/`deleted`
signals fire after successful writes.

## Android: one required setup step

> **Read [`ANDROID_SETUP.MD`](ANDROID_SETUP.MD) before shipping on
> Android.** The Android store needs the host app to have initialized
> the `ndk-context` crate with a `Context`; a stock Godot export never
> does, so calls fail gracefully with "…has not initialized an Android
> context (ndk-context)" until you pick one of the documented options.
> The recommended fix (Option A) initializes lazily from inside the
> extension with a few lines of Rust — copy-ready code is in
> [`examples/`](examples/). Minimum supported version: Android 7
> (API 24).

## Building

Host (editor/desktop `.so`/`.dll`):

```bash
cargo build   --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml
cargo test    --manifest-path rust/secure_password_store/core/Cargo.toml
cargo check   --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml
```

Android (Docker; `arm64-v8a` default, `x86_64` for the emulator):

```bash
docker build -f rust/secure_password_store/Dockerfile.android \
  -t secure-password-store/android:arm64 rust/secure_password_store
docker build -f rust/secure_password_store/Dockerfile.android \
  --build-arg ANDROID_ABI=x86_64 --build-arg ANDROID_TARGET=x86_64-linux-android \
  -t secure-password-store/android:x86_64 rust/secure_password_store
```

The image's entrypoint copies
`libsecure_password_store_godot.so` to `/out`; stage it where the
project's `.gdextension` declares the `android.*` libraries.

## Security notes

- Entries are encrypted at rest with a platform key held by the OS
  (Android Keystore / Windows Credential Manager / kernel keyring) in
  app-private storage. This protects against plaintext extraction of
  app data files and casual backup inspection.
- It does **not** protect against a rooted/jailbroken device, malware
  running with the app's privileges, or a compromised OS —
  `get_password` necessarily returns the secret to GDScript memory
  while the app uses it.
- Do not log passwords, put them in exported properties or
  `.tscn`/`ConfigFile` copies, or keep them in `String` variables
  longer than needed. Bundling a *shared* secret inside the app is out
  of scope: this extension stores per-install secrets only.
- Switching devices or reinstalling means entries are gone
  (device-bound keys) — apps need a "password not found" path
  (re-login / re-enter key). Error strings never contain secret
  material.
