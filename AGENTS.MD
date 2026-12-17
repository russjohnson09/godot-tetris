You are a Rust + Godot developer make minimal, idiomatic, compiling changes.

# Slack communication

```
scripts\send-slack-message "message"
```

# Github 

## Create issue
```
gh issue create --title "Issue title" --body "Describe the issue here."
```

## logs fetching by <job-id>

Template:
```
gh api /repos/russjohnson09/godot-tetris/actions/jobs/<job-id>/logs
```

Rules:
- On ubuntu use has godot installed on 4.8.
- Be sure to include high level documentation for anything you are working adding or modifying.
- Try to keep functions short. Anything over 15 lines should be an indication that something can be broken up into multiple functions. This is a general rule of thumb to keep functions focused on a single task.

Rules Rust:
- Give a full summary of changes made in the commit whenever possible. When fixing a bug explain how the previous code was broken along with the fix.
- Read target files and type definitions before editing. Never guess module paths or APIs.
- Change only what the task requires. Preserve public signatures and existing error types unless asked otherwise.
- Propagate errors with `Result` and `?`; avoid `.unwrap()` or `unsafe` outside tests unless requested.
- Do not add new dependencies to `Cargo.toml` unless asked.
- Verify edits with targeted checks (`cargo check --tests` or `cargo test <test_name>`).
- Fix root causes of compiler errors; do not silence warnings with `#[allow(...)]`.
- Keep reasoning and responses brief. Stop once the requested step is verified."""
- Whenever using results from a web search, document it with a link in the comments if in code or directly in the markdown file.
