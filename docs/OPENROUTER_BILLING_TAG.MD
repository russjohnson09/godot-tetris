# OpenRouter Billing Tag

This document describes the **OpenRouter billing tag** used by the OpenCode integration (`opencode-implement.sh`, `opencode-review.sh`, and the `opencode` Rust binary).

## Purpose

The OpenRouter billing tag is a unique identifier that maps each OpenCode run to a specific OpenRouter billing category (e.g., `openrouter_session`, `openrouter_hypothetical_cost`, `openrouter_billing_tag`). It is used to:

- Route Slack notifications to the correct OpenRouter session
- Enable cost tracking and reporting per OpenCode run
- Support OpenRouter's quota and billing systems

## How It Is Set

The tag is defined in `scripts/opencode-implement.sh` and `opencode-review.sh` as:

```bash
OPENROUTER_API_KEY="${OPENROUTER_API_KEY:-}"
MODEL="${MODEL:-openrouter/openrouter/free}"
OPENROUTER_TAG="${OPENROUTER_TAG:-default-tag}"  # Default for testing

# ... later in the script ...
export OPENROUTER_TAG="${OPENROUTER_TAG}"  # Passed to opencode child process
```

The tag is also passed to the Rust `opencode` binary via `OPENROUTER_TAG` environment variable.

## Usage in Slack Messages

The tag is echoed in the Slack start message:

```
OpenCode run started:
- OpenRouter Tag: default-tag
- Model: openrouter/openrouter/free
- Quota remaining: 42
```

## Billing Categories (Examples)

| Tag | Meaning | When Used |
|---|---|---|
| `openrouter_session` | Primary OpenCode run using the free model | Default usage of `openrouter/openrouter/free` |
| `openrouter_hypothetical_cost` | Cost estimation of free model usage | When comparing free vs. paid model costs |
| `openrouter_billing_tag` | Generic tag for billing purposes | When tagging runs that don't fit other categories |
| `openrouter_test` | Test runs with low or zero usage | CI/CD pipelines, testing |

## How to Use It

1. **Set the tag** in your script or CLI command:
   ```bash
   export OPENROUTER_TAG="openrouter_session"
   ```
2. **Verify** it's passed correctly:
   ```bash
   echo "OPENROUTER_TAG=$OPENROUTER_TAG"  # should show the tag
   ```
3. **Check Slack messages** for the tag in the start notification.

## Example in `opencode-implement.sh`

```bash
# In opencode-implement.sh
export OPENROUTER_TAG="openrouter_session"
# ... later ...
echo "OpenCode run started:" >> "$SLACK_MESSAGE_FILE"
echo "  OpenRouter Tag: $OPENROUTER_TAG" >> "$SLACK_MESSAGE_FILE"
```

## References

- `scripts/opencode-implement.sh` — sets and exports `OPENROUTER_TAG`
- `scripts/opencode-review.sh` — sets and exports `OPENROUTER_TAG`
- `rust/script-tools/README.md` — references `docs/OPENROUTER_BILLING_TAG.MD`
- `rust/openrouter.rs` — uses `OPENROUTER_TAG` for session cost calculation
- `docs/OPENROUTER_SESSION_COST.MD` — detailed session cost documentation
- `docs/OPENROUTER_HYPOTHETICAL_COST.MD` — hypothetical cost calculation