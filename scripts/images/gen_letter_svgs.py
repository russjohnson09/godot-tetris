#!/usr/bin/env python3
"""Extract uppercase letter glyphs from a font into standalone SVG files.

Used to produce docs/github/assets/letters/letter_<CH>.svg from
IBM Plex Serif Regular (SIL OFL 1.1 — see
docs/assets/used/IBMPLEX_SERIF.MD).

Usage:
    python scripts/images/gen_letter_svgs.py <font.ttf> [OUT_DIR] [LETTERS...]

Defaults: OUT_DIR = docs/github/assets/letters, LETTERS = B R

Requires: fontTools (pip install fonttools)
"""

import os
import sys

from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.misc.transform import Transform
from fontTools.ttLib import TTFont

PAD = 60  # padding in font units around each glyph's bounding box


def glyph_svg(font, char):
    glyph_set = font.getGlyphSet()
    glyph_name = font.getBestCmap()[ord(char)]
    glyph = glyph_set[glyph_name]

    bounds_pen = BoundsPen(glyph_set)
    glyph.draw(bounds_pen)
    x0, y0, x1, y1 = bounds_pen.bounds
    width, height = x1 - x0, y1 - y0

    # Flip y (font coords are y-up) and shift the bbox min to the origin.
    path_pen = SVGPathPen(glyph_set)
    glyph.draw(TransformPen(path_pen, Transform(1, 0, 0, -1, -x0, y1)))
    path_data = path_pen.getCommands()

    view_w, view_h = width + 2 * PAD, height + 2 * PAD
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" '
        f'viewBox="0 0 {view_w:.1f} {view_h:.1f}">\n'
        f'  <path d="{path_data}" fill="#000000"/>\n'
        f'</svg>\n'
    )


def main():
    if len(sys.argv) < 2:
        print(__doc__)
        sys.exit(1)

    font_path = sys.argv[1]
    repo_root = os.path.dirname(os.path.dirname(os.path.dirname(
        os.path.abspath(__file__))))
    out_dir = sys.argv[2] if len(sys.argv) > 2 else os.path.join(
        repo_root, "docs", "github", "assets", "letters")
    letters = sys.argv[3:] or ["B", "R"]

    font = TTFont(font_path)
    os.makedirs(out_dir, exist_ok=True)
    for char in letters:
        out_path = os.path.join(out_dir, f"letter_{char}.svg")
        with open(out_path, "w") as f:
            f.write(glyph_svg(font, char))
        print(f"wrote {out_path}")


if __name__ == "__main__":
    main()
