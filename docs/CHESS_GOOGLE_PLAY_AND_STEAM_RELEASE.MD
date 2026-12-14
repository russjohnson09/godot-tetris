# Releasing a free, ad-free chess game on Google Play and Steam

Status: **research / release plan only** — no code, store accounts or
assets are created by this document. It outlines the steps from the
current state of this repository to a first public release of a
local-only chess game (human vs AI, plus local two-player) on both
stores, assuming this is the developer's very first app on each.
Official store documentation was fetched on 2026-12-13 and is linked
inline, per the rule in `../AGENTS.MD`. Fees, deadlines and asset
specifications change (Google's target-API deadline moves every
August) — re-check every linked page at submission time.

## Question

"I'd like to release a free-to-play and ad-free chess game on Google
Play and Steam. I am already using Rust as the core game logic and a
Rust Godot extension allowing its use in a Godot project. I'm not
planning to break any new ground — just a well-polished chess
implementation that is free, as an alternative to the free-with-ads
versions. Outline the steps required, assuming this is my very first
app on both Steam and Google Play. This will be a local-only game
with an AI opponent, but I would like to allow for online play in
the future."

## Short answer

- **One game, two exports.** Keep the existing architecture: the
  display-independent `chess_core` crate (`../rust/chess/core/`,
  dependency-free, full rules + negamax AI), wrapped by a small
  Rust GDExtension, presented by one Godot project. Export that
  project for Windows/Linux (Steam) and Android (Google Play). One
  front end to polish, two store submissions.
- **Out-of-pocket cost is small and mostly sunk:** **US$25 one-time**
  for a personal Google Play developer account, and **US$100 per
  app** for Steam Direct. Steam's fee is recoupable only after
  US$1,000 of adjusted gross revenue — a permanently free game
  never recoups it, so budget it as a sunk cost.
- **The long poles are waiting periods, not work:**
  - Steam: a 21-day wait after paying the app fee before the game
    can be released, a publicly visible *Coming Soon* page for at
    least two weeks, and a store-page review that typically takes
    3–5 business days.
  - Google Play: for new personal accounts, a closed test with at
    least 12 testers opted in continuously for 14 days before
    production access can even be applied for, then a production
    access review that usually takes seven days or less.
  Run both clocks in parallel and line testers up *before* you need
  them; a realistic elapsed time from "accounts created" to "live
  on both stores" is roughly **5–8 weeks** if the game is already
  polished, most of it waiting.
- **Start both developer accounts on day zero.** Identity
  verification, Steam's waiting period and Google's 14-day closed
  test can all run while the Godot front end is being finished.

## Where this repository actually is

Honest starting point, so the plan below is not built on a premise
that is only half true:

- **Done:** `chess_core` — complete legal move generation
  (castling, en passant, promotion choice, draw rules), undo, FEN
  export, and a configurable AI (`Difficulty` = depths 1–5), with
  tests in `../rust/chess/core/tests/game_tests.rs`. The ggez
  `chess_app` proves the core end-to-end (human/AI toggles per
  side, difficulty cycling, click-to-move, synthesized sounds).
- **Pattern proven, chess version not yet built:** the
  Rust-GDExtension recipe exists and works in this repo
  (`../rust/tetris/tetris_godot/`, `../rust/othello/othello_godot/`,
  and the minimal template in
  `../rust/example_godot_extension/`), but there is **no
  `chess_godot` crate and no Godot chess project yet**. The only
  chess-extension trace is a commented-out Android line in
  `../godot-tetris/TetrisGodot.gdextension`. Building that wrapper
  is step 2 below, not a given.
- **Known polish gaps in the existing front end** (from
  `../rust/chess/README.MD` and [FREE_SOUNDS_AND_IMAGES.MD](FREE_SOUNDS_AND_IMAGES.MD) §1.1):
  pieces are lettered discs (`P/N/B/R/Q/K`) — flagged there as
  P0, "the weakest-looking board in the repo"; promotions in the
  front end always auto-queen; difficulty is chosen by keyboard
  (`D`) or environment variable; there is no save/resume, no
  captured-pieces/material display, no move list, and no touch
  input tuning. All of these are front-end work; the core already
  supports undo, any promotion choice, human-vs-human, and FEN.

## Decisions to make before creating any account

These are cheap now and expensive or impossible to change later:

1. **Game name.** "Chess" alone is generic and unownable in search;
   pick a distinctive title (e.g. `Free Chess — No Ads`) with a
   subtitle that carries the differentiator. Avoid keyword
   stuffing in titles/descriptions — Google Play treats deceptive
   or spammy listings as a policy violation, and Steam reviewers
   reject store pages that misrepresent the product.
2. **Android package id** (e.g. `com.example.freechess`). It becomes
   permanent the moment the first AAB is uploaded and can never be
   changed for that listing. Decide it before the first Android
   export, not during it.
3. **Publisher identity: personal vs organisation, on both stores.**
   Google offers personal and organisation developer accounts,
   chosen at signup; an organisation identity needs supporting
   documentation (e.g. a D-U-N-S number) but presents a company
   name publicly. Steam onboarding similarly collects legal
   identity, tax and bank details. If this is one individual
   shipping a hobby/free game, a personal account on both is the
   simple path — but make that choice deliberately, because the
   public-facing developer name on both stores comes from here.
4. **Target audience (Google).** The Play Console asks who the app
   is for. A general-audience chess game is fine; deliberately
   *targeting children* pulls in the Families policy obligations.
   Declare the audience the game is actually designed for.
5. **Art direction for store branding.** The current icon is a
   Wikimedia photograph, "ChessSet.jpg" by Alan Light, CC BY-SA 3.0
   (see `../rust/chess/app/assets/ATTRIBUTION.MD`). Perfectly legal
   in-app with attribution, but store branding built on a
   ShareAlike photo is awkward to reuse and crop. Prefer original
   or clearly-licensed vector piece art for the icon/capsules
   (sources surveyed in
   [FREE_SOUNDS_AND_IMAGES.MD](FREE_SOUNDS_AND_IMAGES.MD) §1.1 —
   note the well-known cburnett set is GFDL/BSD, others CC-BY/SA;
   check the licence per file and keep an attribution page in the
   app either way). The synthesized move/capture sounds need no
   licensing at all.

## Step 1 — Create both developer accounts (day zero)

### Google Play Console

1. Create a Google Play developer account, accept the Developer
   Distribution Agreement, and pay the **US$25 one-time
   registration fee** ([Play Console Help: "Get started with
   Play Console"](https://support.google.com/googleplay/android-developer/answer/6112435)).
2. Choose the account type (see decision 3 above) and complete
   **identity verification**; new personal accounts also face
   device-verification requirements
   ([device verification requirements](https://support.google.com/googleplay/android-developer/answer/14316361)).
   Verification can take time — another reason to start now.
3. Note the consequence of a new *personal* account: the
   14-day/12-tester closed-testing requirement described under
   Step 5 applies to personal accounts created after
   2023-11-13 ([app testing requirements for new personal
   developer accounts](https://support.google.com/googleplay/android-developer/answer/14151465)).
   A future online-play version does not change this — testers are
   needed for the first production release, however simple.

### Steamworks

1. Sign up as a Steamworks developer, complete the digital
   paperwork (identity, plus bank and tax information — expect to
   complete it even though a US$0 game generates no payouts), and
   pay the **Steam Direct Fee of US$100 (or equivalent) per app**
   ([Steam Direct Fee](https://partner.steamgames.com/doc/gettingstarted/appfee),
   [Onboarding](https://partner.steamgames.com/doc/gettingstarted/onboarding)).
   The fee is non-refundable and is recouped only in payments made
   after the product reaches US$1,000 adjusted gross revenue — for
   a permanently free game, treat the US$100 as sunk.
2. Two clocks start with that payment: a **21-day waiting period**
   before the game can be released, during which Valve reviews the
   paperwork, and the requirement to run a publicly visible
   **Coming Soon page for at least two weeks** before release
   ([Onboarding](https://partner.steamgames.com/doc/gettingstarted/onboarding)).
   Both can overlap your development and testing time — that is
   the point of starting day zero.
3. Activate the app credit to create the Steam app, and complete
   the **Content Survey** (Steam's content/age-rating questionnaire;
   note Germany may additionally require a USK rating —
   [Content Survey](https://partner.steamgames.com/doc/gettingstarted/contentsurvey)).

## Step 2 — Build the Godot chess game (the actual product work)

New code, modelled on the extensions that already work in this
repo:

1. **`rust/chess/chess_godot`** — a `cdylib` crate depending on
   `chess_core` and `godot = "0.2"` (the version this repo's
   projects target; see `../rust/example_godot_extension/README.MD`
   "Adapting this example"). Expose only what the front end needs:
   new game / legal moves from a square / make move / undo / status
   / AI best move at a difficulty / FEN. Keep all rules in
   `chess_core`; the extension is a translator, not a second rules
   implementation.
2. **`godot_chess/`** — the Godot project (scenes + GDScript),
   following `godot_othello/`'s layout: a `.gdextension` file
   declaring per-platform library paths for Windows, Linux and
   Android (arm64 for devices, x86_64 for the emulator), built
   **before** opening the project in the editor — a missing library
   shows up as an invisible placeholder node, not a crash
   (`../rust/example_godot_extension/README.MD`, Troubleshooting).
   Cross-compile the Android `.so` with `cargo-ndk` as in
   `../rust/example_godot_extension/Dockerfile.android` and stage
   it where the `.gdextension` file declares.
3. **Polish checklist for "well-polished"** — the differentiator
   against ad-funded chess apps is a calm, complete, fast game:
   - Real piece artwork (see decision 5), highlighted legal
     moves, last-move highlight, king-in-check indication
     (the ggez app already does these; port the concepts).
   - **Promotion picker** (queen/rook/bishop/knight) — the core
     generates all four; the UI must let the player choose.
   - Play as either colour / board flip; local two-player
     pass-and-play (free — the core is colour-agnostic).
   - Difficulty picker on screen (the core's five levels), sound
     on/off, and a "hint" button reusing the AI search for the
     human side.
   - Move list (coordinate notation is fine to start), captured
     pieces / material difference, resign and new-game
     confirmation, undo-by-pair against the AI.
   - **Save/resume:** persist the move list plus settings to
     `user://` whenever the position changes and offer to resume
     on launch. Replaying the move list through `chess_core`
     restores *all* state (including repetition history) — safer
     than persisting FEN alone. Android can kill the process in
     the background; test background/resume explicitly.
   - Tap-to-move **and** drag-to-move; large touch targets; legible
     in portrait on a small phone; test on an x86_64 emulator and
     a real arm64 device if available.
   - Run the AI **off the main thread** and cap it by time on
     mobile: depth-5 search is synchronous in `chess_core` and
     takes ~0.4 s from the opening in a debug desktop build
     (`../rust/chess/docs/AI_LIBRARIES.MD`) — slower hardware
     must not freeze the UI.
   - Accessibility basics: highlights that do not rely on colour
     alone, scalable text, high contrast. (Full screen-reader
     play-by-coordinate is out of scope for v1; say so honestly
     in the listing rather than promising it.)
   - A short "how the pieces move" help screen — cheap, and a
     genuine kindness to beginners that ad-funded apps often skip.
4. **Testing gates before any submission:** `cargo test` for
   `chess_core` (existing suite) plus extension tests; a headless
   Godot run of the project on the host; a full game vs AI at
   every difficulty on each export target (Windows, Linux,
   Android) — including promotion, castling, en passant and a
   drawn game; install/upgrade/preserve-save checks on Android.
   Both stores review the *submitted build*, so whatever is
   uploaded must be the polished one.

## Step 3 — Android packaging for Google Play

This is where the Godot route earns its keep, and where its one
extra step lives:

1. **Ship an Android App Bundle (AAB), not an APK.** Since August
   2021 new Play apps must publish as AABs; Play generates the
   per-device APKs and signing from the bundle
   ([Android App Bundle documentation](https://developer.android.com/guide/app-bundle);
   see also [ANDROID_RUST_TO_APK.MD](ANDROID_RUST_TO_APK.MD)).
2. **Godot AAB export needs a Gradle build.** Exporting an AAB
   from Godot requires setting up Gradle builds; the plain
   pre-built APK template is not enough for Play
   ([Godot: Exporting for Android](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_android.html)).
   The keystore is configured in the Android export preset
   (release keystore path/alias/password; uncheck "Export With
   Debug").
3. **Target API level — the one hard verification spike.**
   From 2026-08-31, new apps must target **Android 16 (API 36) or
   higher**
   ([Target API level requirements](https://support.google.com/googleplay/android-developer/answer/11926878)).
   This repo currently pins Godot **4.7.2** with
   `platforms;android-35` / build-tools 35.0.1 / NDK
   27.2.12479018 (`../build-scripts/Dockerfile`,
   `../build-scripts/README.MD`). Whether the 4.7.2 export
   templates support targeting API 36 must be tested, not assumed:
   first release action on the Android side is a timeboxed spike —
   smallest possible export targeting API 36, installed on an
   API-36 emulator/device. If 4.7.2 cannot target API 36, either
   the Godot version or the SDK/template pins move deliberately
   and in one commit, because every other project in the repo
   shares those pins.
   Budget for this annually: Google raises the required target API
   every August, so "bump targetSdk and re-export" is a yearly
   maintenance habit, not a launch-only task.
4. **Signing.** Generate a release upload keystore
   (`keytool -genkey …` as in the Godot docs above), store it and
   its passwords somewhere backed-up and private (a password
   manager, *not* only this repo), and enrol in **Play App
   Signing** (accept its terms when creating the app in Play
   Console — [Create and set up your app](https://support.google.com/googleplay/android-developer/answer/9859152)).
   Losing the upload key is recoverable through Play support
   identity checks, but it is a miserable week; avoid it.
5. **Audit the exported app** before upload: its manifest
   permissions (request nothing a chess game does not need), its
   size, and a clean install from the AAB via `bundletool` or
   Play's internal track. Confirm the arm64 `.so` is inside and
   the game actually plays — the classic failure is an Android
   export built before staging the cross-compiled library
   (`../rust/example_godot_extension/README.MD`, Troubleshooting).

## Step 4 — Desktop packaging for Steam

1. **Export presets:** Windows Desktop as the primary target;
   Linux is a cheap second depot from the same Godot project
   (the repo's Docker build image already builds Linux exports;
   a Windows `.dll` must be built on Windows or with a Windows
   Rust target — see
   `../build-scripts/README.MD` "Other exports"). Keep the
   `.gdextension` paths for `windows.release.x86_64` and
   `linux.release.x86_64` pointing at the release libraries that
   actually ship.
2. **Upload via SteamPipe** (Steamworks upload tool / `steamcmd`)
   into depots, set the launch configuration, and install and
   play the uploaded build **through the Steam client** — the
   build reviewers see is the depot build on the default branch,
   so test that, not the editor Play button. Use a beta branch
   for pre-release testing with friends; promote to `default`
   only for release.
3. **Steamworks SDK: optional for v1.** A local-only free game
   does not need achievements, Cloud saves or rich presence to
   ship. Integrating a Godot Steam plugin later is possible
   without re-architecting (it would be another GDExtension-style
   dependency in the same project), but it is risk and review
   surface that v1 does not need. Decide explicitly; "no SDK" is
   a legitimate launch configuration.
4. **Pricing:** create the (free) package. There is no revenue
   share on a US$0 game and nothing to recoup the US$100 fee
   against — fine, per the short answer above.

## Step 5 — Store submissions (both, in parallel)

### Google Play

1. **Create the app** in Play Console (name, default language,
   Free, declarations, Play App Signing terms) with the package id
   from decision 2
   ([Create and set up your app](https://support.google.com/googleplay/android-developer/answer/9859152)).
2. **Complete the App content declarations** before release:
   privacy policy URL, ads declaration (**contains no ads**),
   target audience, content rating via the IARC questionnaire,
   and the Data safety section. For a truly local-only game with
   no analytics/crash-reporting SDKs, Data safety can declare
   *no data collected or shared* — but that claim must be true of
   the shipped AAB, so audit it (see Step 3.5). Publish a short
   privacy policy anyway stating the local-only/no-collection
   facts: it makes the declaration auditable and will need
   updating the day accounts or online play arrive.
   ([Prepare your app for review](https://support.google.com/googleplay/android-developer/answer/9859455)).
3. **Store listing:** icon, feature graphic and screenshots
   (the Console validates current dimensions at upload — check
   them there rather than trusting any blog post, including this
   one), short/full descriptions in the default language, a
   monitored support email, and the Games → Board category.
   Screenshots must be of the real game; a phone screenshot set
   plus a tablet set if the listing claims tablet support.
4. **Testing tracks, in order:** *Internal testing* (instant,
   for your own smoke tests) → *Closed testing* with **at least 12
   testers opted in continuously for 14 days** (new personal
   accounts) — recruit these people before the clock matters,
   give them clear "play a full game vs the AI, try resume after
   backgrounding" instructions and a feedback channel, and keep
   a written summary of what they reported and what changed
   ([testing requirements](https://support.google.com/googleplay/android-developer/answer/14151465)).
   → **Apply for production access** (questionnaire on the closed
   test, the app, and production readiness; review usually takes
   seven days or less) → *Production* release, ideally as a
   staged rollout you can halt.
5. **Pre-launch report:** let Play Console's automated device
   tests run on the closed-track build and fix what they flag
   (crashes, ANRs, accessibility warnings) before applying for
   production.

### Steam

1. **Store page:** description, system requirements for each
   platform shipped, controller-support declaration (complete
   the wizard honestly — keyboard/mouse/touch is a valid answer),
   tags, and the graphical assets. Current required sizes
   (August 2024 templates; older dimensions are no longer
   accepted — check the page at upload time):
   Header Capsule 920×430, Small Capsule 462×174, Main Capsule
   1232×706, Vertical Capsule 748×896, screenshots at least
   1920×1080 (16:9), Library Capsule 600×900, Library Hero
   3840×1240, Library Logo, Library Header Capsule 920×430, App
   Icon 184×184, Shortcut Icon 256×256 — full table in
   [Steamworks: Graphical Assets](https://partner.steamgames.com/doc/store/assets).
   Include at least one trailer marked as **gameplay** and
   visible on the store page — Steam requires real-gameplay
   footage, not only a cinematic
   ([Review Process](https://partner.steamgames.com/doc/store/review_process);
   [Release Process](https://partner.steamgames.com/doc/store/releasing)).
   Capture the trailer and screenshots from the actual Godot
   build, ideally the same art direction as the Play listing.
2. **Coming Soon:** publish the page and leave it up at least
   two weeks before release (Step 1). For a free game there are
   no wishlists-to-purchases, but the page still serves as the
   public announcement and feedback surface, and the wait is
   mandatory regardless.
3. **Review:** complete the release checklist (store presence,
   pricing/package, build uploaded to the default branch) and
   click "Mark as ready for review". Store-presence review
   typically takes **3–5 business days**; Steam recommends
   submitting **at least 7 business days** before the intended
   live date to leave room for requested changes
   ([Release Process](https://partner.steamgames.com/doc/store/releasing),
   [Review Process](https://partner.steamgames.com/doc/store/review_process)).
4. **Release:** set the release date only after the 21-day wait,
   the Coming Soon period and the review have all cleared; the
   free package goes live when you say so.

## Costs and realistic timeline

| Item | Cost | When |
| --- | --- | --- |
| Google Play developer account (personal) | US$25, one-time | Day 0 |
| Steam Direct fee, per app | US$100, non-refundable, unrecoupable at US$0 revenue | Day 0 |
| Custom domain / static hosting for privacy policy & support page | ~US$0–15/year, optional | Before submission |
| Store art (if commissioned rather than made from licensed assets) | Your choice | Track Play/Steam sizes above |
| Google Play closed test | 12 testers × 14 continuous days (recruit early) | Parallel with Steam waits |
| Steam 21-day post-fee wait + ≥2-week Coming Soon | Elapsed time, overlappable | Parallel with Google test |
| Steam store review | Typically 3–5 business days | ≥7 business days before launch |
| Google production-access review | Usually ≤7 days | After closed test |

A sane launch sequence: accounts and identity verification (week
0) → build the extension/front end and pass the API-36 spike
(weeks 0–3, while Steam's clock and Google's tester recruitment
run) → SteamPipe beta branch + Play internal/closed tracks
(weeks 2–5) → reviews (weeks 5–6) → launch both stores, Play via
staged rollout. The critical paths are *verification*, *testers*,
and *waiting periods* — none of which engineering speed fixes.

## After launch (the part first-timers forget)

- **Monitor:** Play Console Android vitals and the pre-launch
  reports on every release; Steam's review/discussion feedback;
  the public support email, answered promptly. A free chess game
  lives or dies on its first hundred reviews.
- **Updates:** every upload goes through the same tracks
  (tested beta/closed build first, then production/default).
  Keep the previous signed AAB and depot builds so a bad update
  can be rolled back by promoting the old build.
- **Yearly Android upkeep:** each August, bump `targetSdk` to the
  newly required API level and re-export — put it in the calendar
  now ([target API requirements](https://support.google.com/googleplay/android-developer/answer/11926878)).
- **Legal housekeeping:** keep the keystore/passwords backed up,
  the attribution/licence page in-app up to date, and the privacy
  policy matching whatever the shipped build actually does.

## Future online play — design for it now, build it later

Nothing in v1 needs networking, but three cheap decisions now
keep the door open:

1. **Keep the opponent behind an interface.** `chess_core` is
   already transport- and display-agnostic. In the Godot front
   end, structure turns as "the local player submits a move;
   something (human, AI, or later a network peer) produces the
   reply". Do not bake "the AI always moves after the human"
   into scene flow.
2. **Speak moves, not boards.** The natural v2 protocol is a
   versioned message stream — e.g. join (colour assignment),
   `move { ply, coordinate notation }`, resign, draw offer/accept,
   rematch — with the server (or the receiving client, for
   peer-to-peer) re-validating every move through the same
   `chess_core`. Reconnect = replay the move list from the start,
   which also restores repetition/fifty-move state exactly. The
   core's `Move::to_coordinate` and `to_fen` already provide the
   two serialisations such a protocol needs; a server written in
   Rust can reuse the very same crate.
3. **Expect the store declarations to change with it.** Online
   play means accounts or at least online identifiers, game
   history leaving the device, and possibly chat. That triggers:
   updated Data safety / privacy policy on Google Play, a revised
   Steam content survey, a networked-game content rating, and —
   if user accounts are created — Google's account-deletion
   requirements. Cheapest safe v2 scope: friends/private games
   by invite code, **no free-text chat** (preset reactions only),
   server-authoritative move validation, clocks enforced
   server-side. Rat
...[truncated 3989 chars]