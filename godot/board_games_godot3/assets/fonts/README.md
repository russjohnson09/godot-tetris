# Fonts

UI fonts for the board_games project. All are licensed under the
**SIL Open Font License 1.1** (`OFL.txt` in this folder) — free for
commercial and personal use, embedding allowed, no attribution
required.

All fonts were downloaded from the official
[google/fonts](https://github.com/google/fonts) repository on
2025-12-19. Per-family source paths and original filenames:

| File | Font | Weights | Source (`ofl/...` in google/fonts) | Designer / upstream |
| --- | --- | --- | --- | --- |
| `Lato-Regular.ttf` | Lato | 400 | `lato/Lato-Regular.ttf` | tyPoland (Łukasz Dziedzic) |
| `Lato-Bold.ttf` | Lato | 700 | `lato/Lato-Bold.ttf` | tyPoland (Łukasz Dziedzic) |
| `IM_Fell_English.ttf` | IM Fell English | 400 roman | `imfellenglish/IMFeENrm28P.ttf` | Igino Marini (based on Fell types) |
| `IM_Fell_English_Italic.ttf` | IM Fell English | 400 italic | `imfellenglish/IMFeENit28P.ttf` | Igino Marini |
| `Cardo-Regular.ttf` | Cardo | 400 | `cardo/Cardo-Regular.ttf` | David J. Perry |
| `Cardo-Bold.ttf` | Cardo | 700 | `cardo/Cardo-Bold.ttf` | David J. Perry |
| `MedievalSharp.ttf` | MedievalSharp | 400 | `medievalsharp/MedievalSharp.ttf` | Typetalk / James Grieshaber |
| `PirataOne-Regular.ttf` | Pirata One | 400 | `pirataone/PirataOne-Regular.ttf` | Nicole Fally |

## Intended use

- **Lato** — default UI/body font (buttons, HUD, labels).
- **IM Fell English** — titles and card-flavored headings.
- **Cardo** — readable book serif for longer text.
- **MedievalSharp / Pirata One** — decorative display faces for
  special headings if wanted.

Usage in Godot: assign via a `Theme` (`default_font` /
`theme_override_fonts/font`) or per-node
`theme_override_fonts/font` with `load("res://assets/fonts/<file>")`.
