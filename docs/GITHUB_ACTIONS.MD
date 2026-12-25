# GitHub Actions conventions

Keep workflow files small enough for a human to read top-to-bottom; a
workflow that needs scrolling to understand belongs in pieces.

## Shared setup: composite actions

Shared setup lives in composite actions under `.github/actions/`:

- `setup-native-deps` — the single apt package list for ubuntu runners
  (Rust build tools, SDL/audio dev libs, Xvfb/GL/ffmpeg, speechd).
  Superset is intentional; add packages there rather than per-workflow.
- `setup-godot` — pinned Godot editor + export templates
  (`templates: none|linux|android|all`).
- `build-gdextensions` — generic `cargo build`/`cargo ndk` runner driven
  by a `specs` list.
- `build-board-games-gdextensions` — same builds with the four
  board_games crates baked in (local `uses: ./...` action references
  aren't supported inside composite actions, so it duplicates the small
  parallel build loop).
- `setup-godot` also caches the editor + export templates via
  `actions/cache` keyed on version/templates/OS, so repeat runs skip
  the ~1GB release download.

## Rust caching

Rust jobs that compile Cargo code use `sccache` with the GitHub Actions
cache backend (`SCCACHE_GHA_ENABLED=true` + `RUSTC_WRAPPER=sccache`), so
`cargo` still runs every build while unchanged `rustc` compilations are
reused across the many standalone workspaces and between runs.
`rust-checks.yml` deliberately has **no** `Swatinem/rust-cache` step: the
registry cache for ~28 workspaces saves as a multi-GB entry that does
not fit the repo's 10 GB cache budget alongside sccache's per-object
entries, so it is LRU-evicted before the next run anyway — while its
upload evicts sccache entries that *are* hitting. Crate downloads are
only seconds; don't re-add a whole-registry cache without shrinking it
(e.g. `actions/cache` on `~/.cargo/registry/cache` only). Other
workflows that keep an explicit `rust-cache` step call
`setup-rust-toolchain` with `cache: false`, because the action enables
the same cache by default and the two copies race/conflict during
post-job cleanup.

## Sequencing multi-leg pipelines

Use a thin orchestrator + reusable workflows, not one long file and not
cross-file `needs:` (which doesn't exist). Pattern, see
`build-board-games.yml`:

- The orchestrator has only `jobs.<leg>.uses:
  ./.github/workflows/<leg>.yml` plus `needs:` — failed/skipped needs
  skip dependents automatically.
- Each leg workflow uses `on: [workflow_call, workflow_dispatch]` so it
  can be dispatched individually from the Actions tab.
- `./`-relative reusable workflows resolve at the caller's ref, so
  branch pushes test the branch's own copy.
- Reusable leg workflows carry no `concurrency` block: inside a called
  workflow `github.workflow` is the *caller's* name, so a group built
  from it collides with the orchestrator's own group and the call
  fails before any job is created. The orchestrator's top-level
  `concurrency` already serializes runs.

## Triggers that don't fit one `on:` block

Give them a tiny companion workflow. See `record-assets-on-change.yml`,
which calls `record-assets.yml` via `workflow_call` when the workflow
file itself changes on any branch (a single `push` trigger can't OR
"main" with a `paths` filter).

## Recording loops

Per-project failures in recording loops are warnings, not job killers —
upload steps use `if: always()`. See `record-assets.yml`.

## GitHub App token expiry in long-running jobs

GitHub App installation tokens expire **1 hour** after minting, but the
`devin-*` jobs legitimately run for hours (a `devin` pass alone can take
~1h, and `devin-implement-issue.yml` adds up to 3 check-fix rounds with
90-minute waits each). Minting once at job start and reusing `GH_TOKEN`
means every `gh`/`git` call after the first hour 401s — this already
lost a full devin run when "Commit changes" hit `Bad credentials`.

The fix is `scripts/mint-github-app-token.sh`: it mints an installation
token in pure bash (App JWT → `POST /app/installations/{id}/access_tokens`)
so a `run:` step can refresh mid-step where
`actions/create-github-app-token` can't. Steps that use `gh`/`git` after
a long `devin` run call it, export the result as `GH_TOKEN`, append it
to `$GITHUB_ENV` for later steps, and rewrite git's
`http.https://github.com/.extraheader` (the credential checkout
persisted). The check-wait loop re-mints every ~50 minutes. Refresh
call sites guard on the script existing so branches cut before it was
added keep the old (job-start token) behavior instead of failing.
