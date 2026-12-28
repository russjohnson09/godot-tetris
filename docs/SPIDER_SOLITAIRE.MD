# Spider Solitaire — Feature Spec

Audience: human developers and coding agents. This document is the
single source of truth for how Spider Solitaire is put together across
the layers of this repo. Rules themselves live in
`rust/spider_solitaire/docs/SPIDER_SOLITAIRE_RULES.MD`; the core API
reference lives in `rust/spider_solitaire/docs/CORE_GUIDE.MD`. This
spec covers the **integration contract** — what each layer owns, what
crosses each boundary, and the interaction/state rules — so changes
can be made without re-deriving the design.

## 1. Architecture

```mermaid
flowchart LR
    subgraph core["rust/spider_solitaire/core<br/>(spider_solitaire_core)"]
        G["SpiderGame<br/>stock, tableau[10],<br/>moves_made, passes_used, seed, history"]
        M["SpiderMove<br/>DealStock | MoveRun{src,start,dest}"]
        G --> M
    end

    subgraph ext["godot/board_games_godot3/rust<br/>(SpiderCore GDNative node)"]
        S["SpiderCore<br/>owns SpiderGame + Selection<br/>emits signals, exposes #[method]s"]
    end

    subgraph godot["godot/board_games_godot3/spider/"]
        B["board.gd / board.tscn<br/>input routing, layout, HUD"]
        T["tableau.gd + tableau_pile.gd<br/>column layout, card nodes"]
        C["card.gd / card.tscn<br/>one card face"]
        ST["stock.gd<br/>stock click target"]
        SP["sound_player.gd"]
    end

    core -->|"SpiderMove / queries"| ext
    ext -->|"board_changed, game_over(won)"| godot
    B --> T
    B --> C
    B --> ST
    B --> SP
```

Responsibility split (do not blur it):

| Layer | Owns | Must never do |
|---|---|---|
| `core` | All rules, state, undo history, seeded shuffle | Know about Godot, scenes, or input |
| `board_games_godot3`'s spider module (`SpiderCore`) | Game lifecycle (`new_game`), click→move translation (selection model), end-of-game detection | Render anything; read GDScript |
| `godot/board_games_godot3/spider` GDScript | Layout, card textures, highlights, HUD labels, seed panel, game-over overlay, sounds, scene navigation | Re-implement rules or mutate `SpiderGame` directly |

`SpiderCore` is a `Node` added to `board.tscn` (the board script looks
for a child named `SpiderCore` and calls `bind_core`). All GDScript
access goes through `#[method]` calls and `board_changed` /
`game_over(won)` signals — see §3 for the full contract.

## 2. Game flow

```mermaid
stateDiagram-v2
    [*] --> Dealing: new_game(seed)
    Dealing --> InPlay: board_changed
    InPlay --> Selected: pick_tableau(pile, index) on valid run
    Selected --> InPlay: drop succeeds, or clear/stock/undo
    Selected --> Selected: drop fails, selection kept
    InPlay --> DealingStock: click_stock when can_deal_stock
    DealingStock --> InPlay: board_changed
    InPlay --> GameOver: is_won or is_lost, game_over once
    GameOver --> Dealing: new_game via Again button
    GameOver --> [*]: menu to game_select.tscn
    InPlay --> InPlay: undo, clears selection
```

Key transitions:

- **Pick up**: `pick_tableau(pile, index)` succeeds only when cards
  `index..` of column `pile` form a valid movable run (face-up, same
  suit group, strictly descending — `SpiderGame::is_valid_run`).
  Picking the same run again toggles the selection off; picking a
  different run replaces it.
- **Drop**: while a selection exists, any click on a tableau card or
  empty column slot calls `drop_on_tableau(dest)` first. On success the
  selection clears and `board_changed` fires; on failure the selection
  is **kept** so the player can try another column.
- **Stock**: `click_stock()` deals one face-up card to each of the 10
  columns. Legal only when `can_deal_stock()` — stock ≥ 10 cards and no
  empty column. A deal also clears any pickup and counts as a pass.
- **Undo**: `undo()` restores the last snapshot (stock, tableau, move
  and pass counters). It clears the selection and re-arms the
  `game_over` signal if the player undoes out of an end position.
- **End of game**: `game_over(won)` fires exactly once per end state.
  `is_won` = tableau empty and stock empty; `is_lost` = not won and no
  legal moves. Undoing back into play re-arms it.

## 3. `SpiderCore` GDScript contract

Node path: child of the board root named `SpiderCore`
(`get_node_or_null("SpiderCore")` in `board.gd`). Source:
`godot/board_games_godot3/rust/src/spider.rs`.

### Signals

| Signal | Args | Meaning |
|---|---|---|
| `board_changed` | — | Positions or selection changed; scenes must rebuild all visuals from the query funcs. Emitted after every mutation and on selection toggle. |
| `game_over` | `won: bool` | Deal ended. Fires once per end state. |

### Functions

| `#[method]` | Returns | Notes |
|---|---|---|
| `new_game(seed: int)` | — | `seed == 0` → random seed from system clock; otherwise deterministic. Resets selection/end state. |
| `click_stock()` | `bool` | Deals stock→tableau if legal. |
| `undo()` | `bool` | Reverses last move; clears selection. |
| `pick_tableau(pile, index)` | `bool` | Picks up run `index..` of column `pile` if it is a valid movable run. Toggles off on repeat pick. |
| `has_selection()` | `bool` | |
| `get_selection()` | `Dictionary` | `{"kind": "tableau"\|"", "pile": int, "start": int}`. `pile`/`start` are `-1` when nothing is picked. `kind` is `"tableau"` or `""` — there is currently only one selectable source kind. |
| `drop_on_tableau(dest)` | `bool` | Drops the picked run on column `dest`. Returns `false` (selection kept) if illegal or `dest` == source column. |
| `clear_selection()` | — | Cancels pickup. |
| `is_won()` / `is_lost()` | `bool` | |
| `get_moves_made()` | `int` | |
| `get_seed()` | `int` | Current deal's seed, or `-1` if the position didn't come from a seeded shuffle. |
| `can_draw_stock()` | `bool` | Whether `click_stock()` would succeed now. |
| `stock_count()` | `int` | Cards remaining in stock. |
| `tableau_len(pile)` | `int` | Cards in column `pile` (0–9). |
| `tableau_card(pile, index)` | `Dictionary` | Card info or empty dict. Fields: `rank` (1–13), `suit` (index), `suit_name`, `face_up`, `svg` (filename under `res://assets/cards/`), `label`, `is_red`. Index 0 = bottom of pile. |
| `can_undo()` | `bool` | `moves_made > 0` (equivalent to non-empty history). |

### Conventions GDScript must follow

- Never cache card data across frames; `board_changed` means
  re-query everything (`refresh()` in `board.gd` is the pattern).
- Click routing order in `_on_tableau_card_input`: if a selection
  exists, try `drop_on_tableau` **first**, then `pick_tableau`.
  This lets a click on a card simultaneously drop a carried run or
  start a new pickup.
- Play `sound_player.play_place()` only when a core call returned
  `true` (an actual move/deal happened).
- Face-down cards are clickable too — they forward their index so the
  board can treat the tap as a drop attempt; the core rejects invalid
  picks, so no extra guarding is needed in GDScript.

## 4. Scene/script inventory

| Path | Role |
|---|---|
| `godot/board_games_godot3/spider/board.tscn` + `board.gd` | Root `Control`. Owns `SpiderCore` child, top bar (New Game / Undo / Seed / Moves / Stock labels), `SeedPanel`, `GameOver` overlay, `SoundPlayer`, and the `Tableau`/`Stock` children. Routes all input to core calls. |
| `godot/board_games_godot3/spider/tableau.tscn` + `tableau.gd` | Row of 10 `TableauPile`s; owns shared card size and row step so card rows align across columns. Emits `card_input(event, pile, index)` and `slot_input(event, pile)` upward. |
| `godot/board_games_godot3/spider/tableau_pile.gd` | One column: invisible `HitArea` (drop target for empty space), `Slot` placeholder shown when empty, and `card.tscn` children positioned by `index * row_step`. `tool` so the editor preview renders piles. `setup(pile_index)` assigns the face-down back pattern `Back0N.svg` cycling per pile. |
| `godot/board_games_godot3/spider/card.tscn` + `card.gd` | One card face; `setup(info: Dictionary, back: String)` renders front (`svg` field) or back. `set_highlighted(bool)` marks picked runs. |
| `godot/board_games_godot3/spider/stock.tscn` + `stock.gd` | Stock pile visual + click forwarding; `set_state(can_draw, count)` drives appearance/label. |
| `godot/board_games_godot3/spider/sound_player.gd` | Thin wrapper over the shared sound player; currently `play_place()`. |
| `godot/board_games_godot3/spider/tests/test_spider.gd` | Headless `SceneTree` test — see §6. |

Card assets: `godot/board_games_godot3/assets/cards/` (`*.svg` faces named by
`Card::svg_filename`, `Back01.svg`–`Back04.svg` for pile backs).

## 5. Edge cases & invariants

- **Seed semantics**: `new_game(0)` = random; any other int =
  deterministic deal. The seed panel's empty/non-numeric input parses
  to `0`, i.e. random — that is intentional. `get_seed()` returns the
  actual seed used so the HUD can show "Seed: N" for reproducible deals.
- **Undo during selection**: `undo()` clears the selection in
  `SpiderCore` (GDScript never sees a stale pickup).
- **Drop on source column**: `drop_on_tableau` rejects `dest == src`
  before touching the core; the core's `can_place` also rejects it.
- **Completed sequences**: the core removes 13-card King→Ace runs
  automatically inside `move_run` (not on stock deals — deals can't
  complete a sequence). Multiple stacked sequences in one column are
  removed in a loop.
- **`is_lost` vs `can_deal_stock`**: a board with no run moves but a
  legal stock deal is *not* lost; `legal_moves()` includes
  `DealStock`.
- **Suit grouping**: `SpiderCore::new_game` hardcodes
  `SuitGrouping::Four`. The core supports `Two`/`One` and
  `new_one_suit_game`, but **no Godot path exposes them yet** — if a
  difficulty selector is added, this is the seam to extend (config is
  fixed at construction; undo history does not snapshot config).
- **`can_undo`** is `moves_made > 0`; history depth equals
  `moves_made` because every applied move pushes exactly one snapshot
  and `undo` pops one.

## 6. Verification

Test (house style, `extends SceneTree`, exit 0/1; Godot 3 has no
`--headless`, so run under `xvfb-run`):

```bash
# one-time per project
xvfb-run -a godot3 --editor --quit --path godot/board_games_godot3

# run the spider test
xvfb-run -a godot3 --path godot/board_games_godot3 -s res://spider/tests/test_spider.gd --audio-driver Dummy
```

Core tests:

```bash
cargo test --manifest-path rust/spider_solitaire/Cargo.toml -p spider_solitaire_core
```

When changing the `SpiderCore` contract, update `test_spider.gd` in the
same change — it drives the real `board.tscn` and asserts on the query
methods, so contract drift fails loudly.

## 7. Open items

- `rust/spider_solitaire/TODO.MD`: tableau column alignment (first 4
  columns sit lower) and better use of vertical space.
- No keyboard shortcuts (undo/new game) — mouse-only today.
- Suit-grouping variants (`Two`, `One`) unreachable from Godot.
- Suit-grouping variants (`Two`, `One`) unreachable from Godot 3.

## 8. Prototyping & interactive docs

GitHub markdown cannot run JavaScript or render iframes — everything
below is what *does* render natively on github.com:

| Technique | Interactive? | Use for |
|---|---|---|
| ` ```mermaid ` fenced blocks | No (static render) | State machines, flows, entity diagrams — used throughout this doc. Supports `stateDiagram-v2`, `flowchart`, `sequenceDiagram`, `gantt`. Links inside diagrams are unreliable on GitHub. |
| `<details><summary>` blocks | Yes (expand/collapse) | Hiding long tables, alternative designs, verbose API dumps. |
| Committed PNG/SVG via relative path `![](path)` | No | Screenshots of the running game (`godot --path ... ` capture or the repo's screenshot tooling in `build-scripts/`). SVGs render; scripts inside them are stripped. |
| Links to external prototypes | Yes (off-site) | A throwaway HTML/JS mock or an Observable notebook linked from the doc — GitHub won't embed it, but a link is fine for "click to try". |
| `geojson`/`topojson`/`stl` fences | Yes | Interactive maps / 3D models — not relevant to solitaire, listed for completeness. |

For *game* prototyping specifically, prefer the existing front-ends
over doc-embedded widgets: `spider_solitaire_app` (ggez) and
`app/src/tui_main.rs` (terminal) exercise the same core without any
Godot build, and `godot/board_games_godot3` is the real target UI. A spec
change should be validated against `cargo test -p spider_solitaire_core`
first (fast, no display), then the Godot 3 smoke test, then a manual
run.
