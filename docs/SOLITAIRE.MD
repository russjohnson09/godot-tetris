# Solitaire — Variants

This document describes the solitaire family of games in this repository, their rules, and how they are implemented.

## Overview

Solitaire is a one-player card game. The goal is to remove all cards from the tableau by assembling complete sequences (King down to Ace) and discarding them. Two standard 52-card decks form each game (104 cards total).

### Suit Grouping Variants

The core exposes a `SuitGrouping` configuration:

| Mode | Description |
|---|---|
| **Four** (default) | Each suit is its own group (classic rules). |
| **Two** | Red suits (Hearts, Diamonds) form one group; black suits (Spades, Clubs) form another. |
| **One** | All cards form a single group. |

These correspond to classic Spider, "Spider 2 Suit", and "Spider 1 Suit" variants.

## Games Covered

| Game | Link to Rules / Details |
|---|---|
| Klondike Solitaire | [docs/KLONDIKE_SOLITAIRE_RULES.MD](docs/KLONDIKE_SOLITAIRE_RULES.MD); details: [rust/klondike/README.MD](rust/klondike/README.MD) |
| Pyramid Solitaire | [rust/pyramid/README.MD](rust/pyramid/README.MD) |
| Golf Solitaire | [rust/golf/README.MD](rust/golf/README.MD) |
| Golf — Kid-Friendly | [rust/golf_kids/README.MD](rust/golf_kids/README.MD) |
| Tripeaks Solitaire | [rust/tripeaks/README.MD](rust/tripeaks/README.MD) |
| Spider Solitaire | [docs/SPIRAL_SOLITAIRE_RULES.MD](docs/SPIRAL_SOLITAIRE_RULES.MD); implementation in `spider_solitaire_core` |
| Canasta | [rust/canasta/README.MD](rust/canasta/README.MD) |
| Chess | [rust/chess/README.MD](rust/chess/README.MD) |
| Chinese Checkers | [rust/chinese_checkers/README.MD](rust/chinese_checkers/README.MD) |

## Moves

- **Dealing**: A stock deal gives one card to each of the 10 columns; those cards turn face-up.
- **Moving runs**: Only the top portion (`start..`) of a column can be moved. A run moves if every card is face-up, all belong to the same suit group, and ranks strictly decrease (K → Q → … → A).
- **Runs may be broken**: any suffix of a valid run may be moved, leaving earlier cards in place.
- **Placement**: A run may go onto a different column only if that column's top card has rank exactly one higher than the run's bottom card. Suit/color do not matter.
- **After removal**: If a face-down card becomes top of the source column, it turns face-up automatically.

## Completing Suit Sequences

After a run move, any column whose top 13 cards form a complete suit sequence (same suit group, K–A) is removed automatically. This exposes the next card, which is turned face-up if it was face-down.

## Win & Loss

- **Win**: no cards remain in the tableau and the stock is empty.
- **Loss**: no legal moves remain when the game cannot continue.

## Implementation Notes

- `spider_solitaire_core` holds all rules: `SpiderGame`, `SpiderMove::{DealStock, MoveRun}`, `SuitGrouping`, `SpiderConfig`, undo (`SpiderGame::undo`).
- The app (`spider_solitaire_app`) only translates input into core API calls (click stock zone = deal, click column = select run, click destination column = move).
- Keys: `space` or `d` deals from stock, `u` undoes last move, `r` starts new game, `q` or `Esc` quits.
- To refresh SVG cards, run `cargo run --manifest-path rust/klondike/Cargo.toml -p klondike_update_cards`.

## Sources

- Wikipedia, "Spider (solitaire)" — <https://en.wikipedia.org/wiki/Spider_(solitaire)>
- Bicycle Cards, "How to Play Spider Solitaire" — <https://www.bicyclecards.com/how-to-play/spider-solitaire>
- "The Penguin Book of Card Games" by David Parlett (1987)
- "The Playing Card Kit" by Richard Craze and Simon (1995)
