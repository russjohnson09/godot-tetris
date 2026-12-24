#!/usr/bin/env python3
"""Generate board_setup.drawio — a drawio diagram of the Klondike board
at start (seed 42).

Cards are placeholder rectangles (white face with a rank+suit label,
blue back) rather than the real card SVGs — embedding the SVGs made the
file ~1 MB, which is too heavy for a doc asset. The layout, positions,
and deal match the real board.

The deal below is the output of
`KlondikeGame::new_game(GameConfig::default(), 42)` — regenerate it from
rust/klondike/core if the deal rules ever change.

Run from anywhere:
    python docs/game_docs/gdd/klondike/generate_board_setup.py

Output: board_setup.drawio next to this script. Open it in drawio
(desktop app or app.diagrams.net) — it is vector and needs no PNG
export to view.
"""

import html
import os
import uuid

OUT_PATH = os.path.join(os.path.dirname(__file__), "board_setup.drawio")

SEED = 42

# The seed-42 tableau deal. Each pile is a list of cards dealt bottom
# first; "BACK" is a face-down card (identity hidden, as in the game).
TABLEAU = [
    ["10S"],
    ["BACK", "9S"],
    ["BACK", "BACK", "3S"],
    ["BACK", "BACK", "BACK", "QC"],
    ["BACK", "BACK", "BACK", "BACK", "QH"],
    ["BACK", "BACK", "BACK", "BACK", "BACK", "JC"],
    ["BACK", "BACK", "BACK", "BACK", "BACK", "BACK", "4H"],
]

# Layout metrics (drawio units = px at 100% zoom).
CARD_W = 90
CARD_H = 126
PITCH_X = 150  # horizontal distance between column/slot left edges
TOP_Y = 40     # y of the stock/waste/foundation row
TABLEAU_Y = 230
OVERLAP_Y = 34  # vertical offset between stacked cards in a column
STOCK_X = 40
WASTE_X = STOCK_X + PITCH_X
# Foundations are flush right, sharing the tableau column pitch:
# 7 columns span 6 * PITCH_X + CARD_W; the last foundation's right edge
# aligns with the last column's right edge.
TABLEAU_X0 = 60
LAST_COL_RIGHT = TABLEAU_X0 + 6 * PITCH_X + CARD_W
FOUND_X0 = LAST_COL_RIGHT - CARD_W - 3 * PITCH_X

SUIT_GLYPHS = {"S": "♠", "H": "♥", "D": "♦", "C": "♣"}
RED_SUITS = {"H", "D"}

# Face-down card back color (matches the blue theme of Back01.svg).
BACK_FILL = "#274b8f"
BACK_STROKE = "#fdfdf8"


def card_label(card):
    """'10S' -> '10♠'; returns None for a face-down card."""
    if card == "BACK":
        return None
    return card[:-1] + SUIT_GLYPHS[card[-1]]


class Diagram:
    def __init__(self):
        self.cells = []
        self.next_id = 2  # 0 and 1 are the root cells

    def _id(self):
        self.next_id += 1
        return f"c{self.next_id}"

    def card(self, card, x, y):
        """One placeholder card: blue back or white face with rank+suit."""
        cell_id = self._id()
        label = card_label(card)
        if label is None:
            style = (
                f"rounded=1;fillColor={BACK_FILL};strokeColor={BACK_STROKE};"
                "fontColor=#ffffff;"
            )
            value = ""
        else:
            suit = card[-1]
            font_color = "#c62828" if suit in RED_SUITS else "#1a1a1a"
            style = (
                f"rounded=1;fillColor=#fdfdf8;strokeColor=#b9b9b0;"
                f"fontColor={font_color};fontSize=22;fontStyle=1;"
                "align=center;verticalAlign=middle;"
            )
            value = label
        self.cells.append(
            f'<mxCell id="{cell_id}" value="{html.escape(value)}" style="{style}" '
            f'vertex="1" parent="1">'
            f'<mxGeometry x="{x}" y="{y}" width="{CARD_W}" height="{CARD_H}" as="geometry"/>'
            f"</mxCell>"
        )

    def slot(self, x, y, label):
        """Empty dashed outline for waste/foundation placeholders."""
        cell_id = self._id()
        style = (
            "rounded=1;dashed=1;fillColor=none;strokeColor=#888888;"
            "fontColor=#888888;fontSize=14;align=center;verticalAlign=middle;"
        )
        self.cells.append(
            f'<mxCell id="{cell_id}" value="{html.escape(label)}" style="{style}" '
            f'vertex="1" parent="1">'
            f'<mxGeometry x="{x}" y="{y}" width="{CARD_W}" height="{CARD_H}" as="geometry"/>'
            f"</mxCell>"
        )

    def text(self, x, y, value, font_size=14, color="#333333"):
        cell_id = self._id()
        style = (
            f"text;html=1;fontSize={font_size};fontColor={color};"
            "align=left;verticalAlign=middle;"
        )
        self.cells.append(
            f'<mxCell id="{cell_id}" value="{html.escape(value)}" style="{style}" '
            f'vertex="1" parent="1">'
            f'<mxGeometry x="{x}" y="{y}" width="400" height="24" as="geometry"/>'
            f"</mxCell>"
        )

    def xml(self):
        body = "\n        ".join(self.cells)
        return f"""<mxfile host="app.diagrams.net" agent="generate_board_setup.py" version="24.7.5" type="device">
  <diagram name="Board setup" id="{uuid.uuid4()}">
    <mxGraphModel dx="800" dy="600" grid="1" gridSize="10" guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="1200" pageHeight="800" math="0" shadow="0">
      <root>
        <mxCell id="0"/>
        <mxCell id="1" parent="0"/>
        {body}
      </root>
    </mxGraphModel>
  </diagram>
</mxfile>
"""


def main():
    d = Diagram()
    d.text(40, 8, f"Klondike — board at start (seed {SEED})", font_size=16)

    # Draw area, top left: stock (face-down stack) then empty waste.
    d.card("BACK", STOCK_X, TOP_Y)
    d.slot(WASTE_X, TOP_Y, "Waste")

    # Foundations, top right — one empty slot per suit, flush right.
    suit_labels = ["♠", "♥", "♦", "♣"]
    for i, label in enumerate(suit_labels):
        d.slot(FOUND_X0 + i * PITCH_X, TOP_Y, label)

    # Tableau: pile i has i+1 cards; bottom card first so the face-up
    # top card ends up on top in z-order.
    for col, pile in enumerate(TABLEAU):
        x = TABLEAU_X0 + col * PITCH_X
        for row, card in enumerate(pile):
            d.card(card, x, TABLEAU_Y + row * OVERLAP_Y)

    with open(OUT_PATH, "w", encoding="utf-8") as f:
        f.write(d.xml())
    print(f"Wrote {OUT_PATH}")


if __name__ == "__main__":
    main()
