# Android setup: initializing `ndk-context` for the SecurePasswordStore

**TL;DR.** On Android the store fails gracefully with "Android secure
storage is unavailable: the host app has not initialized an Android
context (ndk-context)" until something registers an Android `Context`
with the [`ndk-context`](https://docs.rs/ndk-context) crate. Pick
**exactly one** of these and do it once, before the first store call:

| Option | What | Java needed? | Export-preset changes? |
|---|---|---|---|
| **A (recommended, shipped)** | Lazy init from inside the extension ([`secure_password_store_godot/src/android_context_init.rs`](secure_password_store_godot/src/android_context_init.rs), called from `ready()`; standalone copy in [`examples/android_context_init.rs`](examples/android_context_init.rs)) | No | No |
| **B (fallback)** | Tiny Godot Android plugin calling the keyring crate's exported JNI init ([`examples/android-plugin/`](examples/android-plugin/)) | Yes, small Java plugin | Yes, enable the plugin |
| **C (status quo)** | Do nothing; rely on the existing graceful error + your own fallback (env var / re-prompt) | No | No |

## Why it happens

The call chain on Android is GDScript → `SecurePasswordStore` node →
`secure_password_store_core` → `android-native-keyring-store` (values
encrypted with an Android Keystore key in app-private
SharedPreferences). That crate reads its `Context` from `ndk-context`'s
global, which panics with "android context was not initialized" when
nobody set it. The core crate catches that panic
(`android_store_new` in `core/src/lib.rs`) and turns it into the error
above, so the app keeps running — but nothing is stored.

Some frameworks (`android-activity`, Dioxus Mobile, Tauri Mobile)
initialize `ndk-context` for you; a stock Godot export running
`GodotActivity` does not. Minimum supported version for the backend is
Android 7 (API 24).

Two ground rules for every option:

- **Exactly once.** `ndk_context::initialize_android_context` aborts on
  a second call. Guard it (`OnceLock` in Rust; the crate's own JNI
  initializer is already guarded). Never combine options.
- **Keep the context alive.** The registered `jobject` must outlive the
  process: hand `ndk-context` a *global* reference (or the application
  context via the crate's initializer, which does this for you), never a
  leaked local reference.

## Option A (recommended): initialize from inside the extension

No Java, no plugin, no export-preset changes. The extension registers
itself with `ndk-context` lazily, and this is the approach the shipped
`secure_password_store_godot` crate implements out of the box:
`SecurePasswordStore::ready()` calls `ensure_android_context()` (in
[`secure_password_store_godot/src/android_context_init.rs`](secure_password_store_godot/src/android_context_init.rs),
declared `#[cfg(target_os = "android")]`), which is `OnceLock`-guarded so
it runs exactly once however many times the node enters the tree. To
apply the same pattern to your own extension, mirror these three pieces:

1. Add Android-only deps to the extension crate. These are the same
   versions `android-native-keyring-store` 2.x already resolves, so no
   new crates enter the tree:

   ```toml
   [target.'cfg(target_os = "android")'.dependencies]
   jni = "0.21"
   ndk-context = "0.1"
   ```

2. The crate carries `android_context_init.rs` (a standalone copy lives
   in [`examples/android_context_init.rs`](examples/android_context_init.rs)
   for reference), declared `#[cfg(target_os = "android")]`, and calls
   `ensure_android_context()` eagerly at the top of `ready()` — before
   any store-touching method can run. A failure is harmless: it is only
   printed, and the core keeps mapping the missing-context panic onto
   the same graceful error path, so a failed init changes nothing except
   the message.
   How it works: `JNI_GetCreatedJavaVMs` finds the process `JavaVM`,
   `ActivityThread.currentApplication()` supplies an `Application`
   (which *is* a `Context` — all the store needs), a global reference
   pins it, and `ndk_context::initialize_android_context` registers
   both.

   Note on the API's safety docs: `initialize_android_context` says the
   call must happen "exactly once before `main` is called" — that
   wording targets `ndk-glue` apps. A GDExtension has no `main` and the
   pointers are only read by later store operations, so guarded lazy
   init from the extension satisfies the real requirement.

### Non-SDK interface note

`ActivityThread.currentApplication()` is a non-SDK (hidden) interface.
It is greylisted and used this way by many native libraries, but Google
can restrict it further in a future Android release
([non-SDK restriction policy](https://developer.android.com/guide/app-compat/restrictions-non-sdk-interfaces)).
If the lookup ever fails on a device, the init returns an error and you
fall back to Option B — the code is deliberately shaped so that swap is
a few lines.

## Option B (fallback): Godot Android plugin

Use this when your project already ships Android plugins, or if Option
A's context lookup misbehaves on a target device. No new Rust code is
needed: `android-native-keyring-store` exports a JNI initializer
(`Java_io_crates_keyring_Keyring_00024Companion_initializeNdkContext`)
designed to be called once by the host app with a `Context`. The
example plugin loads `libsecure_password_store_godot.so` (which
statically contains that symbol) and calls it with the application
context from its constructor, i.e. during `GodotActivity` creation —
before any vault call can happen.

1. Copy [`examples/android-plugin/`](examples/android-plugin/) into your
   project, rename the plugin class's package to your own, and keep the
   `io.crates.keyring.Keyring$Companion` shim's binary name **exactly**
   as-is — that name is the JNI contract.
2. Ship the plugin with the export (plugin sources under
   `android/plugins/`, or a compiled jar/aar under `addons/` for Gradle
   exports) and enable it in the Android export preset. See Godot's
   [Android plugin tutorial](https://docs.godotengine.org/en/stable/tutorials/platform/android/android_plugin.html).
3. Make sure an Android library is exported for every ABI you target
   (the `android.debug.*`/`android.release.*` entries in
   `SecurePasswordStore.gdextension`); otherwise `loadLibrary` fails and
   you silently keep Option C's behavior.

Alternatives within this option: if you'd rather own the JNI surface,
declare your own native method in the plugin and export the matching
`Java_<yourpackage>_<class>_<method>` function from the extension — the
crate's exported initializer (in its `src/lib.rs`) is a 15-line template
for exactly that shape. And a GDScript note: on Godot 4.4+ you *can*
fetch the Activity from GDScript
(`Engine.get_singleton("AndroidRuntime").getActivity()`), but GDScript
cannot hand the raw `Context` to Rust — the plugin above exists
precisely to make that last hop in Java.

## Option C (status quo): graceful degradation

Without A or B, Android calls return `false`/`""` with `get_last_error()`
set, and the app falls back (environment variable, re-prompt) as it does
on any unsupported platform. That is sometimes the right choice for a
demo or a non-Android-first title.

One future direction worth knowing: `android-native-keyring-store` 2.x
also offers `Store::new_with_context`, which takes an owned context and
skips `ndk-context` entirely. Adopting it means threading a
`JNIEnv`+context through the core crate instead of lazily registering
the global — a bigger refactor, noted here so the option is on the
record.

## Using it from GDScript on Android

```gdscript
extends Node

func _ready() -> void:
    var vault = $SecurePasswordStore
    # "Is the store reachable right now?" Probe with has_password():
    # a missing entry yields false with NO error, while an unavailable
    # store (e.g. Android without Option A/B) leaves get_last_error() set.
    var _probe = vault.has_password("probe")
    if vault.get_last_error() != "":
        push_warning("secure storage unavailable: " + vault.get_last_error())
        # fall back to your own policy here (env var / re-prompt)
        return
    vault.store_password("api_key", "sk-...")
```

When storage works, `get_last_error()` is `""` after every call. Error
strings never contain password material.

## Troubleshooting

| Error (from `get_last_error()`) | Cause | Fix |
|---|---|---|
| `Android secure storage is unavailable: the host app has not initialized an Android context (ndk-context)…` | Nobody initialized `ndk-context` (stock Godot never does) | Option A or B above |
| `JNI_GetCreatedJavaVMs failed …` / `currentApplication() returned null` | Option A ran too early, or the non-SDK lookup was blocked (see note) | Retry lazily on first use; if persistent, switch to Option B |
| `UnsatisfiedLinkError: loadLibrary("secure_password_store_godot")` (plugin log) | No `.so` exported for that ABI | Add the matching `android.*` entry to the `.gdextension` and rebuild (see below) |
| Process aborts right at startup, after adding init code | `ndk-context` initialized twice (both options, or host framework also inits) | Pick exactly one init path; keep the `OnceLock` guard |
| Works on device, entries "lost" after reinstall / on new phone | Expected: encryption keys are device-bound; backups cannot be decrypted elsewhere | Show a "password not found" path (re-login); optionally exclude the prefs file via the host project's backup rules |

## Verification checklist

```bash
# Host unit tests + extension type-check
cargo test  --manifest-path rust/secure_password_store/core/Cargo.toml
cargo check --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml

# Android libraries (arm64 device + x86_64 emulator) via Docker
docker build -f rust/secure_password_store/Dockerfile.android \
  -t secure-password-store/android:arm64 rust/secure_password_store
docker build -f rust/secure_password_store/Dockerfile.android \
  --build-arg ANDROID_ABI=x86_64 --build-arg ANDROID_TARGET=x86_64-linux-android \
  -t secure-password-store/android:x86_64 rust/secure_password_store

# Full APK (cross-compile + Godot export) via the demo project's Dockerfile
docker build -f godot_secure_password_store/Dockerfile \
  -t secure-password-store/android-apk .
docker run --rm -v "$PWD/out:/out" secure-password-store/android-apk
# -> ./out/Secure Password Store.apk
```

For windows run in powershell and not in the git bash which seems to mangle the volume
```
docker run --rm -v "./out:/out" secure-password-store/android-apk
```

Then stage the outputs where the `.gdextension` declares them (add
`android.debug.x86_64` / `android.release.x86_64` entries next to the
existing `arm64` ones) and confirm a store → has → get → delete
roundtrip on an `x86_64` emulator and, if available, an `arm64-v8a`
device. Success looks boring: every call returns truthy results with
`get_last_error() == ""`.

## Sources

- `ndk-context` 0.1.1 — API and source:
  <https://docs.rs/ndk-context/0.1.1/ndk_context/> ·
  <https://docs.rs/ndk-context/0.1.1/src/ndk_context/lib.rs.html>
- `android-native-keyring-store` 2.0.0 — host-init pattern, exported
  `initializeNdkContext`, API 24 minimum, `new_with_context`:
  <https://docs.rs/android-native-keyring-store/2.0.0/> (README in the
  crate source shows the intended Kotlin host class)
- `jni` 0.21 — `JavaVM::from_raw`, `attach_current_thread`,
  `call_static_method`, global refs: <https://docs.rs/jni/0.21/>
- JNI Invocation API (`JNI_GetCreatedJavaVMs`):
  <https://docs.oracle.com/en/java/javase/17/docs/specs/jni/jni.html>
- Godot docs — `JavaClassWrapper`:
  <https://docs.godotengine.org/en/stable/classes/class_javaclasswrapper.html>;
  "Integrating with Android APIs" (incl. `AndroidRuntime.getActivity()`):
  <https://docs.godotengine.org/en/stable/tutorials/platform/android/javaclasswrapper_and_androidruntimeplugin.html>;
  Android plugins:
  <https://docs.godotengine.org/en/stable/tutorials/platform/android/android_plugin.html>
- Android Keystore (the encryption backing the store):
  <https://developer.android.com/training/articles/keystore>
