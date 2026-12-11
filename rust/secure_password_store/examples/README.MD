# Examples: initializing `ndk-context` for the Android store

The Android backend (`android-native-keyring-store`) needs the
[`ndk-context`](https://docs.rs/ndk-context) crate to have been initialized
with a `JavaVM` and an Android `Context` before the first store call. A
Godot Android export never does this (unlike frameworks such as Dioxus,
Tauri, or `android-activity`), so — unless your extension already
initializes it, as `secure_password_store_godot` now does with Option A —
every Android store call fails gracefully with:

> Android secure storage is unavailable: the host app has not initialized
> an Android context (ndk-context). See
> rust/secure_password_store/ANDROID_SETUP.MD

These examples are the two supported ways to fix that. **Pick exactly
one** — initializing `ndk-context` twice aborts the process. For
background, trade-offs, and verification steps, see
[`../ANDROID_SETUP.MD`](../ANDROID_SETUP.MD).

| Example | Approach | Needs Java/Kotlin? | Needs export-preset changes? |
|---|---|---|---|
| [`android_context_init.rs`](android_context_init.rs) | **Option A (recommended):** lazy init from inside the extension via raw JNI | No | No |
| [`android-plugin/`](android-plugin/) | **Option B (fallback):** Godot Android plugin calls the keyring crate's exported JNI initializer from `GodotActivity.onCreate` | Yes (small Java plugin) | Yes (enable the plugin) |

## Option A: `android_context_init.rs`

Pure Rust/JNI. Copy the file into your extension crate, declare it
`#[cfg(target_os = "android")]`, add the two Android-only dependencies,
and call `ensure_android_context()` before the first store operation —
the file header has the step-by-step. It was compile-checked against
`jni` 0.21.1 + `ndk-context` 0.1.1 (the versions
`android-native-keyring-store` 2.0.0 resolves); on-device behavior still
needs the emulator/device check in `../ANDROID_SETUP.MD`.

Note: the `secure_password_store_godot` crate in this repository already
ships with Option A integrated
(`../secure_password_store_godot/src/android_context_init.rs`, called
from `ready()`), so users of *this* crate need to copy nothing — this
standalone copy is for adapting the pattern to other extensions.

## Option B: `android-plugin/`

Two Java sources mirroring their packages:

- `java/com/example/securepasswordstore/SecurePasswordStoreAndroidPlugin.java`
  — the `GodotPlugin`; loads `libsecure_password_store_godot.so` and
  calls the initializer with the application context. Rename the package
  to your plugin's.
- `java/io/crates/keyring/Keyring$Companion.java` — declaration-only shim
  whose binary name matches the JNI symbol the keyring crate exports.
  Do not rename it.

Ship the sources with your project (plugin sources under
`android/plugins/`, or a compiled jar/aar under `addons/` for Gradle
exports) and enable the plugin in the Android export preset. See
Godot's [Android plugin tutorial](https://docs.godotengine.org/en/stable/tutorials/platform/android/android_plugin.html).

All of this directory is reference code to adapt into your own project —
nothing here is compiled by this repository's crates (the crate's own
integrated Option A copy lives under `../secure_password_store_godot/`).
