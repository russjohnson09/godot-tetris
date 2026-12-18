# Bot Tasks

This document lists the bot-driven tasks that are executed via GitHub Actions workflows in this repository.

## Workflow

The `.github/workflows/opencode-implement.yml` drives the checklist in this file via the configs in `opencode-configs/`.

## Current Tasks

| Task ID | Description | Status | Config |
|---|---|---|---|
| `docs-update` | Update all out-of-date documentation, add Rust style guidelines | In progress | `opencode-configs/docs-update.json` |
| `lint-fix` | Fix clippy warnings across workspaces | Pending | `opencode-configs/lint-fix.json` |
| `test-coverage` | Add missing unit tests per `test_targets.md` | Pending | `opencode-configs/test-coverage.json` |

## Config Directory

```
opencode-configs/
├── docs-update.json      # This task
├── lint-fix.json
└── test-coverage.json
```

Each config points to a specific `AGENTS.md` (or similar) and instructs the bot on scope, model, and output format.

## References

- `.github/workflows/opencode-implement.yml`
- `.github/workflows/opencode-review.yml`
- `AGENTS.MD` (root) — general agent guidance
- `rust/tetris/AGENTS.md` — crate-specific rules
