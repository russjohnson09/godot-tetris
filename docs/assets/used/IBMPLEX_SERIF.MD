# IBM Plex Serif — Used Assets

Serif letterforms adopted as standalone SVG letter assets.
Not consumed by any game project yet; consumed wherever an
SVG letter is needed (e.g. web pages, UI mockups).

## Provenance

| | |
|---|---|
| Font | IBM Plex Serif, Regular (static instance) |
| Author | IBM Corp. (designed by Mike Abbink et al.) |
| License | **SIL Open Font License 1.1** — free for commercial use, embedding and redistribution allowed with the license text |
| Source | <https://github.com/google/fonts/tree/main/ofl/ibmplexserif> (`IBMPlexSerif-Regular.ttf`) |
| License text | `ofl.txt` in the same directory (also at <https://openfontlicense.org>) |
| Date verified | 2026-12-23 |

## What was adopted

| Repo file | Used by | Notes |
|---|---|---|
| `docs/github/assets/letters/letter_B.svg` | — (standalone letter asset) | Uppercase "B" as a single filled `<path>` |
| `docs/github/assets/letters/letter_R.svg` | — (standalone letter asset) | Uppercase "R" as a single filled `<path>` |
| `docs/github/assets/letters/letter_B.png` | — (raster preview of the SVG) | 1336×1636 PNG render of `letter_B.svg` |
| `docs/github/assets/letters/letter_R.png` | — (raster preview of the SVG) | 1440×1636 PNG render of `letter_R.svg` |

## How the SVGs were produced

Glyph outlines were extracted from `IBMPlexSerif-Regular.ttf`
with `fontTools` (`SVGPathPen` + `BoundsPen`), normalized so each
letter's bounding box starts at the SVG origin with a 60-unit
padding, and y-flipped so the path renders upright. Each file is a
single `<path>` with `fill="#000000"` — recolor via CSS or edit the
`fill` attribute. The font file itself is **not** committed to the
repo; only the derived outlines are.

To regenerate or add more letters, re-run the extraction with the
same font source; keep the OFL license text alongside any
redistributed font binaries.

## Modifications

- Glyph outlines converted to SVG path data; no artistic changes
  to the letterforms.
- Each SVG has a padded `viewBox` sized to the individual glyph.

## License checklist

- [x] Source URL resolves to the original file.
- [x] License confirmed: SIL OFL 1.1 (per `ofl.txt` in the font's
      repo directory and <https://scripts.sil.org/OFL>).
- [x] Author recorded (IBM Corp.).
- [x] Commercial use permitted; only the derived SVG paths are
      redistributed, not the font binary.
