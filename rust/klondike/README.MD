# Klondike Solitaire

A playable Klondike Solitaire game built as a small Rust workspace.
The rules state lives in a display-independent core crate
(`klondike_core`); the ggez app (`klondike_app`) only renders that
state and translates clicks/keys into core API calls. This mirrors
the layout used by `rust/openrouter_chat` (`core` + `app`).

## Screenshot

![Klondike Solitaire fresh deal](screenshots/klondike.png)

Regenerate all ggez game screenshots with
`build-scripts/capture-ggez-screenshots.sh` from the repository
root (see `docs/SCREENSHOTS.MD`).

Rules follow `docs/KLONDIKE_SOLITAIRE_RULES.MD` at the repository root:
seven tableau piles, four Ace→King foundations, stock/waste with
draw-1 or draw-3, optional pass limits, optional foundation retreat,
and win/loss detection.

## Layout

```
rust/klondike/
├── Cargo.toml        workspace (core + app + update_cards)
├── core/             klondike_core — pure game logic, no dependencies
│   ├── src/card.rs       Card, Suit (rank 1–13, face_up, svg_filename)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   ├── src/game.rs       KlondikeGame, GameConfig, Source, move rules, undo
│   ├── src/ai.rs         Autoplay — simple greedy autoplay AI (see below)
│   ├── src/seeds.rs      rate_seed/SeedRating — score deals by autoplay result (see below)
│   ├── src/bin/find_easy_seeds.rs  CLI that scans a seed range for easy deals
│   ├── src/fun_facts.rs  FUN_FACTS + seeded random_fun_fact pick for the startup fact
│   ├── tests/game_tests.rs   23 integration tests over hand-built positions
│   ├── tests/autoplay_tests.rs  11 tests: wins, reveals, cycle detection, determinism
│   ├── tests/seed_rating_tests.rs  2 tests: rating score invariant, known-winnable seed
│   └── tests/fun_fact_tests.rs  3 tests: fact list hygiene, seeded-pick determinism/variety
├── app/              klondike_app — ggez 0.10 front-end (binary: klondike)
│   ├── src/main.rs       input handling (drag-and-drop, click-select-click, double-click, keys) + win jingle via ../soundboard
│   ├── src/layout.rs     board geometry and hit testing
│   ├── src/win_animation.rs  "you won" foundation-card takeoff/bounce/trail animation state
│   ├── src/render.rs     card/pile/status drawing on a ggez Canvas (classic + four-color deck styles)
│   └── (tests)           tray layout, deck style, and every card maps to an existing SVG
└── update_cards/     klondike_update_cards — CLI that refreshes godot/board_games_godot3/assets/cards/ (binary: klondike_update_cards)
    ├── src/main.rs       parses docs/ASSETS_USED.MD, downloads one SVG every 5 s by default, honours 429 Retry-After
    └── tests/cli_tests.rs    local-TCP-server tests: pacing, 429 retry, non-SVG rejection, dry-run
```

## Build and run

Execute all cargo commands from the repository root:

```bash
cargo build --manifest-path rust/Cargo.toml            # whole workspace (core + app + update_cards)
cargo run --manifest-path rust/Cargo.toml -p klondike_app
cargo test --manifest-path rust/Cargo.toml -p klondike_core
cargo test --manifest-path rust/Cargo.toml -p klondike_update_cards
```

No assets or fonts are required: cards are drawn as rectangles
with text labels (e.g. `AS`, `10H`, `KD`) using ggez's built-in font,
in either the classic two-color deck or the four-color deck
(see "Deck colors" below).

Headless smoke test on a machine without a display/audio device
(software Vulkan + dummy ALSA + virtual framebuffer):

```bash
ALSA_CONFIG_PATH=<asoundrc-with-null-pcm> \
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
xvfb-run -a cargo run --manifest-path rust/Cargo.toml -p klondike_app
```

## Updating the card SVGs

The `klondike_update_cards` binary refreshes the 52 SVGs in
`godot/board_games_godot3/assets/cards/`. It parses the file/URL table in
`docs/ASSETS_USED.MD` (so that table stays the single source of truth
for where each card comes from) and re-downloads every card from
there:

```bash
cargo run --manifest-path rust/Cargo.toml -p klondike_update_cards
```

Run it from the repository root like the other commands; the default
asset paths are resolved from the crate location, not the current
directory. Useful options (`--help` for the full list):

| Option | Effect |
|--------|--------|
| `--dry-run` | Print what would be downloaded; touch nothing. |
| `--missing-only` | Skip cards whose SVG already exists and is non-empty — use this to resume an interrupted run. |
| `--only <name>` | Update just one card (repeatable/comma-separated, `.svg` optional), e.g. `--only Ace_of_Spades`. |
| `--delay-secs <f>` | Minimum seconds between downloads (default: **5**, so a full refresh takes at least ~4¼ minutes). |
| `--max-retries <n>` | Retries per card after the first attempt (default: 5). |
| `--timeout-secs <f>` | Per-request timeout (default: 30). |
| `--assets-dir <path>`, `--assets-used <path>` | Override the cards directory / asset table. |

Rate limiting is respected rather than fought: downloads are paced to
one card every 5 seconds by default, and an HTTP 429 response waits
out the server's `Retry-After` header (delta-seconds or HTTP-date;
Wikimedia has asked for 600 s) before retrying the same card. Wikimedia
currently rate-limits aggressively — reportedly because AI-driven
traffic has raised their server costs — so even modest bursts can earn
a long cooldown; keep `--delay-secs` at 5 or higher for bulk fetches. Without
a `Retry-After`, 429s back off exponentially from 30 s (capped at
600 s; 5xx/network errors back off from the pacing delay, capped at
60 s). If a card still returns 429 after its retries, the run aborts
with a non-zero exit instead of hammering the remaining cards — rerun
with `--missing-only` once the limit lifts. Responses are validated
as SVGs and written atomically (temp file + rename), so an error page
or a dropped connection never clobbers a good card. Exit status is
0 when every selected card is up to date, 1 if any download failed,
and 2 for argument/setup errors.

## How to play

| Action | Input |
|--------|-------|
| Draw from stock / redeal | Click the stock pile, or `Space` / `S` |
| Drag a card or run to a destination | Press a face-up tableau card, the waste top, or (with retreat on) a foundation top, move the mouse, and release over the destination pile or foundation |
| Select a card or run | Click a face-up tableau card, the waste top, or (with retreat on) a foundation top |
| Move the selection | Click the destination tableau pile or foundation |
| Send to foundation/tableau | Double-click the selection |
| Auto-finish to foundations | `A` |
| Debug: jump to one move from winning | `D` |
| Toggle autoplay AI on/off | `P` |
| Toggle deck colors (classic / four-color) | `C` |
| Undo | `U` |
| New game (same draw count) | `R` |
| New game, draw 1 / draw 3 | `1` / `3` |
| Toggle foundation retreat | `T` |
| Clear selection | `Esc` |
| Quit | `Q` |

Clicking a tableau card selects the whole valid face-up run starting
at that card, so sequences can be moved as a unit. Clicking a second
card re-selects from there if the drop fails. The status line at the
bottom shows foundation count, stock/waste sizes, move count, draw
mode, passes used, the retreat setting, whether autoplay is on and
its per-move delay in milliseconds (`0 ms` by default — see
"Autoplay AI" below), and the active deck style.

Cards can also be dragged: press a draggable card (the waste top, a
foundation top with retreat on, or a face-up tableau card — the whole
valid run above it comes along) and move the mouse more than a few
pixels; the picked-up cards then float under the pointer, fanned as
in the pile, with their originals hidden until you let go. Releasing
over a foundation or tableau pile moves the cards there if the core
rules allow it; releasing anywhere else (or on an illegal pile, or
back on the run's own pile) puts them back and clears the selection.
`Esc` cancels a drag in flight. A press released in place is still a
plain click, so click-select-click and double-click auto-move keep
working exactly as before, and clicking the stock still draws the
moment the button goes down.

On startup the app also shows a randomly chosen solitaire fun fact
(`Fun fact: ...`, in yellow under the help line, and printed to the
console) drawn from `klondike_core::FUN_FACTS`. It stays up until
the first click or key press dismisses it; starting a new game does
not bring it back or pick a new one.

## Deck colors

Pressing `C` toggles between two deck colorings (the choice is kept
across new games and is shown in the status line as `Deck: classic`
or `Deck: four-color`):

| Suit | Classic (default) | Four-color |
|------|-------------------|------------|
| Spades | black | black |
| Hearts | red | red |
| Diamonds | red | blue |
| Clubs | black | green |

In the four-color deck every suit has its own color — as in
four-color bridge and poker decks — so hearts can be told from
diamonds, and spades from clubs, without reading the suit letter.
Empty foundation placeholders use brightened versions of the suit
colors in this style so they stay readable on the green board, and
the flying cards in the win animation follow the active style too.

The style is presentation only and never changes the rules: the
core still groups hearts+diamonds as the "red" suits and
spades+clubs as the "black" suits for alternating-color tableau
builds (`Suit::is_red` in `klondike_core`), so a blue diamond still
builds on a black spade or green club and never on a heart.

Pressing `P` hands the game to the autoplay AI until it wins, gets
stuck, or you press `P` again (any click or other key also returns
control to you immediately). By default there is **no pause between
AI moves** (`0 ms`, shown in the status line as e.g. `Autoplay: on
(0 ms)`): the AI simply plays to the end of its run as fast as it
can. To pace it out — one move every N milliseconds, so you can
watch it play — set the `KLONDIKE_AUTOPLAY_DELAY_MS` environment
variable before launching, from the repository root:

```bash
KLONDIKE_AUTOPLAY_DELAY_MS=150 cargo run --manifest-path rust/Cargo.toml -p klondike_app
```

Unset, empty, or invalid values (anything that is not a whole
number of milliseconds) fall back to no delay.

Pressing `D` is a debug shortcut: it discards the current deal and
sets up a position one move from winning — 51 cards on the
foundations and only the King of Spades left, face-up on the first
tableau pile. Moving that King to its foundation (click it, then the
foundation, double-click it, press `A`, or let autoplay finish with
`P`) wins the game, which makes it easy to reach the win message
without playing a full deal. The current draw count, pass limit, and
retreat setting are preserved.

Winning plays a celebration in the spirit of the classic solitaire
animation: the 52 foundation cards take off one at a time (top card
first, round-robin across the four piles, every 60 ms), bounce
around the window under gravity leaving fading coloured trails, and
keep bouncing until you start a new game (`R`) or undo (`U`) out of
the won position. While a card is flying its foundation pile visibly
empties. The animation state lives in `app/src/win_animation.rs` as
pure, clock-free logic (`update(dt)` + accessors); `main.rs` starts
it when the game becomes won and drops it when it stops being won,
and `render.rs` only draws it. Reach it quickly with the `D` debug
shortcut above, then move the last King up (or press `A`).

Winning also plays a "you win" jingle through the shared
[`soundboard`](../soundboard) library (`rust/soundboard`): when the
win animation starts, `main.rs` calls
`Soundboard::play_you_win_jingle()` — an original 3-second gentle
C-major phrase (a G4 pickup rising to C5, a brief G5 crest, then stepping
back down to a held C5) from `soundboard`'s `notes/you_win_jingle.tsv`,
played at reduced volume with softer fades rather than the full-volume
sine beeps the other soundboard tunes use, queued asynchronously on rodio's mixer
thread so the window never freezes. It plays exactly once per entry
into the won state (undoing out of a win and winning again replays
it). The soundboard is opened once at startup and held for the app's
lifetime; on a machine with no audio output device it stays `None`
and the game simply plays silently.

## Core API sketch

```rust
use klondike_core::{Autoplay, GameConfig, KlondikeGame, Source, autoplay};

let mut game = KlondikeGame::new_game(GameConfig::default(), 42); // seeded deal
game.draw_from_stock();                                            // draw 1 / 3, or redeal
game.move_to_foundation(Source::Waste);
game.move_to_tableau(Source::Tableau { pile: 0, start: 2 }, 1);
game.auto_to_foundations();
game.undo();
let won = game.is_won();
let lost = game.is_lost();

// Debug position one foundation move from winning (51 cards up, the
// King of Spades left on tableau pile 0); preserves config when set
// on an existing game:
let mut debug = KlondikeGame::debug_one_move_from_win(GameConfig::default());
debug.move_to_foundation(Source::Tableau { pile: 0, start: 0 }); // now won
game.set_debug_one_move_from_win();

// A second debug position for exercising an "auto-finish" button:
// fully revealed, stock empty, one waste card still to place on the
// tableau — after that single move can_auto_finish() is true:
let mut endgame = KlondikeGame::debug_one_move_from_auto_finish(GameConfig::default());
endgame.move_to_tableau(Source::Waste, 0); // now can_auto_finish()
game.set_debug_one_move_from_auto_finish();

// Or let the simple AI play the whole game:
let report = autoplay(&mut game, 10_000); // { moves, won, hit_step_limit }
```

`GameConfig` defaults to the modern casual standard from the rules
doc: draw 1, unlimited passes (`pass_limit: None`), no foundation
retreat. Set `draw_count: 3`, `pass_limit: Some(n)` (maximum redeals),
or `allow_foundation_retreat: true` for stricter/relaxed variants.
Deals are reproducible from a seed, and `KlondikeGame::new_from_deck`
/ `KlondikeGame::empty` allow constructing explicit positions (used
by the tests).

Pile conventions: in every pile vector the last element is the top
card; tableau face-down cards form a prefix and flip automatically
when exposed after a move. Every successful action snapshots the
state first, so `undo()` restores the exact prior position.

## Autoplay AI

`klondike_core::Autoplay` is a deliberately simple greedy player — a
baseline for watching a game play itself and for tests, not a solver.
It picks one legal move at a time by fixed priority:

1. Tableau moves that reveal a face-down card.
2. "Safe" foundation moves (both opposite-colour foundations already
   at least `rank - 1` high, so the card is never needed as a landing
   spot again; in a fully revealed endgame every move is safe).
3. Waste-to-tableau moves.
4. Other tableau-to-tableau moves.
5. Foundation retreat moves (when the config allows retreat).
6. Drawing / redealing the stock.
7. Unsafe foundation moves, as a last resort.

Greedy play can cycle (shuffling a run back and forth, redealing
forever), so the AI remembers every position it has produced and
never revisits one — `Autoplay::play` and the `autoplay` convenience
wrapper therefore always terminate with a win, a dead end, or the
caller's step budget. Front-ends that want to show the AI at work can
step it manually with `next_move` + `apply_move`, as the ggez app
does for its `P` toggle — pacing those steps is purely a front-end
concern: the ggez app defaults to no pause between moves and reads
an optional per-move delay (in milliseconds) from the
`KLONDIKE_AUTOPLAY_DELAY_MS` environment variable.

## Finding easy seeds

`klondike_core::rate_seed(config, seed, max_steps)` deals a seed and
plays it out with the greedy autoplay AI, returning a `SeedRating`
(`won`, `moves`, `hit_step_limit`, `face_down_at_deal`, and a `score`
sort key: move count for wins, `usize::MAX` for losses — lower is
easier). It is a heuristic, not a solver: a deal the greedy player
loses may still be winnable by a human, so treat the ranking as
"seeds worth trying".

The `find_easy_seeds` binary scans a seed range and prints the top
easiest deals — wins first by fewest autoplay moves, then losses by
fewest face-down cards in the initial deal:

```bash
cargo run --manifest-path rust/Cargo.toml -p klondike_core --bin find_easy_seeds -- [start] [count] [max_steps] [top] [--draw3]
```

Defaults: seeds 1–500, a 2000-step autoplay budget, top 10, draw-1
(`--draw3` switches to draw-3 deals). A 200-seed scan takes a couple
of seconds; scale `count` as needed. Example output:

```
200 seeds scanned (1..200), 61 autoplay wins; top 10:
  seed           83  WON   moves=189   face_down_at_deal=21 step_limit=false
  seed           95  WON   moves=200   face_down_at_deal=21 step_limit=false
  ...
```

To confirm a shortlisted seed is truly winnable (not just greedy-AI
winnable), run the DFS solver `klondike_core::is_winnable` on the
dealt game — it is much more expensive per seed, which is why the
scanner uses autoplay instead.
