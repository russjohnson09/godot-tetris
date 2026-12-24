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

## Board at start

A snapshot of a freshly dealt game (seed 42 — reproducible via
`KlondikeGame::new_game(GameConfig::default(), 42)`). Face-down cards are
shown as 🂠; only the top card of each tableau column is face-up.

Rendered version (source: `board_setup.html`; regenerate with
`build-scripts/render-html-screenshot.sh` — see below):

![Klondike board at start](board_setup.png)

```mermaid
flowchart TB
    subgraph TopRow[" "]
        direction LR
        Stock["🂠 ×24<br/>Stock"]
        Waste["Waste<br/>(empty)"]
        FSpades["♠ Foundation<br/>(empty)"]
        FHearts["♥ Foundation<br/>(empty)"]
        FDiamonds["♦ Foundation<br/>(empty)"]
        FClubs["♣ Foundation<br/>(empty)"]
    end

    subgraph Tableau["Tableau"]
        direction LR

        subgraph Col1["Column 1"]
            direction TB
            C1T["10S"]
        end

        subgraph Col2["Column 2"]
            direction TB
            C2A["🂠"] --- C2B["9S"]
        end

        subgraph Col3["Column 3"]
            direction TB
            C3A["🂠"] --- C3B["🂠"] --- C3C["3S"]
        end

        subgraph Col4["Column 4"]
            direction TB
            C4A["🂠"] --- C4B["🂠"] --- C4C["🂠"] --- C4D["QC"]
        end

        subgraph Col5["Column 5"]
            direction TB
            C5A["🂠"] --- C5B["🂠"] --- C5C["🂠"] --- C5D["🂠"] --- C5E["QH"]
        end

        subgraph Col6["Column 6"]
            direction TB
            C6A["🂠"] --- C6B["🂠"] --- C6C["🂠"] --- C6D["🂠"] --- C6E["🂠"] --- C6F["JC"]
        end

        subgraph Col7["Column 7"]
            direction TB
            C7A["🂠"] --- C7B["🂠"] --- C7C["🂠"] --- C7D["🂠"] --- C7E["🂠"] --- C7F["🂠"] --- C7G["4H"]
        end
    end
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

## Regenerating the board image

`board_setup.png` is rendered from `board_setup.html`. Use the pinned
Docker image so the output is byte-identical on any machine:

```bash
docker build -f build-scripts/Dockerfile.html-screenshot \
  -t godot-tetris/html-screenshot:latest .

./build-scripts/render-html-screenshot.sh \
  docs/game_docs/gdd/klondike/board_setup.html \
  docs/game_docs/gdd/klondike/board_setup.png \
  1040,620
```

Rendering with a desktop Chrome "works" for a quick preview but
produces a different PNG — the Docker render is canonical (see
`build-scripts/README.MD` for the reproducibility details).
