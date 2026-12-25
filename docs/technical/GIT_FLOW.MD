# Git flow

This repo uses a simplified git-flow model: `main` is the release branch and
`dev` is the integration branch. Both are protected by rulesets (see
`github/rulesets/`) and both must stay green — the same CI checks gate PRs
into either branch.

## Branches

- **`main`** — release branch. Always contains code that passed the full
  PR gate and is up to date with itself (strict status-check policy). Only
  updated via `dev → main` release PRs (and, later, `hotfix/*` PRs).
- **`dev`** — integration branch. Feature work lands here first via PR.
  `dev` is continuously tested: every merge triggers the same checks that
  `main` requires, so a red `dev` means a broken merge, not hidden breakage.
- **`<type>/<slug>` feature branches** — short-lived branches for a single
  change (`feat/`, `fix/`, `devin/issue-N-*`, etc.). Always branched from
  `dev` (or `main` for hotfixes) and merged back via PR — never pushed
  directly to `dev` or `main`.

## Workflow

1. Branch from `dev`: `git checkout -b feat/my-change dev` (after
   `git fetch origin && git checkout dev && git pull`).
2. Open a PR **into `dev`**. CI runs `Rust tests and clippy` and
   `Godot headless tests`; the ruleset blocks merge until both pass and the
   branch is up to date.
3. When `dev` has accumulated a batch worth releasing, open a PR
   **`dev → main`**. Because `main` uses a strict status-check policy, the
   release PR must be rebased/merged onto the latest `main` and pass CI on
   that exact merge result before it can land.
4. After a release PR merges, `dev` may need a merge back from `main` if
   the release used squash/rebase (it will, to keep `dev` and `main`
   histories aligned).

## Roadmap

This is deliberately less than full git-flow. Planned additions:

- **`release/*` branches** — cut from `dev` when a release is being
  finalized; only bugfixes land there, and the branch merges to both `main`
  and `dev`.
- **`hotfix/*` branches** — cut from `main` for urgent production fixes;
  merge to `main` immediately and back-merge to `dev`.
- Possibly **merge queue** or scheduled `dev → main` release PRs instead of
  ad-hoc merges.

Until then: everything goes through PRs, `dev` is the default target for
feature work, and `main` only moves via release PRs from `dev`.

## Issue auto-close

GitHub's `Closes #N` keyword only auto-closes an issue when the merge
lands on the **default branch** (`main`), but feature PRs merge into
`dev`. To avoid issues staying open until the next `dev → main` release
PR, `.github/workflows/close-linked-issues.yml` runs when a PR into `dev`
is merged and closes the PR's linked issues (`closingIssuesReferences`:
closing keywords in the PR body/commits and manual sidebar links).

## Rulesets

Branch rulesets are tracked as code in `github/rulesets/` and applied with
`./scripts/apply-rulesets.sh` (requires admin `gh` auth — merging the JSON
does **not** activate it). Current files:

- `main-1.json` — no deletion, no force-push on `main`.
- `main-2.json` — PR required; required checks `Rust tests and clippy` and
  `Godot headless tests`; **strict** up-to-date policy so a PR can't merge
  on stale results.
- `dev-1.json` / `dev-2.json` — same shape as `main-1`/`main-2`, applied to
  `dev`, so the integration branch gets the same green guarantee.

The required status-check context names in `main-2.json`/`dev-2.json` must
match the job `name:` values in `.github/workflows/rust-checks.yml` and
`.github/workflows/godot-tests.yml` — renaming a job without updating the
rulesets will block merges to both branches.

## CI coverage

`rust-checks.yml` and `godot-tests.yml` run on every `pull_request` event regardless of target
branch, so PRs into `dev` and into `main` get identical gating. Each file's
`Detect changes` job can skip its test job — `rust-checks.yml` only runs
when rust-related paths changed (`rust/**`, the workflow itself, or the
actions it uses), and `godot-tests.yml` skips `docs_only` PRs. A job
skipped by `if:` counts as a passing required check, so skipped PRs still
merge. The build workflows under `.github/workflows/build-*.yml` are not
part of the required gate — `main` is "tested" in the sense of the two
required checks, not every workflow in the repo.
