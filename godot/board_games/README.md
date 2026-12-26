# godot/board_games

A Godot 4 project that hosts a collection of board games behind a
game-select main page (`res://game_select.tscn`, launched first per
`run/main_scene` in `project.godot`). Currently the games are
Checkers, Klondike, Spider Solitaire, Chess, TriPeaks, and Golf;
more games get
added as sibling scenes reachable from the selector.

The Checkers game itself is a copy of `godot/checkers`: it plays the
same game as the ggez app in `rust/checkers/app`: English draughts (checkers) with local
Human/AI play and online peer-to-peer play over WebRTC, signalled
through Firebase/Firestore.

The Klondike game (`klondike/`) is an original Godot front-end over
the shared `klondike_core` rules crate: stock/waste draws, tableau
and foundation moves, undo, auto-to-foundations, and win/lose
detection, with card art loaded from the shared
`assets/cards/` SVG set. Its logic lives in the `klondike_godot`
GDExtension (`KlondikeCore` node); the whole game — rules, board,
top bar, game-over overlay — is self-contained in
`klondike/board.tscn` (`klondike/board_android.tscn` is the Android
variant).

The Spider Solitaire game (`spider/`) is an original Godot front-end over
the shared `spider_solitaire_core` rules crate: ten tableau columns built
down King→Ace in same-suit runs, automatic sequence removal, stock deals,
undo, and win/lose detection, with card art loaded from the shared
`assets/cards/` SVG set. Its logic lives in the `spider_godot`
GDExtension (`SpiderCore` node); the whole game — rules, board,
top bar, game-over overlay — is self-contained in
`spider/board.tscn`.

The Chess game (`chess/`) is an original Godot front-end over the
shared `chess_core` rules crate: full standard rules (castling,
en passant, promotion with a picker, check/checkmate/stalemate and
the draw rules), local play against the `chess_core` AI at five
difficulty levels or two players sharing the keyboard. Its logic
lives in the `chess_godot` GDExtension (`ChessCore` node); the
whole game — board, HUD, start menu, promotion popup — is
self-contained in `chess/board.tscn`.

The TriPeaks game (`tripeaks/`) is an original Godot front-end over
the shared `tripeaks_core` rules crate (`rust/tripeaks/core`):
eighteen face-down peak cards uncovered as their coverers are
removed, a ten-card face-up base row, one-rank moves onto the
waste (Ace/King wrap-around), single-pass stock draws, undo, and
win/lose detection, laid out after
`docs/game_docs/mockups/tripeaks.drawio` with card art loaded from
the shared `assets/cards/` SVG set. Its logic lives in the
`tripeaks_godot` GDExtension (`TriPeaksCore` node); the whole game
— rules, board, top bar, game-over overlay — is self-contained in
`tripeaks/board.tscn`.

The Golf game (`golf/`) is an original Godot front-end over the
shared `golf_core` rules crate (`rust/golf/core`): four face-up
tableau piles of seven cards, one-rank moves onto the waste
(Ace/King wrap-around), single-pass stock draws, undo, and
win/lose detection, laid out after
`docs/game_docs/mockups/golf.drawio` with card art loaded from
the shared `assets/cards/` SVG set. Its logic lives in the
`golf_godot` GDExtension (`GolfCore` node); the whole game
— rules, board, top bar, game-over overlay — is self-contained in
`golf/board.tscn`.

All rules live in the shared `checkers_core` crate
(`rust/checkers/core`) and all online play in the shared
`checkers_network` crate (`rust/checkers/network`). The Godot
front-end splits responsibility in two:

- **Rust (`checkers_godot`, `CheckersCore` node)** — a headless
  logic/network node. It owns the rules state (via
  `checkers_core`), paced greedy-AI playback, and the
  WebRTC/Firebase threads (hosted-games list, host/join).
  It does **not** draw or play sounds any more: it
  exposes board queries (`get_piece_code`, destinations,
  selection, counts, player types, ...) and actions
  (`click_square`, `toggle_light_player`, `start_host`,
  `start_join`, ...) as
  `#[func]`s, and emits signals (`state_changed`,
  `board_changed`, `step_applied`, `game_over`,
  `message_changed`, `net_status_changed`,
  `games_list_changed`) for the Godot scenes to react to.
- **Rust (`firebase_auth_godot`, `FirebaseAuth` node)** — the
  shared Firebase sign-in node (`rust/firebase/auth_godot`,
  instanced by both `main.tscn` and the `game_select*.tscn`
  pages): email/password sign-in/sign-up, anonymous sign-in,
  anonymous → email/password account linking (`link_account`,
  offered via the game-select menu's **Link account** button,
  which opens the dedicated minimal `scenes/link_account_popup`
  dialog — email + password only — only while the session is
  anonymous),
  the persisted refresh-token session in the OS secure store
  (shared across every Godot project using this node, so one
  sign-in covers the whole collection), and background
  ID-token renewal. The popup/menu/game-select pages read its
  `get_signed_in_email`/`is_signing_in`/`get_status` getters
  and call `prepare_for_signalling` to obtain the ID token
  they pass to the core's `start_host`/`start_join`/
  `refresh_hosted_games` funcs; it emits `auth_changed` and
  `status_changed`.
- **Godot scenes (`scenes/`)** — every individual UI piece is its
  own configurable scene object, so restyling never touches
  Rust:
  - `scenes/board.tscn` — the 8x8 board: squares, last-move /
    destination / selection / hover highlights, board mouse input (converted
    to logical squares, flipped whenever the local player sits on
    Dark's side — a networked Dark player, or a human-vs-AI game
    where the human plays Dark),
    and the playing-state keys (Space/U/Esc). Colours and cell
    size are `@export`s.
  - `scenes/piece.tscn` — one checker piece drawn from the
    VerzatileDev light/dark sprite textures
    (`assets/textures/`, CC0 — see
    `docs/assets/used/CHECKERS_VERZATILEDEV.MD`), with crown dots
    on kings; the board scene instantiates one per occupied
    square.
  - `scenes/start_menu.tscn` — title, Light/Dark Human-AI toggle
    buttons, online-play entry, signed-in line, start button and
    rules text (buttons and 1/2/O/Enter/Esc keys).
  - `scenes/hud.tscn` — turn/counts line, transient move message,
    network-status/hint line, and the top-right **Main menu**
    button (the touch-friendly version of Esc: returns to the
    start menu in a local game, quits in a networked game so
    the peer is not stranded — its label switches to
    "Quit game" then).
  - `scenes/game_over.tscn` — dim backdrop + styled panel with
    the result and score, Play again / Menu buttons and keys
    (buttons are >=48px tall for touch). The Menu button always
    returns to the main menu; in a networked game it ends the
    finished game's connection rather than quitting the app.
    In a networked game Play again is replaced by
    Rematch / Decline-rematch controls: the offer/accept/decline
    handshake runs over the already-established WebRTC data
    channel (`checkers_network::RematchMessage`), so both sides
    reset their boards and play again on the **same connection**
    — no new session code and no re-hosting. Dark (the joiner)
    moves first in every rematch round, as in the first game.
  - `scenes/online_popup.tscn` — the online board-game
    selection UI, entirely in Godot: a refreshable hosted-games
    list (newest first; click/tap to select, double-click or
    Enter to join) and a Host-a-new-game button. Sign-in is
    NOT here — it happens on the game-select menu, and the
    start menu only shows the Online button once the shared
    FirebaseAuth node holds a session. Player/game names are
    blank so the core applies its defaults ("Light"/"Dark",
    autogenerated game name). It fetches the ID token via the
    auth node's `prepare_for_signalling` and calls the core's
    host/join/list funcs, polling their status while open. The
    panel is a full-screen sheet (window minus a 12px margin)
    whose list scrolls vertically — the old fixed 460px centred
    panel overflowed/clipped on phone screens, making lower
    fields unreachable — with the title/Close header, status
    line and Host/Join buttons pinned outside the
    scroll area, >=48px-tall buttons and larger fonts
    throughout. With no text fields the popup never pops the
    on-screen keyboard up, on touch or desktop.
  - `scenes/sign_in_popup.tscn` — the game-select menu's
    **Sign in / sign up** dialog: email + password only. It
    tries `sign_in` first and automatically falls back to
    `sign_up` when the request fails, so one form covers both.
  - `scenes/link_account_popup.tscn` — the game-select menu's
    **Link account** dialog (anonymous sessions only): email +
    password only, calls `link_account` to upgrade the anonymous
    account in place (same Firebase uid).
  - `scenes/settings_popup.tscn` — the game-select menu's
    **Settings** dialog: currently a single "Show user id (uid)"
    toggle deciding whether the menu's signed-in line also
    prints the Firebase uid (off by default).
  - `scenes/sound_player.tscn` — event-driven sounds. The old
    Rust `sound.rs` synthesis was dropped completely; this scene
    instead listens for the core's `step_applied` signal and
    plays a step knock, a capture knock, or a crowning knock.
    Each `AudioStreamPlayer` child's stream is assignable in the
    inspector; the defaults are the pre-generated knock WAVs
    under `assets/audio/` (written by
    `tools/generate_checkers_sounds.gd` using the same recipe
    the dropped Rust code used), preloaded and assigned once at
    `_ready` so nothing is synthesized at play time.

Hosted games use the `checkers_` session prefix and the same
30-minute hosted window as the ggez app, so games hosted from
either front-end are discoverable (and joinable) from the other.
Hosts play Light; joiners play Dark, move first (Dark always
opens), and see the board from Dark's side. Logging in is optional — hosting/joining
unauthenticated still works wherever the Firestore rules allow
it, exactly as in the ggez app.

## Project layout

- `project.godot` — Godot project settings (1280×800, main scene `res://game_select.tscn`)
- `main.tscn` — root `Main` (thin coordinator script) instancing the `CheckersCore` extension node, the board and sound-player scenes, and a `UiLayer` CanvasLayer holding the HUD/menu/game-over scenes, plus the online popup on its own higher layer
- `main.gd` — wires each scene to the core (`bind_core`) and switches scene visibility from the core's `state_changed` signal; paints the window background colour; centralizes back navigation (`ui_cancel`/Esc and Android's back button: close popup, else menu/quit)
- `scenes/hud.tscn` / `hud.gd` — in-game status text and the Main menu/Quit button
- `scenes/board.tscn` / `board.gd` — board squares, highlights, piece instances, board input
- `scenes/piece.tscn` / `piece.gd` — a single checker piece
- `scenes/start_menu.tscn` / `start_menu.gd` — start menu
- `scenes/game_over.tscn` / `game_over.gd` — game-over summary panel
- `scenes/online_popup.tscn` / `online_popup.gd` — online hosted-games list + host/join popup (sign-in lives on the game-select menu)
- `scenes/sound_player.tscn` / `sound_player.gd` — sounds played in reaction to core signals
- `CheckersGodot.gdextension` — registers the `checkers_godot` extension; points at the built library under `rust/checkers/checkers_godot/target/...`
- `FirebaseAuth.gdextension` — registers the shared `firebase_auth_godot` extension; points at the built library under `rust/firebase/auth_godot/target/...`
- `export_presets.cfg` — Android export preset (see "Android APK (Docker)" below)
- `Dockerfile` — builds the Android APK in one image (adapted from `godot_secure_password_store/Dockerfile` / `build-scripts/Dockerfile`)
- `tools/capture-mobile-screenshots.sh` + `tools/capture_mobile_screenshots.tscn`/`.gd` — regenerates the mobile screenshots under `screenshots/` (see "Mobile screenshots" below); in CI, `capture-godot-checkers-mobile-screenshots.yml` runs the same script on demand and publishes the PNGs as a workflow artifact instead
- `tools/capture_klondike_screenshots.tscn` / `.gd` — desktop-size Klondike captures (`screenshots/ci/`: fresh deal, waste draws + picked card, win overlay) run by the `Godot headless tests` job on every PR and embedded in the job's GitHub summary (see "CI screenshots" below)
- `screenshots/mobile-1080x2400/`, `screenshots/mobile-2400x1080/` — generated mobile-size screenshots (portrait/landscape) for spotting mobile layout regressions without a device; **not committed** — the directory is git-ignored (the `screenshots/` entry in this directory's `.gitignore`) and the PNGs are distributed as the `godot-checkers-mobile-screenshots` workflow artifact
- `game_select.tscn` / `game_select.gd` — the game-select main page (`run/main_scene`); three columns — single-player games (Klondike, Spider, TriPeaks, Golf), multiplayer games (Checkers, Chess), and an account column holding the Settings button and sign-in controls — so buttons appearing/disappearing as auth state resolves only reflow the account column and never shift the game buttons. The signed-in line hides the Firebase uid unless enabled in the Settings dialog. A bottom-right watermark shows the build version
- `version_watermark.tscn` / `version_watermark.gd` — shared safe-area-aware, touch-scaled build label used by the desktop and Android game-select scenes; reads `application/config/version` (`dev` locally, stamped by CI before export)
- `scenes/safe_area.gd` — shared mobile-safe-area + touch-UI helpers used by every game board, the popups and the game-select pages: `insets(node)` maps the display safe rect (notch / gesture bar / rounded corners) into canvas units so layouts can stay clear of system UI, `is_touch_ui()` detects touch hosts, and the `TOUCH_FONT_SCALE`/`TOUCH_TAP_MIN` constants are the shared touch-sizing values. All boards also consume Android back presses via `NOTIFICATION_WM_GO_BACK_REQUEST` with a debounce so a back press never leaks to the OS
- `klondike/board.tscn` / `board.gd` — self-contained Klondike game: owns its `KlondikeCore` node, deals on ready, and includes the top bar (New game / Undo / Debug / Auto check / From seed / Settings / Menu, moves + stock counts; an HFlowContainer that wraps to a second row when needed), game-over overlay, stock/waste fan, four foundation slots, seven tableau piles, pile layout, click-to-pick/drop input, a Settings "Drag" toggle switching between click-click and press-drag-release card moves (single cards or tableau runs), double-click-to-foundation, click-to-reveal for newly flipped tableau cards, Esc → game select. The Debug popup holds the Autoplay toggle and a "Force end game" button that installs a fully revealed endgame one waste-to-tableau move away from the state the Auto check button gates on (`KlondikeCore.debug_one_move_from_auto_finish`)
- `klondike/board_android.tscn` — Android variant placeholder that redirects to `board.tscn` ("do not edit" until the desktop board is finalized); `game_select_android` links here. On Android/iOS and other touchscreen hosts the board scales its top bar and overlay controls up for finger-sized taps (`_apply_touch_ui()` in `board.gd`)
- `klondike/card.tscn` / `card.gd` — a single card (face or back) instanced per card; owns texture choice, the pickup highlight colour and the stock-count badge, so card styling lives in one scene
- `klondike/foundations.tscn` / `foundations.gd` — all four foundation piles in one top-right row; owns pile layout and forwards suit-tagged `pile_clicked` signals
- `klondike/foundation.tscn` / `foundation.gd` — one foundation pile: rectangle slot + translucent bordered ace ghost (`ghost_card.gdshader`) while empty, with a `card.tscn` child anchor-fitted to the pile rect; emits `clicked` for taps on slot or top card
- `klondike/tableau.tscn` / `tableau.gd` — all seven tableau columns in one scene; owns exact column positions and the shared row step (rows align across piles, step shrinks to fit the tallest pile), and forwards `card_input`/`slot_input` signals
- `klondike/tableau_pile.tscn` / `tableau_pile.gd` — one tableau column: invisible full-height drop-target hit area, slot rectangle shown while empty, and `card.tscn` children stacked by row index; emits `card_input(event, index)` for card taps and `slot_input` for column taps
- `klondike/stock_waste.tscn` / `stock_waste.gd` — the top row (stock + waste fan); owns their positions (16px margin, 10px top, 14px gap) and forwards `stock_input`/`waste_input` events
- `klondike/stock.tscn` / `stock.gd` — the stock pile: card back with count badge, hidden when undrawable; forwards raw input events
- `klondike/waste.tscn` / `waste.gd` — the waste fan: last 3 waste cards offset leftward, only the top card clickable; forwards raw input events and exposes `top_card()` for highlighting
- `KlondikeGodot.gdextension` — registers the `klondike_godot` extension; points at the built library under `rust/klondike/klondike_godot/target/...`
- `SpiderGodot.gdextension` — registers the `spider_godot` extension; points at the built library under `rust/spider_godot/target/...`
- `ChessGodot.gdextension` — registers the `chess_godot` extension; points at the built library under `rust/chess/chess_godot/target/...`
- `TripeaksGodot.gdextension` — registers the `tripeaks_godot` extension; points at the built library under `rust/tripeaks/tripeaks_godot/target/...`
- `GolfGodot.gdextension` — registers the `golf_godot` extension; points at the built library under `rust/golf/golf_godot/target/...`
- `assets/cards/` — the shared 52-face + 4-back card SVG set (`res://assets/cards/<name>.svg`), also read by the Rust ggez card games; refreshed by `rust/klondike/update_cards`
- `assets/textures/card_table_felt.png` — Klondike board background; CC0 felt scan from LivePBR (see `assets/textures/README.md` for provenance/license)
- `assets/audio/` — pre-generated sound WAVs: `card-place-*.wav` (CC0 Kenney Casino Audio, transcoded from OGG) for Klondike/Spider card drops, and `checkers-{step,capture,crown}.wav` knocks for checkers events (see `assets/audio/README.md` for provenance)
- `tools/generate_checkers_sounds.gd` — regenerates the checkers knock WAVs under `assets/audio/` (run once, commit the WAVs; see "Headless checks" for the `godot -s` invocation pattern)
- `tests/test_klondike.gd` — headless smoke test for the Klondike front-end (see "Headless checks" below).
- `spider/tests/test_spider.gd` — headless smoke test for the Spider Solitaire front-end (see "Headless checks" below).
- `tests/test_chess.gd` — headless smoke test for the Chess front-end (see "Headless checks" below).
- `tripeaks/tests/test_tripeaks.gd` — headless smoke test for the TriPeaks front-end (see "Headless checks" below).
- `golf/tests/test_golf.gd` — headless smoke test for the Golf front-end (see "Headless checks" below).
- `chess/board.tscn` / `board.gd` — self-contained Chess game: owns its `ChessCore` node, the `BoardView`, start menu (side + AI difficulty pickers), top bar (status, Undo/Restart/Menu), game-over panel, promotion popup and sound player; Esc/Q backs out one screen at a time
- `chess/board_view.gd` — the board scene: draws squares/highlights and one textured piece sprite per occupied square (Little Chess CC0 PNGs), owns click input and the playing-state U/Esc keys
- `chess/sound_player.tscn` / `sound_player.gd` — move/capture/check sounds played in reaction to the core's `move_applied` signal (reuses the checkers knock WAVs)
- `assets/textures/chess/` — the 12 chess piece PNGs (white/black K/Q/R/B/N/P) from the CC0 Little Chess pack; see `docs/assets/used/LITTLE_CHESS.MD`
- `tripeaks/board.tscn` / `board.gd` — self-contained TriPeaks game: owns its `TriPeaksCore` node, deals on ready, and includes the top bar (New game / Undo / From seed / Menu, moves + stock counts), game-over overlay, the three-peak/base-row/stock layout after `docs/game_docs/mockups/tripeaks.drawio`, playable-card highlighting, Esc → game select
- `tripeaks/card.tscn` / `card.gd` — a single card (face or back) instanced per tableau/waste card; owns texture choice, the playable highlight colour and the stock-count badge, so card styling lives in one scene
- `tripeaks/stock.tscn` / `stock.gd` — the stock pile: card back with count badge, hidden when undrawable; forwards raw input events
- `tripeaks/sound_player.tscn` / `sound_player.gd` — card-place sounds for tableau-to-waste moves and stock draws (reuses the shared `assets/audio/card-place-*.wav` set)
- `golf/board.tscn` / `board.gd` — self-contained Golf game: owns its `GolfCore` node, deals on ready, and includes the top bar (New game / Undo / From seed / Menu, moves + stock + cards-left counts), game-over overlay, the stock/waste row and four horizontally-fanned tableau piles after `docs/game_docs/mockups/golf.drawio`, playable-pile highlighting, Esc → game select
- `golf/card.tscn` / `card.gd` — a single card (face or back) instanced per pile/waste card; owns texture choice, the playable highlight colour and the stock-count badge, so card styling lives in one scene
- `golf/stock.tscn` / `stock.gd` — the stock pile: card back with count badge, hidden when undrawable; forwards raw input events
- `golf/sound_player.tscn` / `sound_player.gd` — card-place sounds for pile-to-waste moves and stock draws (reuses the shared `assets/audio/card-place-*.wav` set)

## Building the Rust extensions (required first!)

### Checkers
```bash
cargo build --manifest-path rust/checkers/checkers_godot/Cargo.toml
# debug library: rust/checkers/checkers_godot/target/debug/libcheckers_godot.so
# (checkers_godot.dll on Windows)
```

### Firebase Auth (needed for checkers online sign-in on every page)
```bash
cargo build --manifest-path rust/firebase/auth_godot/Cargo.toml
# debug library: rust/firebase/auth_godot/target/debug/libfirebase_auth_godot.so
# (firebase_auth_godot.dll on Windows)
```

### Klondike
```bash
cargo build --manifest-path rust/klondike/klondike_godot/Cargo.toml
# debug library: rust/klondike/klondike_godot/target/debug/libklondike_godot.so
# (klondike_godot.dll on Windows)
```

### Spider Solitaire (needed for the **Spider** button on the select page):
```bash
cargo build --manifest-path rust/spider_godot/Cargo.toml
# debug library: rust/spider_godot/target/debug/libspider_godot.so
# (spider_godot.dll on Windows)
```

### Chess (needed for the **Chess** button on the select page):
```bash
cargo build --manifest-path rust/chess/chess_godot/Cargo.toml
# debug library: rust/chess/chess_godot/target/debug/libchess_godot.so
# (chess_godot.dll on Windows)
```

### TriPeaks (needed for the **TriPeaks** button on the select page):
```bash
cargo build --manifest-path rust/tripeaks/tripeaks_godot/Cargo.toml
# debug library: rust/tripeaks/tripeaks_godot/target/debug/libtripeaks_godot.so
# (tripeaks_godot.dll on Windows)
```

### Golf (needed for the **Golf** button on the select page):
```bash
cargo build --manifest-path rust/golf/golf_godot/Cargo.toml
# debug library: rust/golf/golf_godot/target/debug/libgolf_godot.so
# (golf_godot.dll on Windows)
```

For a release build use `--release` instead; each `.gdextension`
file already lists the matching debug/release paths for Windows
and Linux (CheckersGodot and FirebaseAuth also list Android).

The `CheckersCore` node only exists once the GDExtension library
has been compiled. If the library is missing, Godot replaces the
node with an invisible placeholder, so **nothing is drawn and
there is no interaction** — that is the symptom of an unbuilt
extension, not a broken scene.

From the repository root:

```bash
cargo build --manifest-path rust/checkers/checkers_godot/Cargo.toml
cargo build --manifest-path rust/firebase/auth_godot/Cargo.toml
# debug libraries: rust/checkers/checkers_godot/target/debug/libcheckers_godot.so
#                 rust/firebase/auth_godot/target/debug/libfirebase_auth_godot.so
# (checkers_godot.dll / firebase_auth_godot.dll on Windows)

# Klondike (needed for the Klondike button on the select page):
cargo build --manifest-path rust/klondike/klondike_godot/Cargo.toml
# debug library: rust/klondike/klondike_godot/target/debug/libklondike_godot.so
# (klondike_godot.dll on Windows)
```

For a release build use `--release` instead; each `.gdextension`
file already lists the matching debug/release paths for Windows
and Linux (CheckersGodot and FirebaseAuth also list Android).

## Running the game

1. Build the extension (above).
2. Open the `godot/checkers` folder as a project in Godot 4.x
   (Project Manager → Import), or run it from the command line:

   ```bash
   # Linux (adjust the binary path for your install)
   /path/to/Godot_v4.x-stable_linux.x86_64 --path godot/checkers
   ```

   ```powershell
   # Windows
   & "C:\Godot_v4.7.2-stable_win64\Godot_v4.7.2-stable_win64.exe" --path godot/checkers
   ```

3. Press **Play** (F5) in the editor, or just launch as above.

The project must be **imported** once (opening it in the editor
does this automatically) so Godot registers the extension from
`.godot/`; running a fresh, never-imported copy will again show
the placeholder node.

## How to play

- **Start menu:** press `1` to toggle Light between Human/AI, `2`
  for Dark, `Enter` (or click the start row) to begin a local
  game. Press `O` (or click the online row) for online play.
- **During the game:** click a piece, then a highlighted square
  (gold dot = step, orange ring = jump). The source and
  destination squares of the most recent move stay highlighted
  in teal until the next move is made (undo clears it).
  Captures are mandatory
  and multi-jumps must be completed with the same piece. `Space`
  starts a new game, `U` undoes a step (local games only), `Esc`
  returns to the menu (in a networked game `Esc`/`Q` quits).
  The top-right **Main menu** button does the same thing by
  touch/mouse (it reads "Quit game" in a networked game), and
  the Android back button acts like `Esc`: it closes the online
  popup if open, otherwise leaves to the menu (quitting from
  the menu itself, or mid-network-game, as `Esc` always did).
- **Game over:** `R`/`Space` plays again, `M`/`Esc` (or the
  Menu button / Android back button) returns to the main menu.
  In an online game those keys (and the Rematch button) offer a
  rematch over the existing connection — or accept the
  opponent's offer when one is pending — and a Decline button
  appears while an opponent's offer waits; agreeing resets both
  boards onto the same connection (Dark to move first), declining
  leaves the final position on screen. Choosing Menu in an
  online game ends the finished game's connection (the peer
  sees a disconnect) and returns to the main menu instead of
  quitting the app — quitting is reserved for leaving a
  networked game still in progress.
- **Online play:** requires a Firebase session, which is created
  on the game-select menu (this page has no sign-in UI) — the
  **Online play** button only appears once `FirebaseAuth` holds
  a session (email, anonymous "Sign in temp", or a linked
  account). The popup is deliberately minimal: a refreshable
  list of open hosted games (newest first; tap/click a game to
  select it and reveal Join, or double-click/Enter to join
  directly), and **Host a new game**, which waits for an
  opponent. The games list scrolls while Close, the status line
  and Host/Join stay pinned on screen, so every row is reachable
  on small or landscape phone screens. Hosts play Light;
  joiners play Dark, move first, and see the board from Dark's
  side. Player and game names use the core defaults
  ("Light"/"Dark", an autogenerated game name). A
  successful sign-in/sign-up is **saved on the
  device**: only the long-lived Firebase refresh token and the
  email are kept (in the OS secure store via
  `secure_password_store_core` — Windows Credential Manager,
  Android Keystore-encrypted SharedPreferences, Linux Secret
  Service (keyutils fallback on headless systems);
  never the password or the ~1-hour ID token). On the next
  launch the saved refresh token is exchanged for a fresh ID
  token automatically, refreshed tokens are re-saved when
  Firebase rotates them, and the ID token is renewed in the
  background once it is within 15 minutes of expiring (host /
  join / refresh-list wait for that renewal instead of using a
  stale token). A refresh token Firebase rejects for good
  (revoked/expired) is deleted and asks for a fresh sign-in;
  transient network failures keep it and retry with a pause.
  **Sign out (forget this device's sign-in)** in the popup drops
  the in-memory session and deletes the saved token; anonymous
  sessions can instead be upgraded in place via the popup's
  **Link account** mode (email + password + confirmation), which
  keeps the same Firebase uid. On Android
  the extension initializes `ndk-context` itself (Option A of
  `rust/secure_password_store/ANDROID_SETUP.MD`, see
  `rust/firebase/auth_godot/src/android_context_init.rs`) so the
  store works in a stock Godot export; if the store is unavailable
  on a platform the game simply starts signed-out each launch.
  TLS for the Firebase REST calls is pure Rust: `chat_firebase` /
  `webrtc_firebase` build their reqwest clients with the bundled
  Mozilla root set (`tls_certs_only` + `webpki-root-certs`) because
  reqwest's default `rustls-platform-verifier` backend requires a
  Gradle-bundled Kotlin component (AAR) that a stock Godot APK
  export never ships — without this, every sign-in request failed
  on Android.
  The secure-store service name is shared by every Godot project
  using the `FirebaseAuth` node (checkers and board_games both
  instance one), so signing in once signs in all of them.

## Android APK (Docker)

`Dockerfile` in this directory builds a complete Android APK
(`build/Checkers.apk`, arm64-v8a) in one image — no host-side
Godot, Rust, JDK or Android SDK is needed, only Docker. It is
adapted from the existing `godot_secure_password_store/Dockerfile`
(which itself replicates the environment of
`build-scripts/Dockerfile`: Ubuntu 24.04, Godot 4.7.2 editor +
export templates, Android SDK/NDK, `cargo-ndk`, Xvfb import/export),
scoped to this project: it cross-compiles `checkers_godot`,
`firebase_auth_godot`, `klondike_godot`, `spider_godot`,
`tripeaks_godot` and `golf_godot` (and
their `checkers_core` / `checkers_network` / `chat_firebase` /
`webrtc_firebase` / `secure_password_store_core` /
`klondike_core` / `spider_solitaire_core` / `tripeaks_core` /
`golf_core` path dependencies)
with `cargo ndk`, imports the
project under Xvfb, and exports with the `Android` preset in
`export_presets.cfg`.

**Build from the repository root** (not from this directory): the
build context must be the repo root so the image can lay sources
out as `/workspace/rust/...` + `/workspace/godot/checkers/`, which
the `.gdextension`'s `res://../../rust/...` library paths require.

```bash
# from the repository root:
mkdir -p out
docker build -f godot/checkers/Dockerfile -t godot-checkers/android-apk .
docker run --rm -v "$PWD/out:/out" godot-checkers/android-apk
# -> ./out/Checkers.apk
```

Then install it on a device/emulator with
`adb install out/Checkers.apk` (or copy it to the device).

### Running on an Android emulator

`scripts/run-android-emulator.sh` (repository root) boots an AVD if
none is running, waits for boot, installs the APK and launches the
app — the whole test loop in one command:

```bash
# from the repository root:
./scripts/run-android-emulator.sh
# -> installs godot/board_games/build/android/BoardGames.apk on the
#    first AVD in ~/.android/avd and launches com.example.boardgames

./scripts/run-android-emulator.sh path/to/app.apk My_AVD   # overrides
```

The script locates `adb`/`emulator`/`aapt` under the Android SDK
(`ANDROID_SDK_ROOT`, `ANDROID_HOME`, or the Android Studio default
`%LOCALAPPDATA%/Android/Sdk`), so they do not need to be on `PATH`.
If `install -r` fails (signature or version-code conflict, e.g. a CI
artifact signed with a different throwaway keystore) it uninstalls and
reinstalls automatically.

The APK is **arm64-v8a only**, so on an x86_64 host use an emulator
system image with API 30+ (Android 11+), which includes ARM-to-x86
binary translation — e.g. the `google_apis_playstore;x86_64`
API 36 image. Older x86_64 images fail with
`INSTALL_FAILED_NO_MATCHING_ABIS`; shipping x86_64 would additionally
require enabling `architectures/x86_64` in `export_presets.cfg`,
adding `x86_64` entries to the `.gdextension` files, and building with
`--build-arg ANDROID_ABI=x86_64 --build-arg ANDROID_TARGET=x86_64-linux-android`
(see the `Dockerfile` header).

Manual equivalent, if you want to drive `adb` yourself:

```bash
SDK="$LOCALAPPDATA/Android/Sdk"   # or $ANDROID_SDK_ROOT
"$SDK/emulator/emulator.exe" -avd <avd-name> &
"$SDK/platform-tools/adb.exe" wait-for-device
"$SDK/platform-tools/adb.exe" shell \
  'while [ "$(getprop sys.boot_completed)" != "1" ]; do sleep 2; done'
"$SDK/platform-tools/adb.exe" install -r \
  godot/board_games/build/android/BoardGames.apk
"$SDK/platform-tools/adb.exe" shell monkey \
  -p com.example.boardgames -c android.intent.category.LAUNCHER 1
```

Logs while testing:

```bash
"$SDK/platform-tools/adb.exe" -s emulator-5554 logcat
```

Filter for `Godot`, `godot`, `FATAL`, `Can't open`, and
`Error loading extension` — a missing/unbuilt GDExtension shows up as
`Can't open dynamic library: ../../rust/...` followed by
`Error loading extension`, and the affected game simply renders
nothing.

Updating an existing install requires a higher version code: Android
refuses to install an APK whose `version/code` (in
`export_presets.cfg`) is not greater than the version already on the
device — you'll see "Something went wrong. App not installed"
otherwise. Bump `version/code` (currently 3) and rebuild for each new
update you ship.

Useful build args (see the header of `Dockerfile` for the full list):

- `--build-arg CARGO_PROFILE=release` — builds the release Rust
  library and exports a release (not debug) APK. The APK is still
  signed with the throwaway debug keystore generated inside the
  image; supply a real release keystore before distributing.
- `--build-arg GODOT_VERSION=4.7.2` — Godot editor/templates version
  (keep in sync with `build-scripts/Dockerfile`).
- `--build-arg ANDROID_ABI=arm64-v8a` / `ANDROID_TARGET` — only
  arm64-v8a is enabled in `export_presets.cfg` and declared in
  `CheckersGodot.gdextension`.

Inside the image the steps are: host (x86_64) extension build →
Xvfb `godot --import` → `cargo ndk -t arm64-v8a build` →
`godot --export-debug`/`--export-release Android
build/Checkers.apk`. Running the image copies the APK to the
mounted `/out` directory. The preset grants the `INTERNET` and
`ACCESS_NETWORK_STATE` permissions online play needs.

A ready-to-copy GitHub Actions version of this build (manual
`workflow_dispatch` only, no inputs, always debug) lives at
`build-godot-checkers-android.yml`; copy it into
`.github/workflows/` to build `Checkers.apk` in CI and download it as
the `godot-checkers-android-apk-debug` workflow artifact.

## Headless smoke check

Importing/running headlessly works best under a virtual display
(the bare `--headless` editor import aborts in a container — see
`build-scripts/README.MD`):

```bash
cargo build --manifest-path rust/checkers/checkers_godot/Cargo.toml
cargo build --manifest-path rust/firebase/auth_godot/Cargo.toml
xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
  --import --path godot/board_games
xvfb-run -a godot --rendering-driver opengl3 --audio-driver Dummy \
  --path godot/board_games   # prints "CheckersCore ready", shows the menu
```

The Klondike front-end has a dependency-free headless test
(`tests/test_klondike.gd`, house style: prints `ok -`/`FAIL -`,
exit code 0/1). It needs the `klondike_godot` library built:

```bash
cargo build --manifest-path rust/klondike/klondike_godot/Cargo.toml
godot --headless --path godot/board_games -s res://tests/test_klondike.gd
```

Spider Solitaire has its own headless test:

```bash
cargo build --manifest-path rust/spider_godot/Cargo.toml
godot --headless --path godot/board_games -s res://spider/tests/test_spider.gd
```

TriPeaks has its own headless test:

```bash
cargo build --manifest-path rust/tripeaks/tripeaks_godot/Cargo.toml
godot --headless --path godot/board_games -s res://tripeaks/tests/test_tripeaks.gd
```

Golf has its own headless test:

```bash
cargo build --manifest-path rust/golf/golf_godot/Cargo.toml
godot --headless --path godot/board_games -s res://golf/tests/test_golf.gd
```

`tests/test_sound_players.gd` exercises the four card-game
sound-player scenes and needs no extension builds:

```bash
godot --headless --audio-driver Dummy --path godot/board_games \
  -s res://tests/test_sound_players.gd
```

## Web export

The `Web` preset in `export_presets.cfg` writes to
`build/web/BoardGames.html` (plus the `.pck`/`.wasm`/`.js` files
next to it). Export it from the project directory with the Godot
editor (Project → Export) or the command line (Web export
templates must be installed):

```bash
cd godot/board_games
godot --export-release Web "build/web/BoardGames.html"
```

To try the build locally, serve the `build/` directory over HTTP
(the game cannot run from `file://` — the `.wasm` needs the right
MIME type and `SharedArrayBuffer`):

```bash
cd godot/board_games/build
npx serve .
```

then open <http://localhost:3000/web/BoardGames> in a browser.

Note: the preset sets `variant/extensions_support=false`, so the
Rust GDExtension logic nodes (`CheckersCore`, `KlondikeCore`,
`SpiderCore`, `FirebaseAuth`) are not available in the web build —
games whose rules live in those extensions will not work there.

## CI screenshots

The `Godot headless tests` job (`.github/workflows/godot-tests.yml`)
captures deterministic Klondike screenshots on every PR run via
`tools/capture_klondike_screenshots.tscn`/`.gd`: it instances the
real `klondike/board.tscn` and drives `KlondikeCore` through a
fixed-seed sequence at the project's 1280×800 window size:

| File | Screen |
|---|---|
| `01-new-game.png` | Fresh deal (seed `KLONDIKE_SCREENSHOT_SEED`, default 1) |
| `02-in-progress.png` | Three stock draws; waste top card picked (selection highlight) |
| `03-game-over.png` | Win overlay after `debug_one_move_from_win()` + the last move |

The job embeds the images in its GitHub summary (published to the
`ci-screenshots` branch — see `docs/GITHUB_ACTIONS.MD` and
`docs/SCREENSHOTS.MD`) and uploads them as the
`godot-board-games-screenshots` artifact. PRs that change this UI
should post the run's screenshots as PR comments (AGENTS.MD "UI
screenshots in PRs"). Output lands in the git-ignored
`screenshots/ci/` tree; run locally with:

```bash
cargo build --manifest-path rust/klondike/klondike_godot/Cargo.toml
xvfb-run -a -s "-screen 0 1480x1000x24" godot \
  --rendering-driver opengl3 --audio-driver Dummy \
  --resolution 1280x800 --path godot/board_games \
  res://tools/capture_klondike_screenshots.tscn
```

## Mobile screenshots

Screenshots at phone sizes, generated on demand (locally or in
CI, see below) so mobile layout problems (clipped/overlapping
text, unreachable popup fields, a board that does not fit or
centre) can be reviewed by opening the regenerated PNGs — no
device or emulator needed. The PNGs are **not committed**: the
`screenshots/` directory is git-ignored (this directory's
`.gitignore`), so reviewing a new capture means opening the
images (or comparing against the previous capture), not reading
a `git diff`. In CI the captures are published as the
`godot-checkers-mobile-screenshots` workflow artifact, with a
link to that artifact posted to Slack.
`project.godot` uses `window/stretch/aspect="expand"` from an
880×720 base, so the same window size is the interesting test
in both orientations:

| Directory | Window | Logical viewport (expand) |
|---|---|---|
| `screenshots/mobile-1080x2400/` | 1080×2400 portrait (20:9 phone) | 880×1955 (width kept, height expands) |
| `screenshots/mobile-2400x1080/` | 2400×1080 landscape (same phone, rotated) | 1600×720 (height kept, width expands) |

Each set contains the same screens, driven by the capture
harness (`tools/capture_mobile_screenshots.gd`, which instances
the real `main.tscn` and drives it through the core's own funcs):

| File | Screen |
|---|---|
| `01-start-menu.png` | Start menu |
| `02-local-game.png` | Local game after Dark's opening move (teal last-move highlight on the from/to squares), a Light piece selected (selection ring + destination dot) |
| `03-online-popup.png` | Online popup (hosted-games list + host/join — sign-in lives on the game-select menu) |

The PNGs themselves live in the workflow artifact described
next (they used to be committed here and embedded above; they
are now generated on demand instead, and `screenshots/` is
git-ignored, so there are no committed images to embed).

### Regenerating

**On demand in CI (artifact + Slack link):** copy
`capture-godot-checkers-mobile-screenshots.yml`
into `.github/workflows/` (same filename), then run it manually
from the Actions tab ("Capture godot/checkers mobile screenshots
example") or with
`gh workflow run capture-godot-checkers-mobile-screenshots.yml`.
It is `workflow_dispatch` only, takes no inputs, captures both
default sizes with the script below, uploads them as the
`godot-checkers-mobile-screenshots` workflow artifact, and posts
the artifact link (the upload step's `artifact-url`, falling
back to the run URL) to the implement workflow's Slack channel.
That needs the `SLACK_BOT_TOKEN` repository secret; download the
artifact from the run and unzip it to review the PNGs
(`mobile-1080x2400/`, `mobile-2400x1080/` inside it).

**Locally:**

From the repository root:

```bash
godot/checkers/tools/capture-mobile-screenshots.sh
```

The script builds the extension, imports the project under
Xvfb (same container caveats as the headless smoke check),
runs the harness scene at each size above (opengl3 + Dummy
audio, sized Xvfb screen when headless), and verifies every
PNG exists and is exactly the requested pixel size. Optional
environment: `SCREENSHOT_SIZE=720x1280` to capture a single
custom size instead of the default pair (output then goes to
`screenshots/mobile-<size>/`), `SCREENSHOT_DIR=<dir inside
godot/checkers/>` with a single size, `GODOT=<binary>`,
`SCREENSHOT_TIMEOUT=<seconds per run, default 120>`.

The captures are deterministic and offline by construction:
the harness shows the online popup directly instead of via
`show_popup()` (which would query Firebase for the
hosted-games list — hence the empty list in the shots), and
pins the autogenerated game name to "Brave Harbor" (it is
random per run in the real game and would make every
regeneration differ). The output lands in the git-ignored
`screenshots/` tree, so `git status` stays clean — review the
PNGs by opening them (locally, or from a downloaded workflow
artifact). Re-running the script with no code changes should
produce byte-identical PNGs; if it does not, something
rendering-relevant changed — compare against the previous
capture/artifact.

### What to look for when reviewing a regenerated set

- **Menu:** title, buttons and rules text are not clipped at
  the screen edges and no button label is truncated (the
  online-play button is the longest line; in portrait the
  buttons run edge-to-edge).
- **Board:** the whole 8×8 board and all pieces are on
  screen; the HUD turn/counts line, the hint text below the
  board (it wraps — watch for a lone orphan word) and the
  top-right **Main menu** button do not overlap the board or
  each other; the selected piece's ring and destination
  dots/rings are visible, and the teal last-move highlight
  frames the source/destination squares of the move just made
  (distinct from the gold selection ring).
- **Online popup (all of `03`–`05`):** Close, the status line
  and both Host/Join buttons are visible in every shot
  (pinned outside the scroll area); at landscape size the
  scrollbar thumb moves between `03` and `04`/`05`, proving
  the form scrolls and the sign-in fields and the sign-up
  confirm field are actually reachable; fields/buttons stay
  full-width and nothing is squeezed or cut off at the edges.
  The password placeholder renders as dots and the **Show
  password** checkbox sits right below the password fields in
  the `04`/`05` shots.

### Current baseline observations

The last captured set (the one that was committed before the
PNGs stopped being committed; regenerate to get a fresh copy)
is the baseline these checks compare against. As of this
writing it shows (noting, not fixing — restyling the
fixed-position board/HUD for expanded aspect ratios is a
separate change):

- **Portrait:** nothing is clipped, but the board, HUD and
  menu content are laid out for the 880×720 base size, so in
  the expanded 880×1955 logical viewport the board sits at
  the top (with the hint text wrapping to three lines,
  ending in a lone "menu") and the lower ~60% of the screen
  is empty background; the menu is vertically centred with
  large empty areas above and below.
- **Landscape:** the menu centres and fits well. The board
  keeps its fixed (184, 96) position, so it sits left of
  centre in the expanded 1600-wide viewport with the right
  half of the screen empty, and the Main menu button is at
  the far right edge, away from the board.
- **Online popup:** fits without scrolling in portrait (all
  fields, including sign-up confirm, visible at once);
  scrolls correctly in landscape with header/status/Host/
  Join pinned, as intended by the mobile rework.
