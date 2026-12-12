# Solitaire (Patience) Games: Overview and Implementations

Solitaire (also called **patience** in Commonwealth usage) is a
family of card games for one player. This document inventories the
types of solitaire relevant to this repository, noting which are
implemented here and linking to authoritative rule sources.

## Implemented in this repository

### Klondike

- **Status:** Implemented (`rust/klondike/`)
- **Deck:** 52 cards
- **Rules:** See `docs/KLONDIKE_SOLITAIRE_RULES.MD`
- **References:**
  - Pagat — "Klondike": https://www.pagat.com/solitaire/klondike.html
  - Wikipedia — "Klondike (solitaire)": https://en.wikipedia.org/wiki/Klondike_(solitaire)

Klondike is the classic "Solitaire" bundled with Microsoft Windows since
1990. It uses seven tableau piles, four foundations, and a stock/waste
mechanic (draw 1 or draw 3) as documented in the rules file.

## Not yet implemented (candidates)

The games below are **not** implemented in this repository yet and
are candidates for the next solitaire implementation.

### Spider

- **Deck:** Two 52-card decks (104 cards)
- **Object:** Build descending sequences K→A in suit within the tableau,
  then remove complete sequences; clear the tableau to win.
- **References:**
  - Pagat — "Spider": https://www.pagat.com/solitaire/spider.html
  - Wikipedia — "Spider (solitaire)": https://en.wikipedia.org/wiki/Spider_(solitaire)

### FreeCell

- **Deck:** 52 cards
- **Object:** Move all cards to foundations in suit A→K using eight
  tableau columns and four free cells as temporary storage.
- **References:**
  - Pagat — "FreeCell": https://www.pagat.com/solitaire/freecell.html
  - Wikipedia — "FreeCell": https://en.wikipedia.org/wiki/FreeCell

### Pyramid

- **Deck:** 52 cards
- **Object:** Remove pairs of cards summing to 13 (K=13, Q=12, J=11,
  10, 9, ..., A=1) from a triangular pyramid and the stock.
- **References:**
  - Pagat — "Pyramid": https://www.pagat.com/solitaire/pyramid.html
  - Wikipedia — "Pyramid (solitaire)": https://en.wikipedia.org/wiki/Pyramid_(solitaire)

### Golf

- **Deck:** 52 cards
- **Object:** Move cards from the tableau to the waste pile in
  ascending/descending rank (wrap-around allowed), clearing the tableau.
- **References:**
  - Pagat — "Golf": https://www.pagat.com/solitaire/golf.html
  - Wikipedia — "Golf (card game)": https://en.wikipedia.org/wiki/Golf_(card_game)

### TriPeaks

- **Deck:** 52 cards (24 cards in three peaks, 28 in stock)
- **Object:** Clear three peaks by removing cards one rank higher or
  lower than the waste top.
- **References:**
  - Pagat — "Tri-Peaks": https://www.pagat.com/solitaire/tripeaks.html
  - Wikipedia — "TriPeaks": https://en.wikipedia.org/wiki/TriPeaks

### Canfield

- **Deck:** 52 cards
- **Object:** Build the foundation in suit starting from the rank of
  the first card dealt to the reserve; build tableau columns down
  in alternating colors.
- **References:**
  - Pagat — "Canfield": https://www.pagat.com/solitaire/canfield.html
  - Wikipedia — "Canfield": https://en.wikipedia.org/wiki/Canfield

### Yukon

- **Deck:** 52 cards
- **Object:** Build tableau columns down in suit (not alternating
  colors); any face-up card or sequence may be moved.
- **References:**
  - Pagat — "Yukon": https://www.pagat.com/solitaire/yukon.html
  - Wikipedia — "Yukon (solitaire)": https://en.wikipedia.org/wiki/Yukon_(solitaire)

## General references

- Pagat — "Solitaire / Patience" index: https://www.pagat.com/solitaire/
- Wikipedia — "Solitaire": https://en.wikipedia.org/wiki/Solitaire
- Wikipedia — "Patience (game)": https://en.wikipedia.org/wiki/Patience_(game)
- Ian Gent et al., *Solvitaire* solver studies (thoughtful-solvability estimates referenced in `docs/KLONDIKE_SOLITAIRE_RULES.MD`).
