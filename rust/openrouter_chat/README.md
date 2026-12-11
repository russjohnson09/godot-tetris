# openrouter_chat

A simple Rust CLI chat application that makes requests to the **OpenRouter** AI API.

## Overview

`openrouter_chat` sends a message to the OpenRouter chat completions endpoint and prints the chosen response content. It supports an optional `OPENROUTER_API_KEY` header for authentication.

## Usage

Execute all cargo commands from the repository root.

### Build

```bash
cargo build --manifest-path rust/openrouter_chat/Cargo.toml
```

### Run

```bash
cargo run --manifest-path rust/openrouter_chat/Cargo.toml --bin openrouter_chat
```

Or simply:

```bash
cargo run --manifest-path rust/openrouter_chat/Cargo.toml --release -- openrouter_chat
```

### Chat window (ggez/egui)

The window is laid out in three areas, so the input box is always visible:

- **Top:** model dropdown for selecting the OpenRouter model.
- **Middle:** scrollable chat history (`You:` / `Assistant:` messages).
- **Bottom:** message input box and **Send** button.

Type in the input box at the bottom (it is focused when the app starts) and
press **Enter** — or click **Send** — to send the message. Focus stays in the
box after sending so you can keep typing. If a send fails, the error is shown
in the input panel and your text is kept so you can retry or edit it.

Requests run on a background thread, so the window stays responsive while
waiting for the reply: your message appears in the history immediately,
followed by an animated `chat ...` indicator, and the **Send** button is
disabled until the reply arrives (you can still type ahead in the input box).

### Environment Variables

| Variable | Description |
|---|---|
| `OPENROUTER_MODEL` | Model path to send to (default: `openrouter/openrouter/free`) |
| `OPENROUTER_API_KEY` | Bearer token for authenticated requests |

Example:

```bash
OPENROUTER_MODEL="my/model" OPENROUTER_API_KEY="sk-..." cargo run -- ...
```

### Example Request

The binary posts the following JSON payload to `https://openrouter.ai/api/v1/chat/completions`:

```json
{
  "model": "<model>",
  "messages": [
    { "role": "user", "content": "Hello, OpenRouter!" }
  ]
}
```

If an `OPENROUTER_API_KEY` is set, the request includes an `Authorization: Bearer <key>` header.

### Response Handling

The program parses the JSON response into `ChatResponse`, extracts the first `choices[0].message.content`, and prints it:

```
Response: <chosen text>
```

If no choice is returned, it prints `No choices in response`.

## Dependencies

- `reqwest = { version = "0.12", features = ["blocking", "json"] }`
- `serde = { version = "1", features = ["derive"] }`

## Secure API key storage (Godot extension)

The Godot extension (`openrouter_chat_godot`) can store one API key per
provider (OpenRouter, Google) in the OS credential store — Windows
Credential Manager on Windows, Android Keystore-encrypted preferences on
Android, kernel keyutils on Linux — via `openrouter_chat_core::secret_store`.
See `godot_openrouter_chat/SECURE_KEY_STORAGE.MD` for details.
