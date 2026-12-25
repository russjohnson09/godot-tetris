# Spider Solitaire Core Guide

This document provides a high‑level overview of the **display‑independent** core logic for Spider Solitaire
(`rust/spider_solitaire/core`).  The front‑ends (ggez app, TUI, Godot GDExtension, etc.) only need to call
the public API defined here; all rules, state, and undo/redo are owned by this crate.

## 1. Crate layout

```
rust/spider_solitaire/
├── core/          spider_solitaire_core — pure game logic, no GUI dependencies
│   ├── src/card.rs       Card, Suit (rank 1‑13, face_up, svg_filename)
│   ├── src/shuffle.rs    ordered deck + seeded SplitMix64 shuffle
│   ├── src/game.rs       SpiderGame, SpiderMove, deal/run rules, undo
│   └── src/lib.rs        public exports
├── app/            spider_solitaire_app — ggez 0.10 front‑end (binary)
└── docs/           design & rules documents
```

The crate follows the repository‑wide pattern: **core** owns the rules, **app** (or any other front‑end)
translates user input into core API calls.

## 2. Adding the dependency

In a Cargo workspace that already contains `rust/Cargo.toml`, the core crate is a member:

```toml
# rust/Cargo.toml (workspace root)
[workspace]
members = [
    "spider_solitaire/core",
    # ... other crates
]
```

If you are starting a new project that depends on the core logic, add:

```toml
[dependencies]
spider_solitaire_core = { path = "/path/to/godot-tetris/rust/spider_solitaire/core" }
```

Then `cargo build` / `cargo test` from the workspace root will compile it.

## 3. Public API surface

The crate re‑exports the most useful types and functions from `lib.rs`.  The canonical import is:

```rust
use spider_solitaire_core::{
    Card, Suit, SuitGrouping,
    SpiderConfig, SpiderGame, SpiderMove,
    NUM_TABLEAU, SEQ_LEN,
    new_one_suit_game, new_deck, shuffle_deck,
};
```

### 3.1 Types

| Type | Description |
|------|-------------|
| `Suit` | The four suits: `Spades`, `Hearts`, `Diamonds`, `Clubs`. `Hearts` and `Diamonds` are red. |
| `Card` | Holds `rank: u8 (1‑13)`, `suit: Suit`, `face_up: bool`. |
| `SuitGrouping` | Controls which cards count as the same suit for validity. Variants: `Four` (default), `Two`, `One`. |
| `SpiderConfig` | Configuration struct with a single field `suit_grouping: SuitGrouping`. |
| `SpiderGame` | Main game state: `config`, `stock`, `tableau[10]`, `moves_made`, `passes_used`, `seed`, `history`. |
| `SpiderMove` | Enum of legal actions: `DealStock`, `MoveRun { src, start, dest }`. |
| `NUM_TABLEAU` | Constant `10` – number of tableau columns. |
| `SEQ_LEN` | Constant `13` – number of cards in a complete suit sequence (King‑down‑to‑Ace). |

### 3.2 Core functions

| Function | Signature | What it does |
|----------|-----------|--------------|
| `new_deck()` | `-> Vec<Card>` | Returns a fresh unshuffled 52‑card deck (one suit × 13 ranks). |
| `shuffle_deck(deck: &mut [Card], seed: u64)` | shuffles the deck in‑place using a deterministic SplitMix64 RNG seeded by `seed`. |
| `new_game(config: SpiderConfig, seed: u64) -> SpiderGame` | Creates a new game with a **double** deck (104 cards). 54 cards go to the tableau, 50 become the stock. |
| `new_from_deck(config: SpiderConfig, deck: Vec<Card>) -> SpiderGame` | Deals a given deck into the tableau / stock. The deck is consumed from the **end** (last element dealt first). |
| `empty(config: SpiderConfig) -> SpiderGame` | Returns an empty layout with the given config, no cards dealt. |
| `new_one_suit_game(seed: u64) -> SpiderGame` | **One‑suit variant** – creates a game with a **single** 52‑card deck and `SuitGrouping::One`. Useful for the “Spider One Suit” variant. |
| `is_valid_run(&self, src: usize, start: usize) -> bool` | Checks that the suffix `start..` of column `src` is a valid movable run: all face‑up, same suit group, strictly descending consecutive ranks. |
| `can_place(&self, src: usize, start: usize, dest: usize) -> bool` | Checks that the run can be placed on destination column: destination empty **or** its top card is one rank higher than the run’s bottom card. |
| `legal_moves(&self) -> Vec<SpiderMove>` | Returns all legal moves for the current state (stock deal if possible, plus any valid run moves). |
| `apply_move(&mut self, mv: SpiderMove) -> bool` | Applies a move if legal, recording it in the undo history. |
| `undo(&mut self) -> bool` | Reverts the last move (stock deal or tableau move). |
| `is_won(&self) -> bool` | `true` when no cards remain in the tableau and the stock is empty. |
| `is_lost(&self) -> bool` | `true` when the game is not won and there are no legal moves remaining. |
| `can_deal_stock(&self) -> bool` | `true` when the stock has at least `NUM_TABLEAU` cards and no tableau column is empty (the standard redeal rule). |
| `process_completions(&mut self)` | After a move, automatically removes any complete 13‑card suit sequences from the tableau. |

### 3.3 Game flow (typical usage)

```rust
use spider_solitaire_core::*;

// 1. Create a default (four‑suit) game with a seed for reproducibility
let config = SpiderConfig::default();               // suit_grouping = SuitGrouping::Four
let mut game = SpiderGame::new_game(config, 42);

// 2. Optional: inspect the initial deal
println!("Tableau column counts: {:?}", game.tableau.iter().map(|c| c.len()).collect::<Vec<_>>());
println!("Stock size: {}", game.stock.len());

// 3. Game loop (pseudo‑code)
while !game.is_won() && !game.is_lost() {
    // — handle user input, produce a SpiderMove —
    let mv = player_move;   // e.g. parsed from clicks/keys

    // 4. Apply the move (it returns false if illegal, but the UI should only propose legal moves)
    if game.apply_move(mv) {
        println!("Move applied. Total moves: {}", game.moves_made);
    }

    // 5. optionally deal stock when no run moves are available
    if game.legal_moves().is_empty() && game.can_deal_stock() {
        game.apply_move(SpiderMove::DealStock);
    }
}

// 6. Check result
if game.is_won() {
    println!("🎉  You win after {} moves!", game.moves_made);
} else {
    println!("💀  No legal moves left. Cards in play: {}", game.cards_in_play());
}
```

### 3.4 Suit‑grouping variants

The core defines three `SuitGrouping` values that control how suits are judged for sequence validity:

| Variant | Behaviour |
|---------|-----------|
| `Four` (default) | Each of the four suits is its own group.  A run may only contain cards of the **exact same suit**.  This is the classic Spider rules. |
| `Two` | Red suits (`Hearts`, `Diamonds`) form one group; black suits (`Spades`, `Clubs`) form another.  A run may mix any reds together or any blacks together. |
| `One` | All cards belong to a single group.  Any descending consecutive run is valid regardless of suit.  This is the **Spider One‑Suit** variant. |

The grouping is accessed via `game.config.suit_grouping` and used by `is_valid_run` and `process_completions`.

### 3.5 Undo / redo

Every legal move (`apply_move`) records a snapshot of the full state (stock, tableau, move count, passes) on an internal history stack.  `undo()` pops the last snapshot and restores the game state.  The history is unlimited; you can call `undo()` repeatedly until the stack is empty.

### 3.6 Helpful utility functions (already tested)

- `cards_in_play(&self) -> usize` – total cards still on the tableau plus stock.
- `face_up_count(&self) -> usize` – how many tableau cards are face‑up.
- `svg_filename(&self) -> String` (on `Card`) – returns the file name for a card’s SVG asset (e.g. `Ace_of_Spades.svg`).  Useful for the front‑end rendering pipeline.

## 4. Testing

All core logic is unit‑tested.  Run the test suite from the repository root:

```bash
cargo test --manifest-path rust/Cargo.toml -p spider_solitaire_core
```

The test file `rust/spider_solitaire/core/tests/game_tests.rs` includes examples of:

- Creating games with different config variants.
- Verifying valid/invalid runs under each `SuitGrouping`.
- Confirming that completed sequences are removed.
- Testing the new one‑suit variant (`new_one_suit_game`).

## 5. References

- Full rules reference: `docs/SPIRAL_SOLITAIRE_RULES.MD` (initial deal, moving runs, completing sequences, win/loss conditions).
- Implementation notes are embedded in the source (`game.rs` doc comments, `shuffle.rs` comments).
- The front‑end (`spider_solitaire_app`) translates user clicks/keys into the `SpiderMove` API; see `archive/rust/spider_solitaire/app/src/main.rs` for the ggez implementation.
