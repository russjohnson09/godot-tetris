# Secure Password Store

Provides secure credential storage for Godot apps across Windows,
Android, and Linux. Each entry lives in the operating system's native
credential store instead of a plaintext file:

| Platform | Backend | Reference |
|---|---|---|
| Windows | Windows Credential Manager | [windows-native-keyring-store](https://docs.rs/windows-native-keyring-store) |
| Android | Values encrypted with an Android Keystore key, kept in app-private SharedPreferences | [android-native-keyring-store](https://docs.rs/android-native-keyring-store) |
| Linux (development) | Kernel keyutils keyring | [linux-keyutils-keyring-store](https://docs.rs/linux-keyutils-keyring-store) |
| Anything else | Unsupported: `is_supported()` returns `false`, calls return errors | — |

Layout: `core/` is a plain Rust crate (`secure_password_store_core`)
with the storage logic and no Godot dependency; `examples/` holds
reference code for the Android `ndk-context` initialization problem
(see `ANDROID_SETUP.MD`). The former `secure_password_store_godot`
GDExtension crate and `godot_secure_password_store` demo project were
removed with the Godot 4 cleanup — the crate's only consumer today is
`board_games_godot3`'s firebase_auth module
(`godot/board_games_godot3/rust`), which
carries its own copy of the Option A init code and builds the Android
`.so` inside `godot/board_games_godot3/Dockerfile`.

## Rust usage

```rust
use secure_password_store_core as sps;

if sps::is_supported() {
    sps::store_password("my_app", "api_key", "sk-...")?;
}
let key = sps::load_password("my_app", "api_key")?;
```

`store_password`/`load_password`/`delete_password`/`has_password` are
free functions over `Result<_, String>`; `load_password` returns
`Ok(None)` for a missing entry.

## Android: `ndk-context` is initialized for you (Option A)

The Android store needs an Android `Context` registered with the
`ndk-context` crate, which a stock Godot export never does.
`board_games_godot3`'s firebase_auth module handles it itself: on Android its `_ready()`
calls `ensure_android_context()`
([`godot/board_games_godot3/rust/src/firebase_auth/android_context_init.rs`](../../godot/board_games_godot3/rust/src/firebase_auth/android_context_init.rs)),
which lazily registers the application context via JNI exactly once —
no Java plugin and no export-preset changes required. If that init ever
fails, calls degrade to a graceful error and your fallback path takes
over. See [`ANDROID_SETUP.MD`](ANDROID_SETUP.MD) for the full
background, the fallback options (Godot Android plugin, graceful
degradation), and a verification checklist. Minimum supported version:
Android 7 (API 24).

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

Full APK (cross-compile + Godot export in one image, from the repo root):

```bash
docker build -f godot_secure_password_store/Dockerfile \
  -t secure-password-store/android-apk .
docker run --rm -v "$PWD/out:/out" secure-password-store/android-apk
# -> ./out/Secure Password Store.apk
```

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
