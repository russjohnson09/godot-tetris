# Decreasing the build time of `build-godot-checkers-android.yml`

Status: **research only** — findings and a phased plan; no code, workflow
or Dockerfile in this repository is changed by this document. Web
sources were fetched on 2026-12-14 and are linked inline, per the rule
in `../AGENTS.MD`. Versions/tooling below must be re-checked at
implementation time (runner images and action majors move monthly).

## Question

`example_workflows/build-godot-checkers-android.yml` (an identical copy
is active at `.github/workflows/build-godot-checkers-android.yml` —
identical at the time of writing, and **not** modified here) builds the
debug `Checkers.apk` for `godot/checkers` by running
`godot/checkers/Dockerfile` from scratch on a GitHub-hosted runner. It
allows 120 minutes, versus 60 for the native (non-Docker) Android
example workflows, and its own header comment already names the cause:
"the image is built from scratch on every run … which is slower than
the native examples". What can be done to decrease that build time?

## Short answer

1. **Persist the Docker cache between runs (biggest win, smallest
   change).** Today every CI run is 100 % cold because the runner is
   ephemeral and the workflow passes no cache to `docker build`. The
   Dockerfile is already layered correctly for local caching (all
   toolchain layers come before `COPY` of the sources), so adding a
   BuildKit external cache (`type=gha`, or `type=registry` on GHCR)
   via `docker/setup-buildx-action` + `docker/build-push-action` (or
   `docker buildx build --cache-from/--cache-to`) makes warm runs skip
   the apt/Rust/Godot/Android-SDK layers entirely. This keeps the
   Dockerfile as the single source of truth — the property the current
   workflow was explicitly written to preserve.
2. **Add BuildKit cache mounts for Cargo/apt** so that a source-only
   change does not re-download every crate or recompile unchanged
   dependencies, and **stop compiling `cargo-ndk` from source** (use
   the prebuilt release binary upstream now publishes), and **extract
   only the Android Godot export templates** instead of all platforms
   (the native example already does this).
3. **Spike the native (non-Docker) route** already proven in this repo
   by `build-godot-openrouter-chat-android.yml`: the standard runner
   image preinstalls JDK 17, build-tools 35.0.1 and platform
   android-35, so a native workflow plus `Swatinem/rust-cache` may be
   faster still — at the cost of duplicating the pinned versions the
   Dockerfile currently owns. Timebox a comparison; do not maintain
   both routes long-term.
4. **Instrument first.** The whole Docker build is one workflow step,
   so there is currently no per-layer timing anywhere in the repo.
   Every percentage below is therefore qualitative ("skips this layer")
   until a baseline run with timestamps exists.

## What runs today, and where the time goes

The workflow (`example_workflows/build-godot-checkers-android.yml`)
does `actions/checkout@v4`, one `docker build` step, `docker run` to
extract the APK, and an artifact upload. **No caching of any kind is
configured** — no `actions/cache`, no `Swatinem/rust-cache`, no
BuildKit cache backend, no cache mounts (checked against the workflow,
the Dockerfile, and the sibling Android workflows). Inside
`godot/checkers/Dockerfile` the cold run pays, in order:

| Stage (Dockerfile lines) | What it does | Cold cost driver |
| --- | --- | --- |
| apt (96–107) | `apt-get install` Ubuntu 24.04 packages incl. headless OpenJDK 17, clang/libclang, X11/Wayland runtime libs, xvfb | Index + `.deb` downloads, every run |
| Rust (113–128) | rustup `stable`, `--profile minimal`, plus `aarch64-linux-android` target | Toolchain download, every run |
| Godot (139–158) | Editor zip **and the full export-templates `.tpz`**, unzipped and **all platforms copied** into place | Templates `.tpz` alone is **1,281,349,702 bytes** (measured 2026-12-14); editor zip 77,860,424 bytes |
| Android SDK (173–209) | Cmdline-tools zip (153,607,504 bytes), then `sdkmanager` installs platform-tools, build-tools 35.0.1, platform android-35, **NDK 27.2.12479018** (NDK r27 zips are ~664 MB compressed, several GB unpacked), keystore/editor-settings, and **`cargo install cargo-ndk --locked`** | Several hundred MB more downloads plus a full source compile of cargo-ndk and its dependencies, every run |
| Host build + import (253–264) | `cargo build` of `checkers_godot` for x86_64 Linux, then `xvfb-run godot --import` | Compiles the whole dependency graph (see below) a first time |
| Android build (273–285) | `cargo ndk -t arm64-v8a build` | Compiles the same graph **again** for aarch64 |
| Export (296–305) | `xvfb-run godot --export-debug Android build/Checkers.apk` | Re-scan of the project; comparatively cheap, but serial after everything else |

Key structural facts:

- **Local builds are already warm; CI builds never are.** All expensive
  toolchain layers precede the `COPY` layers (lines 96–209 before
  230–235), so a developer's Docker layer cache makes rebuilds cheap.
  On GitHub the builder is discarded after the job and nothing is
  passed `--cache-from`, so that ordering buys nothing in CI. This —
  not the layer ordering — is the main thing to fix.
- **Rust is compiled twice.** `checkers_godot/Cargo.lock` pins 303
  packages (284 unique names; 18 names appear in two/three versions,
  mostly upstream-inherent — windows-sys, syn 2/3, thiserror 1/2 — and
  the windows-only ones are not even compiled for these targets). The
  graph is dominated by `webrtc 0.21`, `reqwest`+`rustls`+`ring`,
  `tokio`, and the `godot` 0.2 API crates (`godot-codegen` etc.), via
  `checkers_network` → `chat_firebase` / `webrtc_firebase`. The host
  (x86_64) build exists only so the Godot editor can load the
  extension during `--import` (Dockerfile comment, lines 237–252);
  the Android build is the one that ships. Neither is redundant
  today, but the host build is a candidate for shrinking (see
  "Spike: slim/skip the host build" below).
- **The runner is small.** Standard `ubuntu-latest` runners are
  4 CPU / 16 GB RAM / **14 GB SSD** (GitHub's hosted-runner docs,
  fetched 2026-12-14). `build-scripts/README.MD` puts the equivalent
  full image at "over 10 GB with it [the Android SDK], dominated by
  the NDK and the Godot export templates" — before counting the two
  `target/` trees built inside it. Disk headroom on the runner should
  be verified (`df -h`) in the baseline run; extracting only the
  Android templates (instead of every platform's) directly relieves
  this.
- **Already-good choices not to redo:** `--no-install-recommends`,
  rustup `--profile minimal`, only the SDK packages Godot's export
  validates, repo-root `.dockerignore` excluding `target/`/`.godot/`
  from the context, debug (unoptimised) Cargo profile, and one ABI
  (`arm64-v8a`) only.

## Findings, ranked

### A. Persist caches across CI runs

#### A1. BuildKit external cache (recommended first step)

Use `docker/setup-buildx-action` and either
`docker/build-push-action` with `load: true` (the `docker run`
extraction step then works unchanged) or plain
`docker buildx build --cache-from … --cache-to … --load`. Illustrative
sketch (untested; pin current action majors at implementation time):

```yaml
- uses: docker/setup-buildx-action@v<current>
- run: |
    docker buildx build \
      --build-arg CARGO_PROFILE=debug \
      --cache-from type=gha,scope=godot-checkers-android-full \
      --cache-to   type=gha,mode=max,scope=godot-checkers-android-full \
      --load -f "$DOCKERFILE" -t "$IMAGE_NAME" .
```

- `type=gha` stores the cache in the repo's GitHub Actions cache: no
  extra registry, no publish credentials. Limits (GitHub dependency-
  caching docs, fetched 2026-12-14): **10 GB total per repository**
  (shared with every other workflow's caches; LRU eviction beyond
  that) and **entries not accessed for over 7 days are removed**. The
  toolchain layers alone are several GB compressed, so this workflow
  can thrash eviction against the other workflows, and because this
  workflow is manual-only, a cache that sits unused > 7 days expires
  before the next run. `mode=max` also exports intermediate-stage
  layers (want, if the Dockerfile is later split into stages).
- `type=registry` stores cache in a registry image (e.g. GHCR:
  `ghcr.io/<owner>/<repo>/…:cache`, pushed with `mode=max`). It does
  not expire after 7 days and is not bound by the 10 GB Actions-cache
  limit, at the cost of a publish job with `packages: write` and
  managing the cache image's size. For an infrequently-dispatched
  workflow this is likely the more durable option; for a workflow run
  daily, `type=gha` is simpler. Docker's own CI guidance is the same:
  external caches are "especially useful for CI/CD pipelines, where
  the builders are often ephemeral" —
  https://docs.docker.com/build/cache/optimize/
- Either way, **scope the cache per workflow/image** (`scope=…`) so
  parallel builds of other images don't overwrite it (Docker docs:
  https://docs.docker.com/build/cache/backends/gha/).

Expected effect: warm runs skip every layer before `COPY` (apt, Rust,
Godot, SDK/NDK, cargo-ndk) — i.e. all of the download/install cost in
the table above. Cold runs pay one cache save/restore of several GB
instead, which is fast datacenter-to-datacenter transfer compared
with re-downloading from Google/GitHub/apt mirrors.

#### A2. BuildKit cache mounts for Cargo and apt

Layer caching alone re-runs the two `cargo build` layers in full
whenever any copied source changes (everything after `COPY` is
invalidated). Cache mounts survive that for the parts that don't need
to be in the image layer — the Cargo registry/git checkouts and the
incremental `target/` trees, plus apt's lists/archives
(https://docs.docker.com/reference/dockerfile/ — `RUN --mount=type=cache`;
https://docs.docker.com/build/cache/optimize/ — apt mounts need
`sharing=locked`):

```dockerfile
# syntax=docker/dockerfile:1
RUN --mount=type=cache,target=/root/.cargo/registry \
    --mount=type=cache,target=/root/.cargo/git \
    --mount=type=cache,id=checkers-godot-target-host,sharing=locked,target=/workspace/rust/checkers/checkers_godot/target \
    cargo build --manifest-path rust/checkers/checkers_godot/Cargo.toml -p checkers_godot
```

Notes/cautions for the spike: give the host and Android targets
**separate mount ids** (different triples/profiles under different
paths); do not `rm -rf /var/lib/apt/lists/*` in the same step that
mounts it; and verify the chosen external backend actually exports
cache mounts (this behaviour has varied across BuildKit/backend
combinations — if mounts are not exported to `type=gha`/`registry`,
fall back to bind-mounting a runner-cache directory into the build
with `actions/cache` on the host, or accept layer-cache-only).
Combined with A1, a source-only change then recompiles only the
changed workspace crates and their dependents, instead of
re-fetching 303 crates and rebuilding `webrtc`/`godot-codegen` from
scratch for both targets.

#### A3. Prebuilt toolchain image on GHCR (alternative/complement to A1)

Split the Dockerfile at the `COPY` line into a published "toolchain"
image (everything through line ~220: apt, Rust, Godot + templates,
SDK/NDK, cargo-ndk, keystore — but no sources) tagged by a content
hash of the pinned versions (Godot version, NDK, build-tools,
platform, Ubuntu), and make the checkers Dockerfile start
`FROM ghcr.io/<owner>/…/godot-checkers-toolchain:<hash>`. CI then
pulls instead of rebuilding the toolchain; the image is rebuilt only
when a pin changes. Trade-offs: a pull still transfers several GB
(compressed), a publish workflow with `packages: write` must be
maintained, and the tag must be derived from the pins or the image
silently goes stale (derive it from a hash of the relevant Dockerfile
section / args, and fail loudly if the pull misses — never silently
build a different toolchain). A1's registry cache achieves much of
the same without a second image to version; choose one, not both.

### B. Shrink the cold build (helps even with no cache)

- **Prebuilt `cargo-ndk` binary.** Upstream publishes release tarballs
  for `x86_64-unknown-linux-gnu`/`-musl` (verified against the latest
  release assets, v4.1.2, fetched 2026-12-14:
  https://github.com/bbqsrc/cargo-ndk/releases). Downloading the
  tarball (pinned version + sha256) replaces `cargo install
  cargo-ndk --locked` (Dockerfile line 187), which compiles
  cargo-ndk and its dependency tree from source on every cold build.
  Same trick applies to the native route. (`cargo-binstall` is the
  alternative mechanism; a pinned tarball is simpler here.)
- **Android-only export templates.** The Dockerfile unzips the whole
  1.28 GB `.tpz` and copies every platform in (lines 153–154). The
  native example already extracts just `templates/android_*.apk` and
  `version.txt` (`build-godot-openrouter-chat-android.yml`, "Install
  Godot editor and export templates"). The download is unavoidable
  (the `.tpz` is monolithic) but unzip/copy time and several GB of
  disk on a 14 GB runner are saved. The editor zip (78 MB) is already
  minimal.
- **Keep `dl.google.com` downloads out of the critical path where
  A1/A2 don't apply** — there is no smaller `sdkmanager` package set:
  platform-tools, the exact build-tools/platform, and the NDK are
  what Godot's export validates (see `ANDROID_BUILD_ERRORS.MD` via the
  sibling workflows). Don't add emulator/CMake/etc.

### C. Spike: native (non-Docker) workflow, as in the sibling examples

`example_workflows/build-godot-openrouter-chat-android.yml` (and the
active `.github/workflows/` copy) already builds an equivalent
Godot+Android APK natively: official Godot editor + Android-only
templates, `actions/setup-java`, `dtolnay/rust-toolchain`,
`android-actions/setup-android` + pinned `sdkmanager` packages,
`cargo install cargo-ndk`, host build + import, `cargo ndk` build,
headless export — with a 60-minute timeout. A checkers version would
additionally use:

- **`Swatinem/rust-cache`** (https://github.com/Swatinem/rust-cache):
  caches the Cargo registry and each workspace's `target/` (here
  `rust/checkers/checkers_godot -> target`, a standalone-workspace
  cdylib crate), keyed by rustc version plus a hash of all
  `Cargo.toml`/`Cargo.lock` files, with junk-cleaning so caches stay
  small. Use a `shared-key` if host and Android builds are ever split
  into jobs, so both share the downloaded registry. This is the
  native analogue of A2 and is the main warm-run win.
- **Runner-preinstalled Android SDK/Java.** The current standard
  `ubuntu-24.04` runner image already includes JDK 17 as the default
  `JAVA_HOME`, Android SDK build-tools **35.0.1**, platform
  **android-35**, platform-tools and cmdline-tools 12.0 (runner-images
  Ubuntu 24.04 readme, fetched 2026-12-14:
  https://raw.githubusercontent.com/actions/runner-images/main/images/ubuntu/Ubuntu2404-Readme.md).
  Only the NDK differs: the image's default is 27.3.13750724, not the
  pinned 27.2.12479018. Accepting 27.3 (same NDK major) would skip the
  ~664 MB NDK download entirely; insisting on 27.2 means an
  `sdkmanager` install (as the sibling workflow already does) or an
  `actions/cache` of the SDK directory keyed by NDK version. Runner
  images roll monthly — verify these contents again at spike time,
  and pin the `ubuntu-24.04` label rather than floating `ubuntu-latest`
  if reproducibility matters more than freshness.
- **`actions/cache` for the Godot downloads** (editor zip + templates
  dir, keyed by `GODOT_VERSION`) — the templates are the single
  largest download in either route.
- **Import under Xvfb, tested, not assumed.** The checkers Dockerfile
  runs `--import` under `xvfb-run` because the bare-container
  `--headless` import aborts for this project (documented in
  `build-scripts/README.MD` "Container gotchas"); the openrouter-chat
  project imports headless on the runner fine. The spike must check
  which works for `godot/checkers` on the runner (and whether `xvfb`
  is present or needs installing) before assuming the sibling's
  `--headless` step carries over.

Trade-off (already recognised in the current workflow's header): the
Docker route keeps **one** pinned definition of the toolchain that
local and CI builds share. The native route duplicates those pins a
fourth time (`godot/checkers/Dockerfile` already asks its versions to
be kept in sync with `build-scripts/Dockerfile` and the two sibling
workflows), can drift from local Docker builds, and loses the
"only Docker required" property. Adopt it only if the spike shows a
material warm-run win; if adopted, delete/retire the Docker workflow
rather than keeping both.

### D. Parallelism and bigger machines (only if A–C are not enough)

- **Split independent jobs.** Host-build+import and the Android
  cross-compile do not depend on each other; only the export needs
  both (the imported `.godot/` project and the aarch64 `.so`). Two
  parallel jobs could hide the shorter leg, but each pays its own
  runner setup and cache restore (several GB), and the export job
  must download the other's artifacts. Worth measuring only after
  A1/A2, and only if neither leg dominates.
- **Larger runners.** GitHub's larger x64 Ubuntu runners offer
  4-core/150 GB-disk, 8-core/32 GB, 16-core/64 GB, etc.
  (https://docs.github.com/en/actions/reference/runners/larger-runners).
  Cargo compilation is the most CPU-bound part and scales with cores;
  downloads and the Godot export mostly don't. Larger runners are
  billed per minute at a higher rate (standard runners are free for
  public repos), so this trades wall-clock for cost — reasonable for
  an occasional manual dispatch if the wait is the pain point, and
  the 4-core/150 GB variant specifically addresses any proven disk
  pressure (see "runner is small" above) without more CPU.
  **ARM runners (`ubuntu-24.04-arm`) are *not* recommended here**: the
  workflow is x86_64-centric (Godot editor download, Docker image),
  and running an amd64 image under emulation would likely be slower;
  listed only for completeness.
- **Self-hosted runner with a persistent Docker cache** would be the
  warmest option (no cache transfer at all) but adds a machine to
  secure and maintain for a manual-only workflow; only sensible if
  builds become frequent. (The workflow is `workflow_dispatch`-only
  with no PR trigger, which limits — but does not remove — the usual
  self-hosted-runner exposure. Never pass `GITHUB_TOKEN` or cache
  credentials into `docker build` as build args in any variant.)

### E. Compile-time tweaks (measure each; do not stack blind)

All are Cargo-profile/env knobs for the *debug* builds this workflow
makes (https://doc.rust-lang.org/cargo/reference/profiles.html):

- `CARGO_INCREMENTAL=0` — incremental artefacts are large and are
  never reused on a fresh runner; disabling them typically speeds CI
  builds and shrinks caches. Verify the debug APK still runs.
- `CARGO_PROFILE_DEV_DEBUG=0` (or `1`) — full debuginfo in every crate
  (incl. the `godot` API bindings) costs compile/link time and disk;
  this CI APK is for testing, not crash-symbolication. Trade-off:
  poorer backtraces if the CI APK is debugged.
- Leave `codegen-units` alone initially (the dev default already
  parallelises heavily); try raising it only with before/after
  numbers.
- **sccache** (prebuilt binary, `RUSTC_WRAPPER=sccache`,
  https://github.com/mozilla/sccache) caches per-crate compilation
  results across runs/machines and shares naturally between the host
  and Android builds' *unchanged* crates. It fits the native route
  well (`mozilla-actions/sccache-action` uses the GitHub cache with
  almost no config). Inside Docker it needs the prebuilt binary plus
  a cache directory exported between runs (see the A2 caveat) and
  must never be wired to the Actions cache from inside an untrusted
  `docker build` step. Treat as an alternative to, not an addition
  to, rust-cache/layer tweaks; pick by measured hit rate.
- A host-side linker such as `mold` could shave the two final cdylib
  links, but there is only one link per build and the Android link
  already goes through the NDK's clang/lld — low priority.

### F. Spike: slim or skip the host (x86_64) build

Roughly half the Rust compile time is the host build, which exists
only to satisfy the editor's `--import` scan (the shipped library is
the Android one; the host `.so` is overwritten/discarded). Two
variants, in increasing invasiveness — both need a throwaway spike
with clear pass criteria (import exits 0, `.godot/` import artefacts
complete, export exits 0, `unzip -l` on the APK shows the aarch64
`libcheckers_godot.so`, APK installs/runs):

1. **Skip it:** build Android first, then run `--import`/export with
   the Linux library absent (the export already tolerates the editor
   failing to dlopen the aarch64 library — Dockerfile lines 242–245).
   Risk: `godot/checkers/main.tscn` instantiates a `CheckersCore`
   node whose type only exists once the extension loads; the import
   may error, drop the node, or produce an incomplete script-class
   cache. `main.gd` reaches the core dynamically (`$CheckersCore as
   Node`, `ClassDB.class_exists` check), which is encouraging but not
   proof.
2. **Feature-gate the host build:** make `checkers_network` an
   optional dependency of `checkers_godot` (default feature on, so
   local/Android builds are unchanged) and build the host library
   with `--no-default-features` purely for the import scan. That
   drops webrtc/reqwest/tokio from the host compile while still
   registering the `CheckersCore` class. Risk: GDScript in
   `scenes/online_popup.gd` calls core auth/host/join methods — if
   those `#[func]`s are cfg-gated out of the import-scan build, any
   compile-time checking against them changes; the dynamic-call style
   should survive, but this must be verified, and the extra feature
   is permanent maintenance surface.

Only pursue F if A–C still leave the build too slow; its risk/complexity
buys the largest single compile-time saving but touches crate structure.

### G. Checked and set aside

- **Duplicate dependencies:** the 303-package lock already reflects the
  shared-workspace dedup work in `docs/REDUCE_DUPLICATE_DEPS.MD`; the
  18 duplicated names are upstream-inherent (e.g. syn 2/3 via
  webrtc/quinn trees) and mostly tiny or target-excluded. Not a
  build-time lever worth chasing before A–C.
- **Build context size:** `.dockerignore` already excludes `.git`,
  `**/target`, `**/.godot`. Not a factor.
- **Multi-stage parallelism:** splitting the toolchain into
  independent stages (apt / Rust / Godot / Android SDK) lets BuildKit
  schedule dependency-free stages concurrently and cache/publish each
  stage separately. This is a natural companion to A1/A3 (per-stage
  cache), but on a 4-core runner the parallelism win is bounded by
  CPU and by `sdkmanager` needing the JDK stage; verify with
  `--progress=plain` timings rather than assuming.

## Recommendation (phased)

0. **Measure (do this first, ~one manual run).** Re-run the workflow
   once with BuildKit plain-progress timestamps (or
   `docker/build-push-action`'s buildkit step output) and `df -h`
   before/after, and record per-layer durations and sizes. There is
   currently no baseline in the repo — the 120-minute timeout is the
   only datum — and phases 1–3 below should be judged against it.
   Success criteria exist in "Measurement plan" below.
1. **Keep Docker; add persistence + shrink the cold path.** Buildx
   external cache (A1 — `type=registry` if the >7-day/manual-dispatch
   expiry or the 10 GB limit bites, else `type=gha`), cache mounts
   for Cargo/apt (A2), prebuilt cargo-ndk tarball and Android-only
   templates (B). No version pins move; the Dockerfile stays the
   single source of truth. This is the recommended end state unless
   step 2 proves dramatically better.
2. **Timeboxed native spike (C).** Build the checkers variant of the
   openrouter-chat native workflow on a branch, with rust-cache,
   templates cache, and a decision on NDK 27.3-preinstalled vs
   27.2-pinned; verify Xvfb-vs-headless import for this project.
   Compare **warm** wall-clock times (same commit, second run) of
   cached-Docker vs native. Adopt the native route only if it is
   materially faster *and* the import/export/APK checks pass; delete
   the losing workflow instead of maintaining both (the version-sync
   burden is already documented in the Dockerfile header).
3. **Only if still too slow:** parallel split jobs, larger runner
   (D, in that order), then the slim/skip-host spike (F). Treat E's
   knobs as measured micro-optimisations to fold into whichever route
   wins, one at a time.

Frequency caveat that decides A1's backend: this workflow is
`workflow_dispatch`-only. If it is run less often than weekly,
`type=gha` caches will likely have expired (7-day rule) before each
run — prefer `type=registry`/GHCR (no such expiry) or accept cold
builds and skip straight to step 2's comparison on cold numbers.

## Measurement plan (for whichever phase is implemented)

- Same commit for before/after; report **cold** (caches cleared) and
  **warm** (immediately repeated) wall-clock separately, plus
  per-layer/per-step times from BuildKit plain progress.
- Record: image size, cache size saved/restored, `df -h` on the
  runner before/after (14 GB disk — see above), and APK size.
- Correctness checks that the APK is unchanged in kind: export exits
  0, `unzip -l Checkers.apk` contains the aarch64
  `libcheckers_godot.so`, and the APK installs (`adb install`) —
  the same checks the current Dockerfile performs inline
  (`test -f`, `ls -lh`) plus the library listing.
- Cache hygiene: one cache scope per workflow, `mode=max` only while
  stages are split / mounts must persist; watch repo-wide cache usage
  against the 10 GB limit if `type=gha` is chosen.

## Open questions to answer during implementation, not here

- What is the actual cold baseline (minutes per layer) on a current
  runner? (No run data was accessible while writing this; the
  research environment had no `GH_TOKEN`.)
- Does the chosen cache backend export BuildKit cache mounts (A2),
  and if not, is the host bind-mount fallback acceptable?
- Disk headroom: does the >10 GB image plus two `target/` trees fit
  comfortably in the runner's 14 GB, or is the 4-core/150 GB larger
  runner (or Android-only templates) needed first?
- Native route only: does `--headless --import` work for
  `godot/checkers` on the runner, is `xvfb-run` available, and is
  NDK 27.3 acceptable in place of the pinned 27.2.12479018?
- GHCR: current storage/egress billing and retention for cache
  images if `type=registry` is chosen; larger-runner per-minute
  pricing for this account type.

## References

- Docker: optimising/cache behaviour in CI —
  https://docs.docker.com/build/cache/optimize/
- Docker: `RUN --mount=type=cache` (Dockerfile reference) —
  https://docs.docker.com/reference/dockerfile/
- Docker: GitHub Actions cache backend —
  https://docs.docker.com/build/cache/backends/gha/
- Docker: registry cache backend —
  https://docs.docker.com/build/cache/backends/registry/
- `docker/build-push-action` (cache-from/to, `load`) —
  https://github.com/docker/build-push-action
- GitHub: dependency caching limits (10 GB/repo, 7-day eviction) —
  https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching
- GitHub: hosted runner specifications (4 CPU / 16 GB / 14 GB) —
  https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- GitHub: larger runners (8/16-core, disk variants) —
  https://docs.github.com/en/actions/reference/runners/larger-runners
- GitHub runner images, Ubuntu 24.04 (preinstalled JDK 17 default,
  build-tools 35.0.1, android-35, NDK 27.3 default) —
  https://raw.githubusercontent.com/actions/runner-images/main/images/ubuntu/Ubuntu2404-Readme.md
- `Swatinem/rust-cache` —
  https://github.com/Swatinem/rust-cache
- `mozilla-actions/sccache-action` / sccache —
  https://github.com/mozilla-actions/sccache-action /
  https://github.com/mozilla/sccache
- `cargo-ndk` releases (prebuilt linux binaries) —
  https://github.com/bbqsrc/cargo-ndk/releases
- `android-actions/setup-android` —
  https://github.com/android-actions/setup-android
- Cargo profiles (`incremental`, `debug`, `codegen-units`) —
  https://doc.rust-lang.org/cargo/reference/profiles.html
- Godot: exporting for Android (JDK 17, templates, export flags) —
  https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html
- In this repo: `example_workflows/build-godot-checkers-android.yml`,
  `godot/checkers/Dockerfile`, `build-scripts/Dockerfile`,
  `build-scripts/README.MD` (image size, container gotchas),
  `example_workflows/build-godot-openrouter-chat-android.yml`
  (native route, Android-only templates), `docs/REDUCE_DUPLICATE_DEPS.MD`
  (shared-workspace dependency dedup)
