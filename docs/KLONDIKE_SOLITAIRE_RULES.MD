# Klondike Solitaire: Rules and Variations

Klondike is the classic solitaire card game most people know as "Solitaire" — the version bundled with Windows since 1990. This document describes the standard rules, common variations, scoring systems, and strategy considerations needed to implement a faithful digital version.

## Overview

**Players:** 1  
**Deck:** Standard 52-card deck  
**Object:** Move all cards to the foundation piles in ascending order by suit, from Ace (low) to King (high).

A completed game has four foundation piles, one for each suit, each running Ace → 2 → 3 → ... → Queen → King. Tableau piles on the main board and the stock (draw pile) provide cards to build toward that goal.

## Setup

The deal creates seven tableau piles and a stock:

| Pile | Cards | Face-up? |
|------|-------|----------|
| Tableau pile 1 (leftmost) | 1 | Yes |
| Tableau pile 2 | 2 | Top card only |
| Tableau pile 3 | 3 | Top card only |
| Tableau pile 4 | 4 | Top card only |
| Tableau pile 5 | 5 | Top card only |
| Tableau pile 6 | 6 | Top card only |
| Tableau pile 7 (rightmost) | 7 | Top card only |
| Stock (draw pile) | 24 remaining | No |

Deal order matters for a physical shuffle but not for the rules state: after the deal, 28 cards are in the tableau (7 of them face-up) and 24 remain in the stock.

The four **foundation** piles start empty. They sit separately from the tableau — conventionally across the top of the layout, above the stock and the first tableau column.

## Core rules

### Foundations

- A foundation pile is built **upward in suit**: the first card played must be the Ace of that suit, followed by 2, 3, ..., Queen, King.
- Only the top card of a foundation pile may be moved (in standard play, foundations are effectively one-way: once a card goes up it usually stays; see *Foundation retreat* under Variations).
- Four completed foundations (13 cards each) = a win.

### Tableau

- Tableau piles are built **downward in alternating colors**: a red card (hearts/diamonds) may be placed only on a black card (spades/clubs) of one rank higher, and vice versa. Example: the 7♥ may be placed on the 8♠ or 8♣.
- **Any face-up sequence** that itself follows the alternating-color descending rule may be moved as a unit, even if its bottom card was originally dealt face-down. You may also move a partial sequence (a suffix of a face-up run) rather than the whole run.
- When the top card of a tableau pile is face-down and the cards above it are removed, **flip the exposed card face-up**. This is often the key bottleneck of the game.
- An **empty tableau pile** (all its cards moved away) may be filled with **any King** (face-up, with any valid sequence stacked on it). No other rank may start an empty column.

### Stock and waste

- Turn cards from the stock to the **waste** pile one (or three — see Variations) at a time.
- Only the top card of the waste is playable: it may be moved onto a foundation or a tableau pile.
- When the stock is exhausted, the waste may be turned over to become the new stock and another pass begins (subject to pass limits in some variations).
- Cards may also be moved *from* the waste *to* a tableau pile; there is no "play only from stock" restriction beyond normal build rules.

### Legal moves (summary)

At any point, a player may:

1. Move a waste card to a foundation or tableau (if legal).
2. Move a tableau top card (or a valid face-up sequence from a tableau pile) to another tableau pile (if legal) or, for a single top card, to a foundation.
3. Move a King sequence into an empty tableau pile.
4. Turn stock cards to the waste; redeal the waste as stock when the stock runs out (pass rules permitting).
5. Flip a newly exposed face-down tableau card.

Nothing else is permitted in standard Klondike. In particular: you may not build foundations downward, may not place same-color cards on each other in the tableau, may not flip stock cards directly onto the tableau without them passing through the waste, and may not split a face-up tableau sequence in a way that breaks the descending alternating-color rule within the moved portion.

### Winning

The game is won when all four foundations are complete. In digital play, the moment the last card that can legally reach a foundation is identified, many implementations auto-complete ("autofinish"/smart-move): if no face-down tableau cards remain, the stock is empty, and every remaining card can be sequenced upward without decision, the game may be auto-played to completion. Auto-finish is a presentation convenience, not a rules change — the position must already be a guaranteed win.

## Variations

Klondike has a well-known family of variants. The differences are in stock draw, pass limits, scoring, undo/deal rules, and a few movement relaxations.

### Draw 1 vs. Draw 3 ("Turn 1" / "Turn 3")

- **Draw 1 (Turn 1):** Turn one stock card at a time to the waste. Every stock card becomes playable in order. This is the easier, more forgiving standard and the default in most modern casual implementations.
- **Draw 3 (Turn 3):** Turn three stock cards at a time. Only the top of the three is playable. Cards buried two-deep in each packet are inaccessible until the cards above them in the waste are played. This is substantially harder and is the classic Microsoft default ("draw three" being the original Windows setting for its higher difficulty).

Note: with Draw 3, when you redeal the waste, the packet alignment changes depending on how many cards were played from the waste — a real strategic consideration (see Strategy).

### Unlimited passes vs. pass limits

- **Unlimited redeals:** When the stock runs out, flip the waste over and go through it again, forever. This is the usual relaxed/casual rule.
- **Limited passes:** Common limits are 1, 2, or 3 passes through the stock (i.e., the stock may be turned over a fixed number of times). Microsoft's original had a "draw 1: unlimited / draw 3: 3 passes" (and a Vegas variant with 1 pass) asymmetry. If the pass limit is exhausted and the foundations are incomplete, the game is lost.

### Vegas scoring (and "Vegas Draw")

The Las Vegas casino variant combines scoring with stricter dealing:

- **Buy in:** Start at −52 points (one point per card in the deck), or in money terms an ante of $52.
- **Scoring:** +5 points for each card moved *to* a foundation; +5 for each card moved from the waste *to* the tableau; −20 for each pass through the stock beyond the first (i.e., each redeal costs 20). Completing the game pays $500 (or +500 points).
- **Draw:** 1 card at a time, **one pass only** through the stock. No redeals.
- Because the stock money mechanic is punishing, Vegas is the hardest mainstream variant and the one used for competitive/streamed play and for "solvability" statistics quoted in the literature.

### Scoring systems (non-Vegas)

Microsoft-era scoring, still used by many digital versions:

| Action | Points |
|--------|--------|
| Waste → Tableau | 5 |
| Waste → Foundation | 10 |
| Tableau → Foundation | 10 |
| Flip a face-down tableau card | 5 |
| Foundation → Tableau | −15 |
| Each redeal of the stock | −20 (after the first pass; in Draw 1 games with unlimited passes this is often −100 in some implementations — check the target implementation) |
| Win bonus | Time-based bonus (e.g., 700,000 ÷ seconds elapsed, capped) in timed scoring |

Scores differ between implementations; a digital port should pick one scoring table and document it in-game. Undo traditionally deducts a fixed penalty (e.g., −1 per undo in some versions).

### Thoughtful Klondike ("Thinking Monkey")

A relaxed variant designed to remove unwinnable-by-luck positions:

- You may move a **King that is not the bottom card of its tableau pile** — i.e., "peek" under it — specifically, any face-up King-headed sequence may be treated as movable even if cards are stacked under it physically, by lifting the King and its sequence off regardless of what's beneath.
- Foundations may be moved *back down* to the tableau freely (retreat) at any time, not just under limited conditions.
- Unlimited stock passes.

The point is to convert "stuck due to deal order" losses into solvable puzzles; it is not a casino/competitive ruleset.

### Foundation retreat (backtracking)

Some implementations allow taking the top card of a foundation and placing it back onto the tableau (subject to normal tableau build rules, and the card must be face-up). Rulesets differ:

- **Strict (traditional/Microsoft standard):** Not allowed (or allowed only in undo). Once up, a card stays up.
- **Relaxed:** Allowed anytime. Useful when a low card must be freed to unblock a tableau pile (e.g., holding the 3♦ on the foundation while a tableau 4♣ needs the 3♦ under it — actually the reverse: you need the 3♦ *off* the foundation to place it on a 4♣).
- Scoring consequences as in the table above (−15).

Whether retreat is permitted changes solvability estimates noticeably and should be an explicit option.

### "Klondike" strict vs. relaxed tableau-into-empty rules

- **Standard:** Only Kings may occupy an empty tableau slot.
- A few casual digital versions (sometimes labeled "easy mode") allow *any* card or sequence to start an empty pile. This materially increases win rates and is not traditional Klondike; if offered, label it as a house-rule/easy mode.

### Deal and restart conventions

- **New deal / restart:** Standard rules say nothing about a "new game" button; digital versions differ on whether undo across a redeal, hints that reveal stock order, or "draw from bottom of stock" is permitted. For a faithful port: hints and stock-order reveals should be optional assists, off by default in a strict mode.
- **Timed deals / daily deals / seeded deals:** Many modern implementations offer a fixed seed (daily challenge) so all players face the same shuffled deck. Seeding affects only the shuffle, not the rules, but should be documented if implemented (e.g., date-seeded shuffles).
- **Initial deal visibility:** In physical play the stock is face-down and waste order is revealed only as cards are turned. Digital versions that preview the stock violate the information constraints of the physical game even if the moves are legal.

### Other related patience games (not Klondike, often confused)

These share the tableau/foundation structure but change enough rules to be separate games; they are listed here so implementers don't accidentally implement one thinking it is Klondike:

- **Spider:** Multiple decks worth of cards (typically 104), tableau-only building, long sequences by suit; no stock-to-foundation flow of the Klondike kind.
- **FreeCell:** All cards face-up, free cells as single-card buffers, foundations only; the information is fully open, unlike Klondike's hidden stock/face-down cards.
- **Pyramid, Golf, TriPeaks:** Stock/waste-driven elimination games with different tableaux.
- **Canfield:** One foundation, builds in suit from a revealed reserve, strict auto-placement rules.

## Solvability and difficulty

Klondike is a game of incomplete information (stock order and face-down cards are unknown), so "winnable" depends on what is known:

- **Thoughtful solvability** (player knows the full deck order): roughly 80–83% of random deals are solvable under standard rules with perfect play and unlimited stock passes. This figure comes from solver studies of Klondike (e.g., Yan et al. and the Solvitaire work of Ian Gent et al.).
- **Realistic (human-information) win rate:** much lower — skilled players win roughly 30–45% of Draw 1 deals and 8–15% of Draw 3 deals, depending on pass limits and whether foundation retreat is allowed.

These numbers are why Draw 1 vs. Draw 3, pass limits, and retreat options matter to game feel: they swing the practical win rate several-fold. A digital implementation should expose them as difficulty options and default to Draw 1 + unlimited passes + no retreat (the modern casual standard) unless a stricter mode is selected.

## Strategy notes (for hints, tutorials, and AI play)

These are the most commonly taught principles and are useful both for player-facing hints and for any auto-play/hint engine:

1. **Flip face-down cards early.** Exposed tableau cards are the main gate on progress; prioritize moves that uncover them, even over scoring foundation moves.
2. **Empty a column purposefully.** An empty pile is a powerful buffer (it accepts any King). Don't fill it with a King immediately if the King is currently sheltering face-down cards it sits on.
3. **Don't rush cards to foundations.** A card on the foundation can't be used to hold tableau cards. Keeping low red cards available to park black cards is often necessary; move to foundations mainly when it frees a tableau card underneath or when no tableau use remains.
4. **In Draw 3, track waste packets.** Playing the top card of a three-card packet changes which cards surface on the next draw and on redeal; sometimes you must play a waste card to the tableau to change alignment rather than because the tableau wants it.
5. **Preserve mobility in the stock.** When passes are limited, redealing is a finite resource; don't burn a pass (at −20, or a limited count) just to fish for one card.
6. **Build toward long alternating runs.** The tableau is won by freeing Kings and long descending sequences; scattering single cards across piles without sequence progress usually stalls.

## Implementation checklist (for a digital port)

A faithful Klondike implementation should model, as separable state:

- Seven tableau piles, each an ordered list of cards with a face-up count (or per-card face state); the face-down prefix is conceptually fixed until flipped when exposed.
- Four foundation piles (one per suit), each a stack 0–13 cards.
- Stock as an ordered queue and waste as a stack; `draw_count` (1 or 3) and `passes_used` / `pass_limit` (`None` for unlimited) as configuration.
- Move legality exactly as above: tableau build = descending + alternating color; foundation build = ascending in suit starting at Ace; empty tableau accepts only a King-headed sequence; sequences moved from tableau must themselves be valid descending alternating-color runs.
- Optional flags: `allow_foundation_retreat`, `strict_empty_pile_kings_only` (default true), scoring table selection, timer on/off, undo availability and penalty, hint/auto-finish assists.
- Win detection: all foundations at 13. Loss detection (only definable with a pass limit or when no legal moves exist and stock is exhausted under the current pass count): no legal moves and foundations incomplete.

Edge cases to get right:

- Flipping: a face-down card flips **only** when it becomes the top of its pile. It never flips while covered.
- Moving a full face-up run vs. moving a suffix: both legal if the moved portion is a valid sequence; the remaining pile keeps its own validity.
- King into empty pile: the entire King-headed sequence moves with the King.
- Foundation Ace requirement: a pile's first card must be the Ace of that pile's suit; a 2 can never start a foundation.
- Draw 3 waste behavior when fewer than three cards remain in the stock: turn what remains (1 or 2 cards) as a short packet.
- Redeal: the waste pile, flipped as a block, becomes the stock in the original deal order reversed appropriately; in Draw 3 the packet boundaries re-form from the new stock top.

## References

- Standard rules summaries: Pagat's "Klondike" page (pagat.com/solitaire/klondike.html) for the traditional ruleset and the Draw 1/Draw 3, pass-limit, and foundation-retreat variants.
- Microsoft Solitaire scoring tables (Support documentation for the roaming scoring values) for the timed-bonus and per-move scoring used by classic Windows versions.
- Ian Gent et al., *Solvitaire* solver studies, for thoughtful-solvability estimates of Klondike under standard rules.
- Solvitaire / Yan et al. (2005), "Learning to Play Klondike Solitaire" — solvability statistics differentiating known-deck ("thoughtful") analysis from realistic play win rates.
