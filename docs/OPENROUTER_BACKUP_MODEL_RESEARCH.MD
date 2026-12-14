# OpenRouter Backup / BYOK Model Research

## Overview

When the OpenRouter free model quota is exhausted, the existing workflow falls back to a secondary model via the `SECONDARY_MODEL` environment variable. This document describes the full fallback mechanism, how BYOK (Bring Your Own Key) integration works, and how to configure it without touching `.github/` workflow files.

## How the Quota Fallback Works (existing code)

The bash helper `check_openrouter_quota()` in `scripts/opencode-common.sh` queries the Rust `script-tools` binary for remaining free-requests:

- `scripts/opencode-common.sh#check_openrouter_quota` (line 32–42):
  - Calls `openrouter-remaining` subcommand from `script-tools`.
  - If `remaining > 0`: keep using `openrouter/openrouter/free`.
  - If `remaining == 0`: set `MODEL=$SECONDARY_MODEL` and emit a Slack message `"Using $MODEL instead"`.
- The `SECONDARY_MODEL` value (`google/gemini-flash-lite-latest`) is defined in the GitHub workflow env: `MODEL: openrouter/openrouter/free` and `SECONDARY_MODEL: google/gemini-flash-lite-latest` (`.github/workflows/opencode-implement.yml` line 59).
- The variable is also exported by `scripts/opencode-implement.sh` and `scripts/opencode-review.sh` and included in the Slack "run started" message via `OPENCODE_OPENROUTER_TAG`.

## Configuring the Backup Model (without touching `.github/`)

1. **Set `SECONDARY_MODEL` in your environment** before running the scripts.  
   Example (bash):
   ```bash
   export SECONDARY_MODEL="google/gemini-flash-lite-latest"
   ```

2. **Add / update the variable in `scripts/opencode-implement.sh` / `scripts/opencode-review.sh`** if you want the tag to be emitted in Slack messages automatically:
   ```bash
   export OPENCODE_OPENROUTER_TAG="godot-tetris opencode implement"
   # The script already reads MODEL / SECONDARY_MODEL; just ensure they are set.
   ```

3. **Rust `script-tools` binary** already supports reading `MODEL` and `SECONDARY_MODEL` from the environment (`OPENROUTER_API_KEY` env var is required for quota checks). The logic lives in `scripts/opencode-common.sh` and the Rust `cmd_openrouter_remaining` function.

4. **Provider-level fallback (`allow_fallbacks`)** — OpenRouter also supports per-request fallback control via the `provider.allow_fallbacks` boolean in API requests. When `false`, the router will not fall back to other providers if the primary is unavailable. This is distinct from the quota-exhaust fallback described above. See OpenRouter docs:
   - https://openrouter.ai/docs/guides/features/provider-routing.md#disabling-fallbacks

## BYOK (Bring Your Own Key) Integration

- **Endpoint**: `GET https://openrouter.ai/api/v1/key` returns remaining free-model requests and can be used to decide when to switch to BYOK.
- **BYOK API** (TypeScript SDK): `openRouter.byok.list()`, `byok.create(...)`, `byok.get(...)`, `byok.update(...)`, `byok.delete(...)`. Requires a management API key.
- Documentation:
  - BYOK overview: https://openrouter.ai/docs/client-sdks/typescript/sdks/byok/README.md
  - List, create, get, update, delete operations documented in the same page.
- In the existing bash/Rust pipeline, BYOK is not yet wired into the quota-check flow, but the primitives exist. To add BYOK as an additional fallback after free quota exhaustion, one could modify `check_openrouter_quota` to set `MODEL=$SECONDARY_MODEL` where `$SECONDARY_MODEL` is a BYOK-configured model slug.

## References

- OpenRouter app attribution / headers (HTTP-Referer, X-OpenRouter-Title): https://openrouter.ai/docs/app-attribution.md
- API headers overview: https://openrouter.ai/docs/api_reference/overview#headers
- Provider routing guide (default routing, `allow_fallbacks`, `order`, `only`, `ignore`): https://openrouter.ai/docs/guides/features/provider-routing.md
- BYOK client SDK docs: https://openrouter.ai/docs/client-sdks/typescript/sdks/byok/README.md
- script-tools env vars: https://openrouter.ai/docs/guides/features/provider-routing.md#environment-variables
- OpenCode config reference: https://opencode.ai/docs/providers#requests
