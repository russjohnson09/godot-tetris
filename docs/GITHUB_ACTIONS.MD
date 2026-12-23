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
- Inside a called workflow `github.workflow` is the *caller's* name, so
  a `concurrency.group` built from it collides with the orchestrator's
  own group and the call fails before any job is created. Give each
  reusable workflow a literal group prefix (see the `board-games-*`
  groups in `build-board-games-{linux,android,windows}.yml`).

## Triggers that don't fit one `on:` block

Give them a tiny companion workflow. See `record-assets-on-change.yml`,
which calls `record-assets.yml` via `workflow_call` when the workflow
file itself changes on any branch (a single `push` trigger can't OR
"main" with a `paths` filter).

## Recording loops

Per-project failures in recording loops are warnings, not job killers —
upload steps use `if: always()`. See `record-assets.yml`.
