# Devin Chat

Minimal Godot 4 chat client for Devin's OpenAI-compatible inference
gateway — the same backend the Devin CLI and the
`@cognitionai/opencode-devin` plugin use. Targets Android (portrait
layout, `INTERNET` permission enabled in `export_presets.cfg`) and
desktop.

## API

- Endpoint: `https://server.codeium.com/api/v1/chat/completions`
- Auth: `Authorization: Bearer <key>` — paste a Devin API key or
  session token (the same credential `DEVIN_API_KEY` carries).
- Default model: `swe-2-flash` (the free SWE model, same as
  `devin/swe-2-flash` in `.github/opencode-devin-test/opencode.jsonc`).
  Editable in the Model field.

## API key storage

The key is asked for once and stored between sessions:

1. If the `SecurePasswordStore` GDExtension
   (`rust/secure_password_store`) is built for the running platform,
   the key lives in the OS credential store (Android Keystore-backed
   `SharedPreferences` on Android, Windows Credential Manager, Linux
   keyutils).
2. Otherwise it falls back to `user://devin_chat.cfg` (app-private
   storage on Android).

`DEVIN_API_KEY` in the environment seeds the key when nothing is
stored yet. The saved key is never echoed back into the field — the
placeholder shows "API key saved — type to replace".

## Testing

```bash
godot --headless --path godot/devin_chat --import
godot --headless --path godot/devin_chat -s res://tests/test_devin_chat.gd
```

## Android build

Export the "Android" preset (debug signing works out of the box once
the editor's Android SDK settings are configured). For the optional
secure-store library, cross-compile the extension with cargo-ndk first
(see `rust/secure_password_store/ANDROID_SETUP.MD` and the pattern in
`godot/secure_password_store/Dockerfile`); without it the app simply
uses the `user://` fallback.
