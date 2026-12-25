# Spider Solitaire Rules

This document describes how the Spider Solitaire game is played, both for
the standard rules and for how this repository's implementation
(`rust/spider_solitaire`) models them. The rules below were checked against
the code in `rust/spider_solitaire/core` (display-independent game logic)
and the front-end in `archive/rust/spider_solitaire/app`.

## 1. The game in brief

- Spider is a solitaire game played with a double pack (two standard
  52-card decks).
- It is a one-player game. Its name comes from a spider's eight legs:
  there are eight suits to complete before the game is won.
- The goal is to remove all cards from the table by assembling complete
  13-card suit sequences (a King down to an Ace) and discarding them.

## 2. Equipment and setup

- **Decks:** two standard 52-card decks (104 cards total).
- **Suits:** Spades, Hearts, Diamonds, Clubs (Hearts and Diamonds are red).
- **Ranks:** Ace (1) through King (13).
- **Initial deal:** 10 tableau columns.
  - Columns 0-3 receive 6 cards each.
  - Columns 4-9 receive 5 cards each.
  - Only the top card of each column is face-up; the rest are face-down.
  - The remaining 50 cards form the stock (face-down).

## 3. Moves

### 3.1 Dealing from the stock

- A stock deal is legal only when the stock holds at least 10 cards and no
  tableau column is empty (the standard rule that a redeal may not be made
  while any column is empty).
- A deal gives one card to each of the 10 columns, and those cards are
  turned face-up.

### 3.2 Moving runs

- Only the top (suffix) portion of a column can be moved: a move takes the
  run `start..` (from index `start` to the top of column `src`) out of that
  column.
- A run is movable only if all of the following hold:
  - every card in the run is face-up;
  - all cards in the run belong to the same suit group (see section 5);
  - the ranks strictly decrease by one between consecutive cards
    (King, Queen, ..., Ace).
- A run may be broken: any suffix of a valid run may be moved, leaving the
  earlier cards of the source column in place.
- A run may be placed only on a different column, and only if that column
  is empty or its top card has a rank exactly one higher than the rank of
  the run's bottom card. Suit and color of the destination top card do not
  matter.
- After a run is removed from a column, if a face-down card is now on top
  of that column, it is turned face-up (it becomes available).

### 3.3 Completing suit sequences

- After a run move, any column whose top 13 cards form a complete suit
  sequence (same suit group, King down to Ace) has that sequence removed
  automatically.
- Removing a sequence exposes the card below it, which is turned face-up
  if it was face-down.

## 4. Win and loss

- **Win:** no cards remain in the tableau and the stock is empty.
- **Loss:** the game is lost when it is not won and no legal moves remain.

## 5. Suit grouping variants (implementation)

The core exposes a `SuitGrouping` configuration:

- `Four` (default): each of the four suits is its own group (classic rules).
- `Two`: red suits (Hearts, Diamonds) form one group; black suits
  (Spades, Clubs) form another.
- `One`: all cards form a single group.

These correspond to the classic Spider, "Spider 2 Suit", and "Spider 1
Suit" variants.

## 6. This implementation

- `spider_solitaire_core` holds all rules: `SpiderGame`,
  `SpiderMove::{DealStock, MoveRun}`, `SuitGrouping`, `SpiderConfig`,
  and undo (`SpiderGame::undo`).
- The app (`spider_solitaire_app`) only turns input into core API calls:
  click the stock zone to deal, click a column to select a run, click
  another column to move it there.
- Keys: `space` or `d` deals from the stock, `u` undoes the last move,
  `r` deals a new game, `q` or `Esc` quits.
- Implementation notes:
  - `new_deck()` returns a single 52-card pack. A complete game needs two
    decks, so build it with `SpiderGame::new_from_deck` from a doubled
    deck (e.g. `new_deck()` twice). `SpiderGame::new_game` builds the
    doubled deck itself.
  - Dealing from an explicit deck (and from the stock) takes cards from
    the end of the vector, so the vector's last element is dealt first.
  - Scoring is not implemented.

## 7. Sources

The rules above were checked against the following internet sources
(searched for actual sources and cited here):

- Wikipedia, "Spider (solitaire)":
  <https://en.wikipedia.org/wiki/Spider_(solitaire)>
- Bicycle Cards, "How to Play Spider Solitaire"
  (<https://www.bicyclecards.com/how-to-play/spider-solitaire>, the
  "Bicycle Official Rules of Card Games" by Joli Quentin Kansil, 1999).
- "The Penguin Book of Card Games" by David Parlett (1987), cited by
  Wikipedia.
- "The Playing Card Kit" by Richard Craze and Simon (1995), cited by
  Wikipedia.
