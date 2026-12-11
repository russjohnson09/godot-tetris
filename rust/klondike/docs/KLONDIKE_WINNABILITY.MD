# Klondike Solitaire Winnability with Perfect Information

Even when playing with **perfect information** (where the player or solver knows the exact order of the entire draw pile, waste, and every face-down card in the tableau from the very beginning of the game), a significant percentage of Klondike Solitaire deals remain **mathematically unwinnable**.

---

## 1. Research and Academic Context

Extensive computational and mathematical research has been conducted on the solvability of Klondike Solitaire:
- **NP-Completeness:** Research by computational complexity theorists (such as Bob Hearn and Erik Demaine in their work on [*Games, Puzzles, and Computation*](https://www.crcpress.com/Games-Puzzles-and-Computation/Hearn-Demaine/p/book/9781568813226), and academic studies on patience games) demonstrates that generalized solitaire games, including Klondike, are NP-complete. 
- **Winnability Rates (Perfect Information):** Automated solvers (such as those developed for [*PySolFC*](https://pysolfc.sourceforge.net/) and Shlomi Fish's [Solitaire Solver collection](https://www.shlomifish.org/open-source/projects/solitaire/)) reveal that under standard draw-1 rules with unlimited passes, approximately **79% to 82%** of all random deals are winnable with perfect information. Approximately **18% to 21%** of deals are strictly unwinnable regardless of the strategy employed. Under draw-3 rules or strict pass limits, the win rate drops significantly. (For general rules and variations, see [Pagat Solitaire: Klondike](https://www.pagat.com/solitaire/klondike.html) and [Wikipedia: Klondike (solitaire)](https://en.wikipedia.org/wiki/Klondike_(solitaire))).

---

## 2. Situations Causing Unwinnability

Several structural dead-ends cause a deal to be unwinnable even when every card's location is fully known:

### A. Suit Locking and Sequence Deadlocks
Klondike requires building descending alternating-color sequences in the tableau (e.g., Red 7 on Black 8) and ascending single-suit sequences in the foundations (Ace to King). 
- **The Deadlock:** A situation often arises where a card $X$ (e.g., the 5 of Hearts) is trapped face-down beneath cards that cannot be moved because doing so requires placing them on cards that are themselves trapped. 
- **Parity / Suit Impossibility:** If all four suits have rigid interdependencies where releasing a low card of Suit A requires covering or burying a necessary card of Suit B, the game reaches a terminal dead-end.

### B. Stock and Waste Cycle Restrictions
In Klondike, cards are drawn from the stock to the waste in fixed packets (draw-1 or draw-3). 
- **Order Incompatibility:** Even with unlimited stock passes (draw-1), the cyclic order of cards in the stock/waste relative to the tableau requirements can form an unresolvable cycle. A card needed immediately on the tableau or foundation is buried in the stock in such a way that drawing it requires cycling the entire stock, which changes the relative alignment of other cards in ways that perpetually prevent legal placement.
- **Pass Limits:** When pass limits (e.g., 3 passes) are enforced, many deals become unwinnable because the player simply runs out of turns to cycle the stock into the required alignment.

### C. Column Starvation and King Allocation
- **Trapped Kings:** Kings are the only cards that can occupy empty tableau columns. If all four Kings are buried deep within the stock/waste or trapped under heavy face-down piles that cannot be uncovered, the player may be unable to clear any column to create empty spaces needed to maneuver other sequences.
- **Premature Foundation Moves:** Moving cards to foundations too early can permanently deprive the tableau of necessary intermediate descending alternating-color stepping stones. Without foundation retreat enabled, an early foundation placement can instantly render an otherwise winnable deal unwinnable.

### D. Uncoverable Face-Down Cards
A face-down card in the tableau can only be flipped when every card above it on that pile is removed. If the card required to clear the top of a tableau pile is trapped inside a closed loop or in an inaccessible portion of the stock, the face-down card can never be revealed, halting progress permanently.

---

## 3. Summary
Perfect information changes Klondike from a game of chance and probabilistic guessing into a deterministic puzzle. However, combinatorial constraints, stock cyclic ordering, and strict alternation rules ensure that omniscience alone cannot overcome fundamentally deadlocked deals.

---

## 4. References & External Sources

- **PySolFC & Solitaire Solver Statistics:** [PySolFC SourceForge Project](https://pysolfc.sourceforge.net/) and Shlomi Fish's [Solitaire Solver Documentation](https://www.shlomifish.org/open-source/projects/solitaire/), documenting automated solver win rates (~79-82% winnable under open-deck / perfect information conditions).
- **Complexity Theory:** Bob Hearn and Erik Demaine, [*Games, Puzzles, and Computation*](https://www.crcpress.com/Games-Puzzles-and-Computation/Hearn-Demaine/p/book/9781568813226) (A. K. Peters, 2009), detailing the computational complexity and NP-completeness of patience and solitaire card games.
- **Rules and Variations:** [Pagat Solitaire: Klondike](https://www.pagat.com/solitaire/klondike.html) for standard rules, draw-1/draw-3 mechanics, and pass limits.
- **Encyclopedic Overview:** [Wikipedia: Klondike (solitaire)](https://en.wikipedia.org/wiki/Klondike_(solitaire)).
