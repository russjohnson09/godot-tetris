# GitHub Issue Creation Research for russjohnson09/godot-tetris

**Task:** BOT_TASKS.MD Task 124 - "attempt to create an issue for https://github.com/russjohnson09/godot-tetris. If this fails research changes required to make this possible. Put findings under docs/"

---

## Summary

**Result:** Cannot create an issue directly in the current environment. No GitHub authentication token is available.

**Repository:** https://github.com/russjohnson09/godot-tetris (public, issues enabled)

---

## Attempted Methods

### 1. GitHub CLI (`gh`) - Failed
```bash
$ gh auth status
You are not logged into any GitHub hosts. To log in, run: gh auth login

$ gh issue create --title "Test Issue" --body "Test body"
gh: To use GitHub CLI in a GitHub Actions workflow, set the GH_TOKEN environment variable.
```

### 2. GitHub REST API (curl) - Authentication Required
```bash
# Anonymous GET works:
$ curl -s https://api.github.com/repos/russjohnson09/godot-tetris
HTTP 200 - Repository info returned

# POST to create issue requires authentication:
$ curl -X POST -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/russjohnson09/godot-tetris/issues \
  -d '{"title":"Test","body":"Test"}'
HTTP 401 - "Requires authentication"
```

### 3. GitHub GraphQL API - Authentication Required
```bash
$ gh api graphql -f query='mutation { createIssue(input: {repositoryId: "R_kgDOWFjrTg", title: "Test", body: "Test"}) { issue { number } } }'
gh: To use GitHub CLI in a GitHub Actions workflow, set the GH_TOKEN environment variable.
```

---

## Repository State (Verified)

| Property | Value |
|----------|-------|
| Owner | russjohnson09 |
| Repo | godot-tetris |
| Visibility | Public |
| Issues Enabled | Yes (via API response) |
| Current Issues/PRs | 8 total (all are PRs, 1 open) |
| Default Branch | feat/build-apk |

---

## Required Changes to Enable Issue Creation

### Option A: Personal Access Token (PAT) - Recommended for Local/CI Use

1. **Create PAT at GitHub:**
   - Go to https://github.com/settings/tokens
   - Generate new token (classic) with `repo` scope
   - Copy token (shown once)

2. **Set in Environment:**
   ```bash
   export GH_TOKEN="ghp_xxxxxxxxxxxx"
   # OR
   export GITHUB_TOKEN="ghp_xxxxxxxxxxxx"
   ```

3. **Use with gh CLI:**
   ```bash
   gh auth login --with-token <<< "$GH_TOKEN"
   gh issue create --title "My Issue" --body "Description"
   ```

4. **Use with curl:**
   ```bash
   curl -X POST \
     -H "Authorization: Bearer $GH_TOKEN" \
     -H "Accept: application/vnd.github+json" \
     https://api.github.com/repos/russjohnson09/godot-tetris/issues \
     -d '{"title":"My Issue","body":"Description"}'
   ```

### Option B: GitHub App - For Automation/Bots

1. **Create GitHub App:**
   - Settings → Developer settings → GitHub Apps → New GitHub App
   - Permissions: Issues (Read & Write), Metadata (Read)
   - Install on `russjohnson09/godot-tetris`

2. **Generate Installation Token:**
   ```bash
   # Using app private key (PEM) and app ID
   # Generate JWT, then request installation token
   ```

3. **Use in CI/CD:**
   - Store private key as secret
   - Generate token at runtime

### Option C: GitHub Actions `GITHUB_TOKEN` - For Workflow Automation

In `.github/workflows/*.yml`:
```yaml
permissions:
  issues: write  # Required to create issues

steps:
  - name: Create issue
    uses: actions/github-script@v7
    with:
      script: |
        github.rest.issues.create({
          owner: 'russjohnson09',
          repo: 'godot-tetris',
          title: 'Automated issue',
          body: 'Created by workflow'
        })
```

Or with `gh` in workflow:
```yaml
  - name: Create issue
    env:
      GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
    run: gh issue create --title "Automated" --body "From workflow"
```

### Option D: Fine-grained PAT (GitHub Enterprise Cloud / New PAT Format)

1. **Create at:** https://github.com/settings/personal-access-tokens/new
2. **Scope to:** Single repository (`russjohnson09/godot-tetris`)
3. **Permissions:** Issues → Read & Write
4. **Expiration:** Set appropriate TTL

---

## Current Environment Constraints

| Environment | Token Available? | Can Create Issue? |
|-------------|------------------|-------------------|
| Local development | No (not configured) | ❌ |
| GitHub Actions (this run) | `GITHUB_TOKEN` exists but not exported to shell | ❌ |
| GitHub Actions (workflow step) | Yes, via `${{ github.token }}` | ✅ |
| OpenCode session | No | ❌ |

---

## Recommended Solution for This Project

Since this repository already uses GitHub Actions for automation (see `.github/workflows/`), the **most natural approach** is:

### 1. Add Issue Creation to Existing Workflows

Example: Add to `opencode-implement.yml` after successful run:
```yaml
- name: Create completion issue
  if: success()
  uses: actions/github-script@v7
  with:
    script: |
      const { data: issue } = await github.rest.issues.create({
        owner: 'russjohnson09',
        repo: 'godot-tetris',
        title: `OpenCode Implement Run - ${{ github.sha.slice(0,7) }}`,
        body: `OpenCode implement completed successfully.\n\nCommit: ${{ github.sha }}\nWorkflow: ${{ github.workflow }}\nRun: ${{ github.run_id }}`,
        labels: ['opencode', 'automated']
      });
      console.log(`Created issue #${issue.number}`);
```

### 2. Create Reusable Workflow for Issue Creation

```yaml
# .github/workflows/create-issue.yml
name: Create Issue
on:
  workflow_dispatch:
    inputs:
      title:
        description: 'Issue title'
        required: true
      body:
        description: 'Issue body'
        required: false
      labels:
        description: 'Comma-separated labels'
        required: false

permissions:
  issues: write

jobs:
  create:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/github-script@v7
        with:
          script: |
            const labels = '${{ github.event.inputs.labels }}'.split(',').filter(Boolean);
            const { data } = await github.rest.issues.create({
              owner: 'russjohnson09',
              repo: 'godot-tetris',
              title: '${{ github.event.inputs.title }}',
              body: '${{ github.event.inputs.body }}',
              labels
            });
            console.log(`Created issue #${data.number}: ${data.html_url}`);
```

### 3. Use `gh` CLI with Repository Secret

Add `GH_PAT` secret to repository settings, then:
```yaml
- name: Create issue via gh
  env:
    GH_TOKEN: ${{ secrets.GH_PAT }}
  run: |
    gh issue create \
      --repo russjohnson09/godot-tetris \
      --title "From workflow" \
      --body "Created via gh CLI" \
      --label "automated"
```

---

## Test Commands (Run After Token Available)

```bash
# Quick test with gh
export GH_TOKEN="your-token-here"
gh issue create --repo russjohnson09/godot-tetris \
  --title "Test Issue from Research" \
  --body "This issue was created to verify token works." \
  --label "test"

# Quick test with curl
curl -X POST \
  -H "Authorization: Bearer $GH_TOKEN" \
  -H "Accept: application/vnd.github+json" \
  https://api.github.com/repos/russjohnson09/godot-tetris/issues \
  -d '{"title":"Test via curl","body":"API test","labels":["test"]}'
```

---

## Security Considerations

1. **Never commit tokens** to repository (`.gitignore` should exclude `*.token`, `.env`, etc.)
2. **Use fine-grained PATs** when possible (repo-scoped, minimal permissions)
3. **Rotate tokens** periodically (90-day expiration recommended)
4. **Use GitHub Actions secrets** for CI/CD tokens
5. **Audit token usage** via Settings → Applications → Personal access tokens

---

## Conclusion

To create issues programmatically for `russjohnson09/godot-tetris`:

1. **Immediate**: Add a fine-grained PAT as `GH_PAT` secret in GitHub repo settings, then use in workflows
2. **Automated**: Use built-in `GITHUB_TOKEN` in GitHub Actions workflows with `issues: write` permission
3. **Local development**: Run `gh auth login` with a PAT once per machine

The repository is ready to receive issues (public, issues enabled). The only blocker is authentication, which is a security feature, not a repository configuration issue.

---

## Run result - BOT_TASKS.MD Task 126

- GH_TOKEN: `${{ secrets.WORKFLOW_TOKEN }}` is set on the "Run OpenCode implement" step in `.github/workflows/opencode-implement.yml` (see line ~139).
- Attempted issue creation with `gh` CLI authenticated via the `GH_TOKEN` environment variable (user `russjohnson09`, scopes: `repo`).
- `gh auth login --with-token` succeeded.
- Created: https://github.com/russjohnson09/godot-tetris/issues/9
- Result: issue creation succeeds when `GH_TOKEN` is available; the current OpenCode session had `GH_TOKEN` exported so issue #9 was created as verification.

Follow-up steps for environments where `GH_TOKEN` is not available:
- Local development: `gh auth login` once with a fine-grained PAT (`repo` scope), then `gh issue create --repo russjohnson09/godot-tetris ...`.
- GitHub Actions: use the built-in `GITHUB_TOKEN` with `issues: write` permission (see Option C above) or store a `GH_PAT` secret (see Option D).
- OpenCode workflow runs: ensure `GH_TOKEN: ${{ secrets.WORKFLOW_TOKEN }}` remains set on the implement step (already present in `.github/workflows/opencode-implement.yml`).

---

*Generated as part of BOT_TASKS.MD Task 124 / Task 126 - Research GitHub issue creation requirements.*