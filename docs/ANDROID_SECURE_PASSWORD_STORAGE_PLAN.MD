# Plan: Godot extension for secure password storage on Android

Status: **plan only** — this document describes how to build the extension; it
does not implement it yet.

## Goal

Give any Godot 4 project in this repository a drop-in way to save passwords,
API keys and session tokens on Android **without writing them to a plaintext
file**, and retrieve them again on later launches — with an API that is
trivial to use from GDScript:

```gdscript
var vault = SecurePasswordStore.new()
add_child(vault)

vault.store_password("api_key", "sk-...")       # -> bool, false on error
if vault.has_password("api_key"):
    var key: String = vault.get_password("api_key")  # "" when missing/error
    if vault.get_last_error() != "":
        push_warning(vault.get_last_error())
vault.delete_password("api_key")                # -> bool
```

"Ease of use for Godot projects" is the acceptance bar: a project should be
able to copy the extension's `.gdextension` file and library, add one node
(or create it in code as above), and call four methods. No Java/Kotlin plugin
to wire into export presets, no manifest edits, no manual JNI from GDScript.

## Why this is mostly building on what already exists here

This repository already solved the *storage back end* once, for
`godot_openrouter_chat`:

- `rust/openrouter_chat/core/src/secret_store.rs` stores one secret per
  entry (`service` + `user`) through the
  [keyring](https://docs.rs/keyring) crate ecosystem, selecting the native
  store per platform:
  - Windows: Windows Credential Manager
    ([windows-native-keyring-store](https://docs.rs/windows-native-keyring-store))
  - Android: values encrypted with an Android Keystore key, kept in
    app-private `SharedPreferences`
    ([android-native-keyring-store](https://docs.rs/android-native-keyring-store))
  - Linux (development): kernel keyutils
    ([linux-keyutils-keyring-store](https://docs.rs/linux-keyutils-keyring-store))
  - anything else: storage calls return an error and `is_supported()`
    returns `false`.
- That implementation is exercised from GDScript by `OpenRouterChatCore`
  through `store_api_key` / `load_api_key` / `delete_api_key` /
  `secure_storage_supported` (`rust/openrouter_chat/openrouter_chat_godot/src/lib.rs`),
  and documented for app authors in
  `godot_openrouter_chat/SECURE_KEY_STORAGE.MD`.

What is **not** done yet — and is the real work this plan covers — is making
the Android backend actually function inside a Godot app. The current code
documents the gap (`secret_store.rs`, "Android note" in
`SECURE_KEY_STORAGE.MD`): `android-native-keyring-store` needs the host app
to have initialized the `ndk-context` crate with an Android `Context`
before use; a Godot export has never done that, so on Android every store
call currently fails (gracefully — the panic is caught and converted to an
error, and the app falls back to environment variables).

The proposed extension therefore generalizes the proven desktop pattern,
solves the Android context initialization once, and exposes it as a tiny,
generic node instead of the chat-specific provider key slots.

## Proposed layout

Mirror the two-crate shape already used by `rust/openrouter_chat`
(`core` + `*_godot`), which keeps the storage logic testable without Godot
and reusable from other front ends later:

| Path | What it is |
|---|---|
| `rust/secure_password_store/core/` | Plain Rust crate (`secure_password_store_core`): entry-name validation, `store` / `load` / `delete` / `has` over `keyring-core`, platform store selection, one-time Android context initialization. No `godot` dependency. |
| `rust/secure_password_store/secure_password_store_godot/` | `cdylib` GDExtension crate depending on the core crate and `godot = "0.2"` (the version every extension here uses). Defines the `SecurePasswordStore` node. |
| `rust/secure_password_store/Dockerfile.android` | Cross-compiles the `.so` for Android, adapted from `rust/example_godot_extension/Dockerfile.android` (Ubuntu 24.04, NDK r27c zip, `cargo-ndk`; keep versions in sync with `build-scripts/Dockerfile`). |
| `rust/secure_password_store/README.MD` | High-level documentation: build (host + Android), `.gdextension` setup, GDScript usage, security notes, troubleshooting. |
| `godot_secure_password_store/` | Minimal Godot project proving the extension, following `godot_example_extension/`: `SecurePasswordStore.gdextension`, `project.godot`, `main.tscn`, `main.gd` demo (store → has → get → delete), `README.MD`. |

Dependency pins should start from the ones already proven in
`rust/openrouter_chat/core/Cargo.toml` (`keyring-core = "1"`,
`android-native-keyring-store = "2"`, `windows-native-keyring-store = "1"`,
`linux-keyutils-keyring-store = "1"`, each under its own
`cfg(target_os)` section so host builds don't pull other platforms' crates).
Per `AGENTS.MD`, confirm versions against docs.rs at implementation time and
do not add further dependencies without need.

## GDScript API (the ease-of-use contract)

One node class, `SecurePasswordStore` (`base = Node`), following the same
shape as `ExampleGreeter` / `OpenRouterChatCore`:

| Member | Behavior |
|---|---|
| `@export var service_name: String` | Storage namespace. When left empty it is derived at `init` from `ProjectSettings` `application/config/name`, falling back to `"godot_passwords"`. Two apps can never see each other's entries; projects can also set it explicitly per node. |
| `store_password(entry: String, password: String) -> bool` | Persist `password` under `entry`, replacing any previous value. `false` (with `get_last_error()` set) for an invalid entry name, an empty/whitespace-only password, or an unavailable store. |
| `get_password(entry: String) -> String` | The stored password, or `""` when nothing is stored or on error; distinguish the two with `has_password()` / `get_last_error()`. |
| `has_password(entry: String) -> bool` | Whether an entry exists. No password material crosses into GDScript. |
| `delete_password(entry: String) -> bool` | Remove the entry. Deleting a missing entry is success, not an error. |
| `is_supported() -> bool` | Whether this platform has a native secure store wired up (mirrors `secret_store::is_supported()`). |
| `get_last_error() -> String` | Last error message. **Never contains password material** (same contract as `secret_store.rs`). |
| `signal stored(entry_name: String)` / `signal deleted(entry_name: String)` | Optional, for UI refresh without polling; emitted after a successful store/delete. |

Validation rules (enforced in the core crate, unit-tested there):

- Entry names are trimmed and must be non-empty, at most 128 bytes, and free
  of `/`, `\` and control characters — a typo or path-like string must never
  silently become a storage key (same spirit as `normalize_provider`).
- Passwords must be non-empty after trimming, at most 4096 bytes; use
  `delete_password` to remove an entry. Passwords are stored verbatim as
  UTF-8 (no trimming of the stored value itself beyond the emptiness check).

Nothing is persisted automatically (no implicit save on `set`): like
`OpenRouterChatCore`, persistence happens only when `store_password` is
called, so a password typed into a login field is not written to disk until
the app decides to remember it.

## Android: the one hard part

The storage mechanism is not the risk — the Android Keystore already
provides hardware-backed (where the device supports it) encryption keys,
and `android-native-keyring-store` wraps values encrypted with such a key
in app-private `SharedPreferences` (see the
[Android Keystore documentation](https://developer.android.com/training/articles/keystore)).
The risk is initialization: the crate requires
[`ndk-context`](https://docs.rs/ndk-context) to have been initialized with
a JavaVM and an Android `Context` by the host app. A Godot Android export
runs Godot's own `GodotActivity`; nothing initializes `ndk-context` for us
today.

Plan, in order of preference:

1. **Initialize from inside the extension (preferred).** Before the first
   store operation, obtain the current Activity/`Context` through Godot's
   Java bridge (`JavaClassWrapper` singleton) and call
   `ndk_context::initialize_android_context(...)` exactly once (guarded by
   a `OnceLock`), converting its failure into a normal error. This keeps
   the drop-in promise: no export-preset plugin, no Java source in the
   user's project. The exact accessor path through Godot 4.7 / the
   `godot = "0.2"` crate (`Engine` singleton, `JavaClassWrapper`, JNI
   handles) is **to be verified** against the pinned versions during the
   Android spike below — this plan deliberately does not assert unverified
   API signatures.
2. **Keep the graceful-degradation shim.** Reuse the `catch_unwind`
   conversion in `secret_store.rs` (`android_store_new`) so that a missing
   or failed context initialization surfaces as an error and the game keeps
   running, instead of panicking. Combined with `is_supported()`, apps can
   fall back (env var / re-prompt) as `godot_openrouter_chat` does today.
3. **Fallback only if (1) proves impossible:** ship a tiny Godot Android
   plugin (Java class in the export) that initializes `ndk-context` from
   `GodotActivity.onCreate`. Documented as a fallback because it costs
   export-preset setup in every consuming project — the opposite of the
   ease-of-use goal.

Other Android specifics to verify during implementation:

- **Minimum API level.** Record the minimum supported Android API from the
  `android-native-keyring-store` / Keystore requirements and from Godot's
  own Android export minimum; document it in the crate README. Do not raise
  the project's minimum silently.
- **Emulator support.** Verify against an `x86_64` emulator image (software
  backing for Keystore keys on emulators) and build the `x86_64` library as
  well as `arm64-v8a`, following the ABI notes in
  `rust/example_godot_extension/Dockerfile.android`.
- **First-call latency.** Generating the Keystore encryption key can block
  briefly on first use. Keep store calls on the main thread for v1 (they
  are quick after key creation), and measure; if it stutters on low-end
  hardware, move calls to a worker thread behind the same API later.
- **Backup behavior.** Values live in app-private `SharedPreferences`,
  which Android Auto Backup may include in backups. Because the encrypting
  key is device-bound, a restore onto another device cannot decrypt old
  entries — reads must then fail cleanly as "not found"/error, which the
  API already models (`""` + `get_last_error()`). Document this and the
  option of excluding the prefs file via the host project's backup rules;
  do not try to manage the host project's manifest from the extension.

## Desktop and other platforms

Reuse the `cfg(target_os)` backends from `secret_store.rs` unchanged:
Windows Credential Manager on Windows, kernel keyutils on Linux, so the
same GDScript runs in the editor and in host builds. On unsupported
platforms `is_supported()` returns `false` and store calls return errors;
any fallback (environment variable, re-prompt) stays the *app's* policy and
is intentionally not baked into this generic extension.

## Security notes (to ship verbatim in the crate README)

- Entries are encrypted at rest with a platform key held by the OS
  (Android Keystore / Windows Credential Manager / kernel keyring) in
  app-private storage. This protects against plaintext extraction of app
  data files and casual backup inspection.
- It does **not** protect against a rooted/jailbroken device, malware
  running with the app's privileges, or a compromised OS — `get_password`
  necessarily returns the secret to GDScript memory while the app uses it.
- Apps must not log passwords, put them in exported properties or
  `.tscn`/`ConfigFile` copies, or keep them in `String` variables longer
  than needed. Bundling a *shared* secret inside the app is out of scope:
  this extension stores per-install secrets only.
- Switching devices or reinstalling means entries are gone (device-bound
  keys). Apps need a "password not found" path (re-login / re-enter key).
- Error strings never contain secret material.

## Build and packaging

- Host: `cargo build --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml`
  produces the Linux `.so` / Windows `.dll` for editor testing, exactly as
  `rust/example_godot_extension/README.MD` describes.
- Android: `Dockerfile.android` (adapted from the example extension)
  builds `libsecure_password_store_godot.so` with `cargo-ndk` for
  `arm64-v8a` (and `x86_64` for the emulator) in `debug` and `release`
  profiles; stage the output where the project's `.gdextension` declares
  the `android.debug.arm64` / `android.release.arm64` (and emulator)
  entries, mirroring `godot_example_extension/ExampleGodotExtension.gdextension`.
- The extension adds no export-preset or manifest requirements to consuming
  projects (that is the point of approach 1 above); the example workflow
  for a full APK export already exists in
  `example_workflows/build-godot-openrouter-chat-android.yml` and
  `build-scripts/Dockerfile`.

## Implementation steps

1. **Core crate.** Port the validated patterns from
   `rust/openrouter_chat/core/src/secret_store.rs` (service/user split,
   per-platform `cfg` stores, catch-unwind Android shim, empty-secret
   rejection) into `secure_password_store_core` with generic entry names;
   unit tests for validation and a `#[ignore]`d real-store roundtrip test
   (same convention as `secret_store_roundtrip`, run manually in a
   throwaway keyring).
2. **Godot node.** `SecurePasswordStore` with the API above, following the
   `#[gdextension]` / `#[derive(GodotClass)]` shape of
   `rust/example_godot_extension/src/lib.rs`; `cargo check` on the host.
3. **Minimal Godot project.** `godot_secure_password_store/` with a
   `main.gd` that exercises store → has → get → delete and prints results;
   verify headlessly with `godot-4` imports/runs like the example project.
4. **Android spike (the risk step).** Initialize `ndk-context` from
   Godot's activity via the Java bridge; prove a store→get roundtrip on an
   `x86_64` emulator, then on an `arm64-v8a` device if available; verify
   the missing-context path errors cleanly. Only if the spike fails, fall
   back to the plugin approach (step 3 in the Android section).
5. **Docker Android builds.** `Dockerfile.android` debug + release for
   both ABIs; sanity-check outputs with `file` (ELF, correct machine) as
   done for the example extension; stage into the example project's
   `.gdextension` paths and export/run the demo APK.
6. **Documentation.** `rust/secure_password_store/README.MD`,
   `godot_secure_password_store/README.MD`, and a pointer from
   `build-scripts/README.MD` if a new Dockerfile is added. Run
   `cargo audit` on the new crates and record results like
   `rust/openrouter_chat/CARGO_AUDIT.MD`.
7. **(Optional, later, out of scope for v1)** Refactor
   `godot_openrouter_chat` to use this extension instead of its bespoke
   provider slots, once the Android path is proven.

## Risks and open questions

- `ndk-context` initialization from Godot's activity is unproven in this
  repository — it is the single step that can force the plugin fallback;
  timebox the spike in step 4.
- `android-native-keyring-store` / `keyring-core` versions must stay
  compatible with the pinned NDK (r27c) and Rust toolchain used by the
  existing Android builds; re-check on upgrade.
- Key generation on first store may hitch on low-end devices (measure in
  the spike; worker-thread move is a follow-up, not v1).
- Emulator Keystore backing is software-only; verify behavior matches the
  device path rather than assuming.
- Backup/restore interaction (section above) needs a documented answer for
  app authors, even though the failure mode is graceful.

## Verification checklist

```bash
# Host (core + extension)
cargo test  --manifest-path rust/secure_password_store/core/Cargo.toml
cargo check --manifest-path rust/secure_password_store/secure_password_store_godot/Cargo.toml

# Host Godot demo (store/has/get/delete roundtrip in the editor build)
godot-4 --headless --import --path godot_secure_password_store
godot-4 --headless --path godot_secure_password_store --quit-after 120

# Android (Docker, both profiles; then on-emulator/device roundtrip)
docker build -f rust/secure_password_store/Dockerfile.android \
  -t secure-password-store/android:example rust/secure_password_store
```

Success criteria: the demo project stores, reads back, and deletes a test
secret on (a) the host desktop build, (b) an `x86_64` Android emulator, and
(c) an `arm64-v8a` device/emulator image — and reports a clean error (never
a crash, never secret material in the message) when storage is unavailable.
