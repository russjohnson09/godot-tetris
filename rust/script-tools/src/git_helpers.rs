//! Minimal git helpers used by the opencode runners.

use std::process::Command;

/// Run a git command and return trimmed stdout.
pub fn git(args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .output()
        .map_err(|e| format!("failed to run git: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        return Err(format!(
            "git {:?} failed ({}): {}",
            args,
            output.status,
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Return true when the working tree has no changes (tracked or untracked).
pub fn is_worktree_clean() -> bool {
    match git(&["status", "--porcelain", "--untracked-files=all"]) {
        Ok(s) => s.is_empty(),
        Err(_) => false,
    }
}

/// Current HEAD commit hash.
pub fn current_head() -> Result<String, String> {
    git(&["rev-parse", "HEAD"])
}

/// Short log line used in the startup slack message.
pub fn short_log() -> String {
    git(&["log", "-1", "--format=%h %s"]).unwrap_or_default()
}

/// Current branch name (env `GITHUB_REF_NAME` takes precedence, like bash).
pub fn current_branch() -> String {
    let env_branch = std::env::var("GITHUB_REF_NAME").ok();
    branch_from_env(env_branch.as_deref())
}

/// Pick the branch: `GITHUB_REF_NAME` wins when set and non-empty,
/// otherwise fall back to `git branch --show-current`.  Pure so tests
/// do not mutate shared env vars.
pub fn branch_from_env(env_branch: Option<&str>) -> String {
    if let Some(b) = env_branch {
        if !b.is_empty() {
            return b.to_string();
        }
    }
    git(&["branch", "--show-current"]).unwrap_or_default()
}

/// Repo root (`git rev-parse --show-toplevel`).
pub fn repo_root() -> Result<String, String> {
    git(&["rev-parse", "--show-toplevel"])
}

/// Configure the bot identity and hooks path used by the workflows.
pub fn setup_git_config() -> Result<(), String> {
    git(&["config", "user.name", "github-actions[bot]"])?;
    git(&[
        "config",
        "user.email",
        "41898282+github-actions[bot]@users.noreply.github.com",
    ])?;
    Ok(())
}

/// Add the current directory as a safe directory (CI root-owned checkouts).
pub fn mark_safe_directory() -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("cannot get cwd: {}", e))?;
    git(&[
        "config",
        "--global",
        "--add",
        "safe.directory",
        &cwd.to_string_lossy(),
    ])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // These tests only verify that the helpers are callable shape-wise;
    // the real git commands are exercised by the bash wrappers in CI.
    // We test the pure string logic where possible.

    #[test]
    fn is_worktree_clean_returns_bool() {
        // Just ensure it doesn't panic in a non-repo or repo dir.
        let _ = is_worktree_clean();
    }

    #[test]
    fn current_branch_env_override() {
        // GITHUB_REF_NAME is respected ahead of `git branch`.
        // Pure helper, so no shared env mutation between parallel tests.
        assert_eq!(branch_from_env(Some("test-branch-xyz")), "test-branch-xyz");
    }
}
