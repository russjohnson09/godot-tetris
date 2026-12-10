# Assets Used

The following free-to-use SVG card images have been added to the Klondike project
under `rust/klondike/assets/cards/`. All are dedicated to the public domain
(CC0) and can be used without attribution.

## Individual Card SVGs

| File | Source | License |
|------|--------|---------|
| `2_of_Diamonds.svg` | <https://upload.wikimedia.org/wikipedia/commons/e/eb/2_of_Diamonds.svg> | CC0 |
| `2_of_Hearts.svg` | <https://upload.wikimedia.org/wikipedia/commons/4/42/2_of_Hearts.svg> | CC0 |
| `7_of_Spades.svg` | <https://upload.wikimedia.org/wikipedia/commons/b/b4/7_of_Spades.svg> | CC0 |
| `Ace_of_Clubs.svg` | <https://upload.wikimedia.org/wikipedia/commons/e/e1/Ace_of_Clubs.svg> | CC0 |
| `Ace_of_Spades.svg` | <https://upload.wikimedia.org/wikipedia/commons/c/c0/Ace_of_Spades.svg> | CC0 |
| `King_of_Spades.svg` | <https://upload.wikimedia.org/wikipedia/commons/7/71/King_of_Spades.svg> | CC0 |
| `Queen_of_Hearts.svg` | <https://upload.wikimedia.org/wikipedia/commons/8/8e/Queen_of_Hearts.svg> | CC0 |

## Notes

- All card SVGs were pulled from Wikimedia Commons and are CC0 / public domain
  (no attribution required).
- The `klondike_app` currently renders cards procedurally using ggez (rounded
  rectangles + text labels in `app/src/render.rs`). These SVG assets are now
  available as assets for future texture-based rendering or sprite usage.
- No attribution is required for any of the above assets, as they are CC0
  public domain.