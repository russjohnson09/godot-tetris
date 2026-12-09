# Example workflows

Sample GitHub Actions workflows that are **not active**: files here do
nothing until copied into `.github/workflows/`.

| File | What it does |
|---|---|
| `example-opencode.yml` | Runs OpenCode as a GitHub bot on manual dispatch |
| `build-godot-openrouter-chat-android.yml` | Builds the `godot_openrouter_chat` GDExtension for Android arm64 and uploads the library as an artifact |

## `build-godot-openrouter-chat-android.yml`

Builds the Android version of the Rust GDExtension used by
`godot_openrouter_chat` (crate `openrouter_chat_godot` in the
`rust/openrouter_chat` workspace) for **arm64-v8a**
(`aarch64-linux-android`) — the only Android ABI declared in
`godot_openrouter_chat/OpenRouterChatGodot.gdextension`
(`android.debug.arm64` / `android.release.arm64`). The setup follows
`.github/workflows/build-extensions.yml`, which builds the Tetris
extension for Android the same way: Android SDK/NDK 27.2.12479018 via
`sdkmanager`, then `cargo ndk -t arm64-v8a build`
([cargo-ndk](https://github.com/bbqsrc/cargo-ndk)).

### Usage

1. Copy the file, keeping the name, into the live workflows directory:

   ```bash
   cp example_workflows/build-godot-openrouter-chat-android.yml .github/workflows/
   ```

2. Run it manually — Actions tab → “Build godot_openrouter_chat (Android
   arm64) example” → **Run workflow**, or:

   ```bash
   gh workflow run build-godot-openrouter-chat-android.yml -f profile=release
   ```

   The `profile` input (`release` by default, or `debug`) selects the
   Cargo profile, matching the `android.release.arm64` /
   `android.debug.arm64` `.gdextension` entries.

3. Download the `godot_openrouter_chat-android-arm64-<profile>` artifact
   from the run and unzip it at the repository root. The workflow stages
   the library at the exact path the `.gdextension` file expects, so the
   unzip restores:

   ```
   rust/openrouter_chat/openrouter_chat_godot/target/aarch64-linux-android/<profile>/libopenrouter_chat_godot.so
   ```

4. Open `godot_openrouter_chat` in Godot as usual; the Android library
   is picked up from that path when exporting/running on Android.

### Notes and limitations

- **Extension only, not an APK.** The workflow cross-compiles and uploads
  the GDExtension `.so`. Producing an installable `.apk`/`.aab`
  additionally needs Godot's Android export templates installed and an
  `export_presets.cfg` with an Android preset (plus signing for release
  builds); `godot_openrouter_chat` does not have an export preset yet.
- **TLS is rustls, not OpenSSL.** `reqwest` is configured with
  `default-features = false` and the `rustls-tls-webpki-roots` feature in
  `rust/openrouter_chat/core/Cargo.toml` and
  `rust/openrouter_chat/openrouter_chat_godot/Cargo.toml`, so the Android
  build needs no prebuilt OpenSSL for Android (see the “Building” section
  of `godot_openrouter_chat/SECURE_KEY_STORAGE.MD`).
- **Secure key storage on Android** uses the Android Keystore-backed
  store from `openrouter_chat_core::secret_store`, which needs the host
  app to have initialized `ndk-context`; otherwise storage calls return
  an error and the app falls back to environment variables. See
  `godot_openrouter_chat/SECURE_KEY_STORAGE.MD`.
- To also build other ABIs (e.g. x86_64 for emulators), add matching
  `android.*.x86_64` entries to the `.gdextension` file and a
  `cargo ndk -t x86_64` build to the workflow.
