# Klondike Solitaire Rules

This document describes how the Klondike Solitaire game is played and how this repository's implementation (`rust/klondike`) models them.

## 1. The Game in Brief

Klondike is the classic "Solitaire" card game. The goal is to move all cards to four foundation piles, built from Ace to King by suit.

## 2. Layout

### Tableau (7 columns)

- **Column 0:** 1 face-up card, 6 face-down underneath
- **Column 1:** 1 face-up + 1 face-down, 5 face-down underneath
- **Column 2:** 1 face-up + 2 face-down, 4 face-down underneath
- **Column 3:** 1 face-up + 3 face-down, 3 face-down underneath
- **Column 4:** 1 face-up + 4 face-down, 2 face-down underneath
- **Column 5:** 1 face-up + 5 face-down, 1 face-down underneath
- **Column 6:** 1 face-up + 6 face-down, 0 face-down underneath

Only the top card of each tableau column is face-up.

### Foundations (4 piles)

- One per suit: ♠ ♡ ♢ ♣
- Built Ace → King by suit (A, 2, 3, …, K)

### Stock & Waste

- **Stock:** Remaining cards after tableau setup.
- **Waste:** Cards drawn from stock, one or three at a time (configurable via `GameConfig`).
- Unlimited passes through the stock are typically allowed unless a limit is configured.

### Reserved Cells (optional)

- Some variants allow 1–4 reserve cells for single-card storage. This repository's implementation does not use reserve cells.

## 3. Moves

### From Tableau to Foundation

- Move a valid run (King down to Ace by suit) from tableau to the matching foundation pile.

### Within Tableau

- Move a run of face-up cards from one tableau column to another.
- The run's bottom card must be one rank lower than the destination's top card, and colors must alternate (red/black).
- Only the top face-up card of a column may be moved, or a valid run starting from it.

### From Stock to Tableau/Face

- Draw from stock (1 or 3 cards depending on `GameConfig`).
- Top waste card may be moved to tableau or foundation.

### King to Empty Column

- Any King (or valid run starting with a King) may be placed in an empty tableau column.

### From Foundation to Tableau

- A foundation's top card may move back onto the tableau ("foundation retreat"), subject to the usual tableau placement rules. This is a per-front-end option — `GameConfig::allow_foundation_retreat` — off in the core's default config but enabled by the Godot 3 board (`board_games_godot3`'s klondike module).

## 4. Win Condition

- All 52 cards have been moved to the four foundation piles, each built Ace→King by suit.

## 5. How This Repository Implements It

- `klondike_core` crate holds all rules: `KlondikeGame`, `GameConfig`, `Source`, move rules, and undo (`KlondikeGame::undo`).
- `klondike_app` (ggez front-end) translates clicks/keypresses into core API calls: select a card, drag to destination, deal from stock.
- Keys: `space` or `d` deals from the stock, `u` undoes the last move, `r` deals a new game, `q` or `Esc` quits.
- AI: a simple greedy autoplay AI lives in `klondike_core/src/ai.rs`.
- Shuffle: `SplitMix64` seeded shuffle for new games.
- 23 integration tests over hand-built positions (`tests/game_tests.rs`) plus 11 autoplay tests and 3 fun-fact tests.

## 6. Sources

- Rules based on standard Klondike / Solitaire rules (see Wikipedia "Klondike" for full details).
- Bicycle Cards official rules reference.

## 7. Refreshing Card Assets

To update the card SVGs (which live in `godot/board_games_godot3/assets/cards/`):

```bash
cargo run --manifest-path rust/klondike/Cargo.toml -p klondike_update_cards
```

This binary parses `docs/ASSETS_USED.MD`, downloads one SVG every 5 seconds (honoring HTTP 429 Retry-After), and writes the files.
