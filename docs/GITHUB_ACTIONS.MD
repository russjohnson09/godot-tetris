# GitHub Actions conventions

Keep workflow files small enough for a human to read top-to-bottom; a
workflow that needs scrolling to understand belongs in pieces.

## Shared setup: composite actions

Shared setup lives in composite actions under `.github/actions/`:

- `setup-native-deps` — the single apt package list for ubuntu runners
  (Rust build tools, SDL/audio dev libs, Xvfb/GL/ffmpeg, speechd).
  Superset is intentional; add packages there rather than per-workflow.
  `alsa_dummy: "true"` also loads `snd-dummy` for agent workflows that
  may run audio-enabled apps headlessly.
- `setup-godot` — pinned Godot editor + export templates
  (`templates: none|linux|android|all`).
- `build-gdextensions` — generic `cargo build`/`cargo ndk` runner driven
  by a `specs` list. Host builds share one `CARGO_TARGET_DIR` for the
  step so common deps compile once across the standalone workspaces,
  then copy each cdylib back to the per-workspace `target/debug/` path
  the `.gdextension` files reference.
- `build-board-games-gdextensions` — same builds with the four
  board_games crates baked in (local `uses: ./...` action references
  aren't supported inside composite actions, so it duplicates the small
  parallel build loop).
- `build-board-games-godot3-gdextensions` — same for the Godot 3
  project: builds the seven `godot/<name>_godot3/rust` workspaces with
  `--no-default-features` (vendored gdnative API JSON, so no Godot 3
  binary needed), then copies the host `.so`/`.dll` (or `cargo ndk`
  Android `.so`) into `godot/board_games_godot3/bin/` where the
  `*.gdnlib` entries point.
- `setup-godot` also caches the editor + export templates via
  `actions/cache` keyed on version/templates/OS, so repeat runs skip
  the ~1GB release download.

## Godot 3 board_games build (`build-board-games-godot3*.yml`)

`godot/board_games_godot3` (Godot 3.6, GLES2, GDNative `*_godot3`
crates) is built by its own orchestrator + three legs:
`build-board-games-godot3.yml` chains linux -> android -> windows on
push to **main and dev** (the Godot 4 `build-board-games.yml` only runs
on dev now). Legs share the Godot 4 structure but differ in:

- `GODOT_VERSION: "3.6"` via `setup-godot` (the action's download URL
  pattern is the same; the binary is named `godot`).
- Import is `--editor --quit` (Godot 3 has no `--import` flag), under
  Xvfb with `--video-driver GLES2`.
- Rust crates come from `godot/<name>_godot3/rust`, built with
  `--no-default-features` by `build-board-games-godot3-gdextensions`.
- Exports use `export_presets.cfg` (Linux / Linux ARM64 / Windows /
  Android presets) and the Windows leg also builds an Inno Setup
  installer from `godot/board_games_godot3/installer.iss`.

`release.yml` keys off the **Godot3** build workflow now and attaches
its artifacts (BoardGamesGodot3.*), since the Godot 4 build no longer
runs on main.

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

## Screenshots in the job summary

`godot-tests.yml` captures deterministic `godot/board_games`
screenshots (currently Klondike via
`tools/capture_klondike_screenshots.tscn`) under Xvfb + opengl3 —
`--headless` uses the dummy renderer and returns empty viewport
images — and shows them in the job's GitHub summary.

GitHub's step-summary sanitizer strips `data:` URIs, so inline
images need real HTTPS URLs: the job pushes the PNGs to the
`ci-screenshots` branch at `runs/<run_id>/board-games/` through the
Contents API (a `git push` would smudge `*.png` through Git LFS and
raw URLs would serve pointer text, not images) and embeds the
`raw.githubusercontent.com` links. The job declares
`permissions: contents: write` for this; fork PRs get a read-only
token, so the publish step warns and the summary falls back to the
`godot-board-games-screenshots` artifact link. Capture/publish
failures never fail the check — screenshots are review aids.

## Android APK signing and versioning

`build-board-games-android.yml` produces `BoardGames.apk`. Two things
decide whether it can update-install over a previous copy:

- **Signature** — Android refuses an update signed by a different key.
  The job signs with a stable release keystore decoded from the
  `ANDROID_KEYSTORE_BASE64` / `ANDROID_KEYSTORE_PASSWORD` /
  `ANDROID_KEY_ALIAS` secrets and exports via `--export-release` when
  they exist; otherwise it falls back to a throwaway per-run debug
  keystore (`--export-debug`), whose APKs can never update-install.
- **versionCode** — set automatically before export to
  `max(github.run_number, previous + 1)` in `export_presets.cfg`, so it
  only ever increases. All three platform legs first run
  `scripts/stamp-board-games-version.sh`, which stamps both
  `application/config/version` (read by the game-select watermark) and
  Android's `version/name`: main-branch builds use the same next-patch
  version `release.yml` will tag plus the workflow run number as build
  metadata (`1.0.12+75`), while other branches use `dev.<run-number>`.
  Windows executable metadata is stamped separately as numeric
  four-part versions because it cannot represent semver build metadata.

One-time setup: run `scripts/setup-android-keystore.sh` — it generates
`keys/board-games.keystore` (gitignored) with a random password, writes
the password and a base64 copy next to it, validates the pair, and
prints the remaining steps. Back up `keys/board-games.keystore` and
`keys/keystore-password.txt` somewhere safe — losing them means no app
can ever update-install again. Then add three Actions secrets
(Settings → Secrets and variables → Actions): `ANDROID_KEYSTORE_BASE64`
(contents of `keys/board-games.keystore.b64`),
`ANDROID_KEYSTORE_PASSWORD` (contents of `keys/keystore-password.txt`;
must equal the key password — Godot's signer uses one password for
both), and `ANDROID_KEY_ALIAS` (`boardgames`).

For local exports there is **no** Editor Settings field for the release
keystore (Godot only registers `export/android/debug_keystore*` there);
the release credentials are export-preset options or the
`GODOT_ANDROID_KEYSTORE_RELEASE_{PATH,USER,PASSWORD}` environment
variables, which override the preset. On this machine they are set as
persistent user env vars (`setx`) pointing at
`D:\dev\godot-tetris\keys\board-games.keystore` — restart the editor so
it inherits them, then `--export-release` (or an export with "Export
With Debug" unchecked) signs with the same key as CI. The preset's
Keystore fields would also work but store the password in plaintext in
`export_presets.cfg`, which is committed — don't use them.

Note: the v1.0.0 release APK was signed with a throwaway debug key, so
the first release-signed APK still requires one manual uninstall before
updates work from then on.

## Passing prompts to the Devin CLI

Never interpolate a prompt file into the `devin` command line —
`devin -p "$(cat /tmp/prompt.md)"` puts the whole file in argv, and a
prompt that embeds a large PR diff or failed-job log tails exceeds the
kernel's per-argument limit (~128 KiB), failing with `Argument list too
long` before devin starts. Always pass the file with
`devin -p --prompt-file /tmp/prompt.md` instead.

## GitHub App token expiry in long-running jobs

GitHub App installation tokens expire **1 hour** after minting, but the
`devin-*` jobs legitimately run for hours (a `devin` pass alone can take
~1h, and `devin-implement-issue.yml` adds up to 3 check-fix rounds with
90-minute waits each, then squash-merges the PR into `dev` once a round
comes back green — updating the branch from `dev` first when the
strict-status-check ruleset requires it). Merge-on-green keys off CI
only: `dev`'s ruleset has `required_approving_review_count: 0`, so an
outstanding `CHANGES_REQUESTED` review from `devin-review-pr` does not
make the PR unmergeable and the bot can merge over it (a
`devin-pr-review-changes` fix round that loses the race just fails its
push; its route job also skips non-open PRs). Minting once at job start and reusing `GH_TOKEN`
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

Permission keys in the JSON argument use the REST API's snake_case
names (`pull_requests`, not the workflow-style `pull-requests`); the
script normalizes hyphens to underscores, but write them correctly
anyway — an unknown name fails the whole mint with HTTP 422 "The
permissions requested are not granted to this installation."

Installing the refreshed token as a git `extraheader` must first remove
`actions/checkout`'s persisted auth: checkout stores its token in an
`includeIf`'d credentials file, git sends *every* configured
`extraheader`, and two `Authorization` headers get an HTTP 400
("Duplicate header") on push. The call sites unset any existing
`http.https://github.com/.extraheader`, remove the `includeIf.*`
entries from the local config, then set ours with `--replace-all` so
re-mints don't stack headers. The `includeIf` cleanup must tolerate
zero matches: `git config --get-regexp` exits 1 when nothing matches,
and under `bash -e`/`pipefail` that kills the step silently (this is
what failed the check-wait step after "Commit changes" had already
stripped the keys) — so the read loop ends with `|| true`.
