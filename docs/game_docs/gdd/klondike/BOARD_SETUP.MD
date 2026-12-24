# Klondike — Board Setup

The board is laid out in the classic solitaire arrangement: a stock and
waste in the upper left, four foundation piles in the upper right, and
seven tableau columns below.

```mermaid
flowchart TB
    subgraph TopRow[" "]
        direction LR
        subgraph DrawArea["Draw area"]
            Stock["Stock<br/>24 cards, face-down"]
            Waste["Waste<br/>face-up, top card playable"]
            Stock -->|"draw 1 card"| Waste
            Waste -.->|"redeal when empty<br/>(unlimited passes)"| Stock
        end
        subgraph FoundArea["Foundations — 4 piles"]
            F1["♠ A → K"]
            F2["♥ A → K"]
            F3["♦ A → K"]
            F4["♣ A → K"]
        end
    end

    subgraph Tableau["Tableau — 7 columns"]
        direction LR
        T1["Column 1<br/>1 card"]
        T2["Column 2<br/>2 cards"]
        T3["Column 3<br/>3 cards"]
        T4["Column 4<br/>4 cards"]
        T5["Column 5<br/>5 cards"]
        T6["Column 6<br/>6 cards"]
        T7["Column 7<br/>7 cards"]
    end

    Stock -.->|"deals the tableau:<br/>1 card per column, left to right"| T1
```

## Setup rules

- The 52-card deck is shuffled and dealt into seven tableau columns:
  column *n* receives *n* cards, so the leftmost column has one card and
  the rightmost has seven.
- Only the top card of each column is face-up; the rest are face-down and
  flip over as they are exposed.
- The remaining 24 cards form the stock, dealt to the waste one at a
  time. When the stock runs out the waste is turned back over and the
  stock redealt, with no limit on passes.
- The four foundation piles start empty. A card may be built upward by
  suit from Ace to King; each completed pile removes 13 cards from play.
- The goal is to move every card onto a foundation.
