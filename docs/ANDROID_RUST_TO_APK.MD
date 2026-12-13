# Rust to Android APK: alternatives to the Godot-extension route

Status: **research only** — findings and a recommended spike; no code in
this repository is changed by this document. Web sources were fetched
on 2026-12-13 and are linked inline, per the rule in `../AGENTS.MD`.
Versions/tooling below must be re-checked at implementation time.

## Question

The current way to ship a board/card game on Android here is: expose the
Rust logic as a Godot 4 extension (a `cdylib` crate using the `godot`
crate), build a Godot project around it (scenes/GDScript), cross-compile
the `.so` for Android, and have the Godot editor export an APK. Is there
a shorter path from Rust to an APK, and what are the alternatives?

The games in scope are turn-based and mostly static on screen —
Klondike/Pyramid/Golf/TriPeaks solitaire (`SOLITAIRE.MD`), chess,
checkers, mancala, etc. Their Rust cores are display-independent and,
for the workspace games, dependency-free (e.g.
`../rust/klondike/core/Cargo.toml` has no `[dependencies]`; see the crate
docs in `../rust/klondike/core/src/lib.rs`). Every alternative below
reuses those cores unchanged; what differs is the *front end* and the
*packager*.

## Short answer

- **Shortest build pipeline to an installable (sideload) APK:** one
  Rust crate packaged directly — a `cdylib` app crate for Android plus
  [`cargo-apk`](https://github.com/rust-mobile/cargo-apk). No Godot
  editor/templates, no JDK/Gradle, no Kotlin, no Node: Rust + Android
  NDK + SDK build-tools only, and the app's Android configuration
  (package name, SDK levels, signing) lives in the same `Cargo.toml`.
  Within that route, **Macroquad** needs the least new front-end code
  (built-in 2D drawing, text, touch and immediate-mode UI), while
  **winit + wgpu** needs the least new *concepts* but means writing the
  renderer yourself.
- **Shortest path to a playable card game, in this repository's terms:**
  probably Macroquad *if* its packaging tool still works (see the
  staleness warning below), otherwise Kotlin + Jetpack Compose over the
  Rust core via JNI/UniFFI — a turn-based board needs no game loop or
  renderer at all, just widgets that redraw from core state.
- **Shortest path to Google Play:** a Gradle project (Kotlin/Compose,
  Bevy's mobile example, or Tauri), because new Play apps must publish
  as Android App Bundles (AAB) — see
  [Google's app-bundle documentation](https://developer.android.com/guide/app-bundle)
  ("From August 2021, new apps are required to publish with the Android
  App Bundle on Google Play"). `cargo-apk` produces APKs; Godot's own
  docs likewise state that exporting an AAB requires a Gradle build
  ([Exporting for Android](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html)).
  Decide the distribution target *before* investing in the packager.

## The current Godot-extension route, honestly assessed

What it costs per game (all already proven in this repo, e.g.
`godot_othello`, `godot_openrouter_chat`):

1. A per-game `*_godot` `cdylib` crate wrapping the core
   (`../rust/example_godot_extension/README.MD` is the template).
2. Cross-compiling that crate for Android with `cargo-ndk`
   (`../rust/example_godot_extension/Dockerfile.android`).
3. Staging the `.so` at the android paths the `.gdextension` file
   declares, per ABI/profile.
4. A whole Godot project (scenes, GDScript, icons, export presets),
   built first for the host so the editor can open it at all.
5. The Godot editor + export templates + JDK 17 + Android SDK to
   export the APK (`../build-scripts/README.MD`, "Export the Android
   APK"; the full Docker image is ~10 GB with the SDK).

In return you get Godot's scene editor, input/touch handling, audio,
animation and cross-platform export for free, and one project that
runs on desktop and Android. AAB export, however, is an extra Gradle
step, and the two-toolchain (Cargo + Godot) build is the thing being
questioned.

## Alternatives

### A. Pure-Rust native app: winit + wgpu, packaged by `cargo-apk`

- **Shape:** one app crate next to the existing `core/` crate. The
  library target must be a `cdylib`; Android configuration goes in
  `[package.metadata.android]` in the same `Cargo.toml` (package id,
  `build_targets`, `resources`/`assets` folders, `min_sdk_version` /
  `target_sdk_version` — `cargo-apk` defaults to min 23, target 36 or
  lower depending on the installed NDK — and optional signing
  keystores). Build/run with `cargo apk build` / `cargo apk run`
  (the latter installs via `adb`). See the
  [`cargo-apk` README](https://github.com/rust-mobile/cargo-apk).
- **Front end:** [`winit`](https://docs.rs/winit/latest/winit/)
  provides the window/event loop on Android via `android-activity`
  and exposes a raw window handle; `wgpu` (or OpenGL) renders into it.
  Winit deliberately does no drawing itself.
- **New code:** the most of any option — surface/lifecycle handling,
  a 2D renderer (batched quads, text glyphs), touch hit-testing, asset
  loading from the APK. The existing ggez `app/` crates do not port:
  they are written against ggez's API (see option F).
- **Toolchain:** Rust, NDK, SDK build-tools. No JDK, no Gradle.
- **Open spike question:** history — `cargo-apk` describes itself as
  ideal for apps providing a `NativeActivity` via the `ndk` crate,
  while modern winit/Bevy setups use `GameActivity` (option C). Which
  activity type `cargo-apk` generates today, and whether winit is
  happy with it, must be verified in the spike; do not assume it.

### B. Pure-Rust game framework: Macroquad (+ its APK tool)

- **Shape:** the same single-crate idea as A, but
  [Macroquad](https://github.com/not-fl3/macroquad) supplies what wgpu
  doesn't: immediate-mode 2D drawing (`draw_texture`, shapes, text),
  touch/mouse input and a small immediate-mode UI, with the same code
  on desktop, WASM and Android. Its README
  advertises "single command deploy for both WASM and Android".
- **New code:** a card/board screen is a few hundred lines of draw
  calls plus hit-rectangles fed by touch points — conceptually a port
  of the layout/hit-test logic in e.g. `../rust/klondike/app/`, not of
  its ggez rendering code. Same code also runs on the desktop, which
  neither Godot nor Compose gives you for free.
- **Staleness warning (the catch):** Macroquad's Android packager,
  [`cargo-quad-apk`](https://crates.io/crates/cargo-quad-apk), was last
  published as 0.1.4 on 2022-07-04. It may well need fixes for current
  NDKs/SDKs/target-SDK rules. Treat "shortest" as unproven until a
  hello-card APK actually builds and installs — which is exactly what
  the spike below tests, timeboxed. If it stalls, the fallback is to
  package the same Macroquad/miniquad `cdylib` via option A's
  `cargo-apk` or option C/D's Gradle project; that combination also
  needs spiking, not assuming.

### C. Bevy (Rust engine) with its Gradle/GameActivity mobile example

- **Shape:** Bevy itself is winit+wgpu plus ECS, rendering, UI, audio
  and assets. Upstream's mobile example
  ([`examples/mobile`](https://github.com/bevyengine/bevy/tree/main/examples/mobile))
  is a `cdylib`+`lib` crate with the `android-game-activity` Bevy
  feature and a `#[bevy_main]` entry point that "generates the
  required boilerplate for Android", plus a small Gradle Android
  project (`namespace`/`applicationId`, `abiFilters` for
  `arm64-v8a`/`armeabi-v7a`/`x86_64`, and an `androidx.games`
  GameActivity dependency) in
  [`android/app/build.gradle.kts`](https://github.com/bevyengine/bevy/blob/main/examples/mobile/android/app/build.gradle.kts).
- **New code:** re-express the game in Bevy ECS/UI. Nothing from the
  existing ggez apps carries over except the core logic, and Bevy is
  the heaviest dependency of any option here.
- **Toolchain:** Rust + NDK + JDK/Gradle/SDK (for the Gradle project),
  but the payoff is a first-class APK *and* AAB build and an upstream
  maintained mobile path. Justifiable if a future game needs Bevy
  features; likely overkill for static card layouts.

### D. Native Android UI (Kotlin + Jetpack Compose) over the Rust core via JNI/UniFFI

- **Shape:** a Gradle Android app whose screen is written in
  Jetpack Compose; the Rust core is compiled to per-ABI `.so` files
  with `cargo-ndk` — a step this repo already does in Docker for the
  GDExtension `.so`s (`../rust/example_godot_extension/Dockerfile.android`)
  — and loaded as a JNI library. The bridge is a small facade over the
  core (`new_game`/`apply_move`/`undo`/status-and-piles snapshot), either
  hand-written with the `jni` crate or generated as Kotlin bindings by
  Mozilla's [UniFFI](https://mozilla.github.io/uniffi-rs/latest/), whose
  user guide documents Kotlin bindings and Gradle integration.
- **Build:** `./gradlew assembleDebug` for an APK,
  `./gradlew bundleRelease` for a Play-ready AAB — the platform-native
  path, with standard signing config.
- **New code:** one Compose screen per game, but no renderer, no event
  loop and no lifecycle glue beyond Android's own; Compose state
  redraws when the Rust state changes. Card/pile components can be
  shared across the solitaire family, so games 2..n get cheaper —
  the same "one shell, many cores" economics the Godot route was
  going for, minus Godot and GDScript.
- **Costs/risks:** Kotlin/Gradle/JDK/SDK toolchain to learn and pin;
  you lose Godot's editor and its desktop export (the existing ggez
  desktop apps remain the desktop front ends, sharing the same cores);
  FFI state must be serialisable/safely droppable since Android can
  kill and recreate the process.

### E. Tauri v2 mobile (Rust backend + HTML/CSS/JS webview front end)

- **Shape:** a Tauri app: Rust in `src-tauri/` (with a
  `#[cfg_attr(mobile, tauri::mobile_entry_point)]` library entry
  point) exposing core operations as commands, and an HTML/CSS/JS
  front end ([project structure](https://v2.tauri.app/start/project-structure/)).
  `tauri android init` scaffolds the Android project and
  `tauri android build` "generate[s] APKs and AABs"
  ([CLI reference](https://v2.tauri.app/reference/cli/)).
- **New code:** card UI in HTML/CSS (arguably the fastest UI
  development of any option here if JS is welcome), but a whole new
  JS/TS front end + Node toolchain, and the Rust core must be reshaped
  into Tauri commands/state. For turn-based boards a webview is
  plenty fast; it is still a heavier runtime than D for those games.

### F. Reusing the existing ggez apps on Android — investigated, not a plan

Every workspace game's desktop front end is a ggez app
(`rust/<game>/app`, ggez 0.10). ggez is built on winit + wgpu and is
pure Rust, but its own README lists supported platforms as
"Fully supported: Windows, Linux, MacOS" and Android only as "Not
officially supported but might work anyway"; its
[platform-building guide](https://github.com/ggez/ggez/blob/master/docs/BuildingForEveryPlatform.md)
says outright "Android: Not officially supported yet" (upstream issue
#70), suggesting `good-web-game` instead. So `cargo apk`-ing an
existing `*_app` binary is an *unofficial spike*, not a supported
path — audio (rodio), font and filesystem behaviour on Android are
all unproven. Worth a timeboxed try only because it would be the
absolute shortest path if it works; do not schedule around it.

### Considered and set aside

Frameworks that still need a Gradle/JDK/SDK build *plus* an FFI layer
to Rust (Flutter with a Rust bridge, React Native, Dioxus mobile)
add a second UI language and runtime without removing any step above,
so they are longer than A–E for these games. They become relevant
only if a target game specifically needs those ecosystems, which
turn-based board/card games do not.

## Comparison

| Route | New UI code per game | Languages/toolchains | APK | AAB (Play) | Main risk |
| --- | --- | --- | --- | --- | --- |
| Current: Godot + GDExtension | GDScript scenes + extension crate | Rust, Godot, JDK, SDK | Yes (editor export) | Needs Gradle build | Two toolchains; per-game staging of `.so` |
| A. winit + wgpu + `cargo-apk` | Full renderer + input + text | Rust, NDK, build-tools | Yes | No (APK only) | Most new code; activity-type compatibility (spike) |
| B. Macroquad + `cargo-quad-apk` | Draw calls + hit-rects + touch | Rust, NDK, build-tools | Yes | No (APK only) | Packager last released 2022 (spike) |
| C. Bevy + Gradle example | ECS/UI rewrite | Rust, NDK, JDK/Gradle, SDK | Yes | Yes (Gradle) | Heaviest rewrite/compile |
| D. Compose + JNI/UniFFI core | Compose screen (shareable) | Kotlin, Gradle, JDK, SDK, Rust/NDK | Yes | Yes (native) | Learn Kotlin/Gradle; FFI state handling |
| E. Tauri mobile | HTML/CSS/JS + Rust commands | JS/Node, Rust, JDK/Gradle, SDK | Yes | Yes | New JS front end + webview runtime |
| F. Existing ggez app on Android | ~None, if it worked | Rust, NDK, build-tools | Maybe | No | Explicitly unsupported upstream |

## Recommendation

1. **For the next sideloadable Android build, spike B then A** (in
   that order, timeboxed): both keep everything in Rust with the
   shortest possible toolchain, and B needs the least new code —
   *if* `cargo-quad-apk` still produces an installable APK. A is the
   fallback that swaps Macroquad's drawing for a hand-rolled
   winit+wgpu renderer over the same core.
2. **For anything destined for Google Play, go straight to D**
   (Kotlin/Compose + UniFFI or JNI over the core): it is the only
   option that is simultaneously AAB-native, has no renderer/game-loop
   to write for turn-based games, and shares one shell across all the
   board/card cores. E is the substitute if HTML/CSS is preferred
   over Compose; C only if a game grows into Bevy territory.
3. **Keep the Godot route where it already works** (e.g. projects
   that want Godot scenes/animation or one project for desktop +
   Android) — this research changes the default for *new* games, it
   does not invalidate the existing extensions. See also
   `ANDROID_SECURE_PASSWORD_STORAGE_PLAN.MD` for why the Godot
   extension still makes sense for Android platform services.

### Suggested spike (Klondike first: dependency-free core, existing
ggez layout/hit-test logic to crib concepts from)

1. **Packaging proof (half a day max each):** B — a Macroquad screen
   that draws the Klondike stock/tableau rectangles and card labels
   from `klondike_core`, packaged with `cargo-quad-apk`; A — a
   winit+wgpu clear-colour/touch-log app packaged with `cargo-apk`.
   Success = release APK installs and launches on an `arm64-v8a`
   device (and an `x86_64` emulator), survives background/resume.
2. **Playability proof:** port the tap/drag hit-testing from
   `../rust/klondike/app/src/layout.rs` (concepts, not ggez code) so
   tapping the stock draws and tapping a pile top selects/moves —
   i.e. one full deal playable, sound optional.
3. **Decision gate:** if Play distribution is wanted and neither
   pure-Rust route yields an AAB workflow you trust, stop and spike
   D's UniFFI facade (`new_game` → piles snapshot → `apply_move`) in a
   one-screen Compose app before porting more games.
4. Whatever wins, pin the versions the repo already pins elsewhere
   (NDK `27.2.12479018`, build-tools `35.0.1`, platform `android-35`
   in `../build-scripts/Dockerfile`) rather than introducing new ones.

### Open questions to answer in the spike, not here

- Does `cargo-apk`'s generated manifest activity match what current
  winit expects (`NativeActivity` vs `GameActivity`)?
- Does `cargo-quad-apk` 0.1.4 (2022) survive a current SDK/NDK, or
  does it need patching/forking?
- Audio: is there a proven Android path for `soundboard`/rodio, or
  does Android silence the games' sound effects initially?
- Assets: ggez loads card SVGs from a folder; Android apps load from
  APK assets — plan on PNG textures generated by the existing
  `klondike/update_cards` tooling.
- Process death: Android may kill the app under memory pressure;
  front ends must be able to save/restore core state (all options).

## References

- cargo-apk (rust-mobile): https://github.com/rust-mobile/cargo-apk
- winit: https://docs.rs/winit/latest/winit/
- Macroquad: https://github.com/not-fl3/macroquad
- cargo-quad-apk: https://github.com/not-fl3/cargo-apk /
  https://crates.io/crates/cargo-quad-apk
- Bevy mobile example: https://github.com/bevyengine/bevy/tree/main/examples/mobile
- UniFFI user guide: https://mozilla.github.io/uniffi-rs/latest/
- Tauri CLI (Android commands): https://v2.tauri.app/reference/cli/
- Tauri project structure: https://v2.tauri.app/start/project-structure/
- ggez supported platforms & Android note:
  https://github.com/ggez/ggez/blob/master/README.md /
  https://github.com/ggez/ggez/blob/master/docs/BuildingForEveryPlatform.md
- Godot: exporting for Android (incl. AAB-via-Gradle):
  https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html
- Android App Bundles (Play requirement):
  https://developer.android.com/guide/app-bundle
