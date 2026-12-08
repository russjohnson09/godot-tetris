# openrouter_chat

A simple Rust CLI chat application that makes requests to the **OpenRouter** AI API.

## Overview

`openrouter_chat` sends a message to the OpenRouter chat completions endpoint and prints the chosen response content. It supports an optional `OPENROUTER_API_KEY` header for authentication.

## Usage

### Build

```bash
cd rust/openrouter_chat && cargo build
```

### Run

```bash
cargo run --bin openrouter_chat
```

Or simply:

```bash
cargo run --release -- openrouter_chat
```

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
