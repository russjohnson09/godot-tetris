# Public Domain Resources

This document lists all public domain (CC0) and public domain resources referenced throughout the repository, including assets, sounds, and images.

## Assets

| Project | Resource | Source | License | Notes |
|---|---|---|---|---|
| **Klondike** | 52 standard card SVGs + 2 jokers | Wikimedia Commons (CC0) | CC0 | Individual SVG files listed in `rust/klondike/docs/ASSETS_USED.MD` |
| **Racing** | Car sounds (engine, rev, skid, horn) | Freesound (CC0) | CC0 | See `rust/racing/app/assets/sounds/SOURCES.MD` |
| **Chess** | Chess set icon (`chess_set.jpg`) | Alan Light, Wikimedia Commons | CC BY-SA 3.0 | Embedded in binary via `include_bytes!` |
| **General** | Card SVG files (Klondike) | Wikimedia Commons | CC0 | See `rust/klondike/docs/ASSETS_USED.MD` |
| **General** | Card back SVGs (OpenClipart) | OpenClipart category | CC0 | Files: Back01.svg–Back04.svg |
| **General** | Playing cards (Vector Playing Cards project) | Vector Playing Cards project | CC0 | 54 SVGs (52 standard + 2 jokers), CC0, CC BY-SA 3.0 for some |

## Images

- **CC0 Images**: All card SVGs (front and back) are CC0 from Wikimedia Commons or OpenClipart.
- **CC BY-SA 3.0**: Chess set icon (`chess_set.jpg`) — requires attribution and share-alike.
- **Git LFS**: Othello assets (`rust/othello/assets/`) are Git LFS pointer files until `git lfs pull` is run.

## Audio

All audio assets listed in `SOURCES.MD` (racing) and `ASSETS_USED.MD` (Klondike) are CC0. Synthesized melodies in `tts_wrapper` are generated in-memory and are not external assets.

## Related Documentation

- `docs/SCREENSHOTS.MD` — screenshot capture process
- `docs/REDUCE_DUPLICATE_DEPS.MD` — workspace consolidation
- `rust/klondike/docs/ASSETS_USED.MD` — Klondike asset list
- `rust/racing/app/assets/sounds/SOURCES.MD` — racing audio sources
- `rust/chess/app/assets/ATTRIBUTION.MD` — chess icon attribution