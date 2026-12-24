# Klondike — Board Setup

The board is laid out in the classic solitaire arrangement: a stock and
waste in the upper left, four foundation piles in the upper right, and
seven tableau columns below.

Visual mockup: [`board_setup.drawio`](board_setup.drawio) — open in
drawio (desktop app or app.diagrams.net).

## Layout guidelines

- Cards scale to fill the board width; card height is always 1.4×
  card width (the card art's aspect ratio). The mockup uses 90×126 px
  as a reference size, not a fixed requirement.
- Tableau columns are evenly spaced: the gap between columns is one
  third of the card width, so seven columns plus six gaps span the
  board (column pitch = 4/3 card width). This is deliberately narrower
  than an even spread of card widths alone.
- Every top-row pile shares the tableau column pitch: the stock sits
  over column 1, the waste over column 2, and the four foundations over
  columns 4–7. Column 3 is intentionally left clear so the waste and
  foundation groups don't crowd together.
- The rightmost foundation's right edge is flush with the rightmost
  tableau column's right edge.
- Cards in a tableau column overlap vertically — consecutive card tops
  are about a quarter of the card height apart (closer for tall
  piles); only each column's top card is face-up.

## Setup rules

- The 52-card deck is shuffled and dealt into seven tableau columns:
  column *n* receives *n* cards, so the leftmost column has one card and
  the rightmost has seven.
- Only the top card of each column is face-up; the rest are face-down and
  flip over as they are exposed.
- The remaining 24 cards form the stock, dealt to the waste one at a
  time. When the stock runs out the waste is turned back over and the
  stock redealt, with no limit on passes.
- The four foundation piles start empty and suit-agnostic: any empty
  pile can begin with an ace of any suit, after which it builds that
  suit upward to the King. Each completed pile removes 13 cards from
  play.
- The goal is to move every card onto a foundation.
