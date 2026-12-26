# Git flow

This repo uses a simplified git-flow model: `main` is the release branch and
`dev` is the integration branch. `main` is protected by rulesets (see
`github/rulesets/`) requiring green checks. `dev` keeps only
deletion/non-fast-forward protection; direct pushes are allowed so
release-merge conflicts can be resolved when needed.

## Branches

- **`main`** — release branch. Always contains code that passed the full
  PR gate and is up to date with itself (strict status-check policy). Only
  updated via `dev → main` release PRs (and, later, `hotfix/*` PRs).
- **`dev`** — integration branch. Feature work lands here first via PR by
  convention. `dev` is continuously tested: every merge triggers the same
  checks that `main` requires, so a red `dev` means a broken merge, not
  hidden breakage. Direct pushes are technically allowed, but feature work
  should still use PRs except for release-conflict resolution.
- **`<type>/<slug>` feature branches** — short-lived branches for a single
  change (`feat/`, `fix/`, `devin/issue-N-*`, etc.). Always branched from
  `dev` (or `main` for hotfixes) and merged back via PR — never pushed
  directly to `dev` or `main`.

## Workflow

1. Branch from `dev`: `git checkout -b feat/my-change dev` (after
   `git fetch origin && git checkout dev && git pull`).
2. Open a PR **into `dev`**. CI runs `Rust tests and clippy` and
   `Godot headless tests`; wait for both to pass even though the `dev`
   ruleset no longer hard-blocks merging.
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

## Rulesets

Branch rulesets are tracked as code in `github/rulesets/` and applied with
`./scripts/apply-rulesets.sh` (requires admin `gh` auth — merging the JSON
does **not** activate it). Current files:

- `main-1.json` — no deletion, no force-push on `main`.
- `main-2.json` — PR required; required checks `Rust tests and clippy`,
  `Godot headless tests`, and `main only accepts PRs from dev`;
  **strict** up-to-date policy so a PR can't merge on stale results.
- `dev-1.json` — no deletion, no force-push on `dev`.
- `dev-2.json` — PR/check requirements for `dev`, currently **disabled** so
  merge-conflict resolution commits can be pushed directly to `dev`.

The required status-check context names in `main-2.json` must match the job
`name:` values in `.github/workflows/rust-checks.yml`,
`.github/workflows/godot-tests.yml`, and
`.github/workflows/require-dev-to-main.yml` — renaming a job without
updating the ruleset will block merges to `main`.

`require-dev-to-main.yml` exists because rulesets cannot restrict which
head branches may target a base branch: it runs on `pull_request_target`
events targeting `main` (including `edited`, since a PR's base can change)
and fails in seconds unless the head branch is this repo's `dev`, so only
`dev → main` release PRs can land. `pull_request_target` is used on
purpose — the workflow runs the copy on `main`, so a PR cannot weaken the
gate by editing the file (safe because the job never checks out or runs
PR code).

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
