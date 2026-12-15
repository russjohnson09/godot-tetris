# Godot Projects Consolidation

## Summary

All Godot projects have been moved under the `godot/` directory to follow the existing pattern established by `godot/checkers` and `godot/marbles`.

### Moved Projects

| Old Path | New Path |
|----------|----------|
| `godot_crt_warp_shader/` | `godot/crt_warp_shader/` |
| `godot_example_extension/` | `godot/example_extension/` |
| `godot_openrouter_chat/` | `godot/openrouter_chat/` |
| `godot_othello/` | `godot/othello/` |
| `godot_secure_password_store/` | `godot/secure_password_store/` |
| `godot_tv_static_shader/` | `godot/tv_static_shader/` |
| `godot-tetris/` | `godot/tetris/` |

Already in place (no change):
- `godot/checkers/`
- `godot/marbles/`

## Required Changes to `.github/workflows/`

The following workflow files in `.github/workflows/` reference the old paths and need to be updated. **These changes have NOT been made** per the task instructions ("make no modifications to the .github directory"). The maintainer should apply these updates manually.

### 1. `.github/workflows/build-secure-password-store-android.yml`

Update the `GODOT_PROJECT_DIR` environment variable and related path references:

```yaml
# Before:
env:
  GODOT_PROJECT_DIR: godot_secure_password_store

# After:
env:
  GODOT_PROJECT_DIR: godot/secure_password_store
```

Also update comments and echo statements that reference the old path:
- `godot_secure_password_store/project.godot` → `godot/secure_password_store/project.godot`
- `godot_secure_password_store/build/Secure Password Store.apk` → `godot/secure_password_store/build/Secure Password Store.apk`
- `godot_secure_password_store/SecurePasswordStore.gdextension` → `godot/secure_password_store/SecurePasswordStore.gdextension`
- `Then open \`godot_secure_password_store\`` → `Then open \`godot/secure_password_store\``

### 2. `.github/workflows/build-godot-openrouter-chat-android.yml`

Update the `GODOT_PROJECT_DIR` environment variable:

```yaml
# Before:
env:
  GODOT_PROJECT_DIR: godot_openrouter_chat

# After:
env:
  GODOT_PROJECT_DIR: godot/openrouter_chat
```

Also update path references in comments and echo statements:
- `godot_openrouter_chat/OpenRouterChatGodot.gdextension` → `godot/openrouter_chat/OpenRouterChatGodot.gdextension`
- `godot_openrouter_chat/build/godot_openrouter_chat.apk` → `godot/openrouter_chat/build/godot_openrouter_chat.apk`
- `godot_openrouter_chat/export_presets.cfg` → `godot/openrouter_chat/export_presets.cfg`
- `godot_openrouter_chat/project.godot` → `godot/openrouter_chat/project.godot`
- `Then open \`godot_openrouter_chat\`` → `Then open \`godot/openrouter_chat\``

### 3. Other Workflow Files to Check

The following workflow files may also reference Godot project paths and should be verified:

- `.github/workflows/build-extensions.yml` - May reference `godot-tetris` or other extension paths
- `.github/workflows/opencode-implement.yml` - May reference Godot project paths in setup steps
- `.github/workflows/opencode-implement-checkers-apk.yml` - Already uses `godot/checkers` (correct)

## Example Workflows Updated

The example workflows in `example_workflows/` have been updated to use the new paths:
- `example_workflows/build-secure-password-store-android.yml`
- `example_workflows/build-godot-openrouter-chat-android.yml`
- `example_workflows/README.MD`

## Verification

After applying the `.github/workflows/` changes, verify by:
1. Running each workflow manually via `workflow_dispatch`
2. Confirming the Godot project is found and imported correctly
3. Confirming APK artifacts are produced at the expected paths

## Notes

- The `.gdextension` files use `res://` paths relative to the project directory, so moving the project directory does not affect the extension loading paths (they remain `res://../rust/...` relative to wherever the Godot project lives).
- The Rust crates in `rust/` are unaffected by this move.
- Git history is preserved via `git mv` operations.
