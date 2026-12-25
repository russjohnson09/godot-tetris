# Canasta (simplified classic rules)

A Rust implementation of **Canasta** — the rummy-style partnership
card game — as a complete, playable 4-player game: you (bottom seat)
and an AI partner against two AI opponents, first partnership to
5000 points wins the match.

Layout follows the other ggez card games in this workspace:
display-independent rules in `canasta_core`, a `ggez` front-end in
`canasta_app` reusing the shared SVG card art.

## How it works

- **Deal**: two decks + jokers (108 cards), 11 to each seat. The
  first card(s) are turned up for the discard pile; red threes, 2s
  and jokers are buried underneath the first plain card (a buried
  wild freezes the pile). Seats 0+2 are "Us", seats 1+3 are "Them";
  melds belong to the partnership, so your melds help your partner.
- **Red threes** are laid down automatically whenever received (with
  a replacement drawn from the stock) and score 300 each — 800 for
  all four. The four red-three pips on each meld strip show how many
  your team has down.
- **Your turn**:
  1. **Draw** — take 2 from the stock, or the whole discard pile.
     The pile cannot be taken if its top card is a black three, and
     a *frozen* pile (see below) needs a natural pair matching its
     top card (two wilds if the top card is wild).
  2. **Meld** — any number of melds: 3+ cards of one rank (4…Ace)
     with at least 2 naturals, supplemented by wild 2s/jokers, never
     more wilds than naturals. A team's **first meld of the hand**
     must total 50/90/120 points depending on its match score
     (below 1500 / 1500–2999 / 3000+). A meld of 7+ cards is a
     **canasta** (gold chip): +500 clean (no wilds), +300 dirty.
  3. **Discard** one card to end the turn. Discarding a 2 or joker
     **freezes** the pile for the next player.
- **Going out**: emptying your hand by melding/discarding ends the
  hand — but only if your team has all four red threes down and at
  least one canasta (+100 bonus). Otherwise the last cards may not
  be played away (the game tells you why).
- **Hand end & scoring**: meld points (+ canasta bonuses) + red
  threes, minus the value of cards still held (red three in hand:
  −300). If the stock is exhausted a second time the hand simply
  ends with no going-out bonus. First team to **5000** wins; if
  both pass 5000 in the same hand the higher score wins (a tie
  plays another hand).

### Deliberate simplifications vs. classic canasta

- The minimum-meld rule applies to the **first meld action** (one
  meld must total the minimum), not the sum of several first melds.
- **Black threes** can never be melded (classic rules allow them
  only when going out) and may be discarded at any time.
- No "concealed go-out" bonus, no special frozen-pile ownership
  (the natural-pair rule applies to everyone equally), no negative
  red-three cross-penalty (each red three is simply 300 / 800 for
  all four), and the stock reshuffles from the discard pile **once**
  per hand before the hand ends exhausted.
- AI opponents/partner are simple heuristics (greedy melds, sensible
  pile takes, black-three-first discards) — see
  `core/src/ai.rs` for the exact rules.

## Run

Execute cargo commands from the repository root:

```bash
cargo run --manifest-path rust/Cargo.toml -p canasta_app
```

### Controls

Mouse: click the stock or discard pile to draw; click your cards to
select them (click again to deselect), then **Meld** / **Discard**;
the on-screen buttons mirror the keys:

| Key | Effect |
|-----|--------|
| `D` | Draw 2 from the stock |
| `P` | Take the discard pile |
| `M` | Meld the selected cards |
| `X` | Discard the (single) selected card |
| `Space` | Pause / resume (also the **Pause** button) |
| `A` | Toggle all-AI mode: seat 0 is AI-controlled too, so all four players are AI and you can watch (also the **All-AI** button) |
| `Enter` | Next hand (on the hand-over panel) |
| `N` | New match |
| `Esc` / `Q` | Quit |

AI seats play one action every half second so the action is easy to
follow; pausing freezes both the AI pacing and your own input.

The ticker at the top narrates every play ("Partner melds K:3 —
canasta!"), and illegal actions explain themselves in the hint line.

## Layout

```
rust/canasta/
├── core/               canasta_core: rules engine + AI
│   └── src/
│       ├── lib.rs      crate root + re-exports
│       ├── card.rs     cards, deck, values, hand sorting
│       ├── game.rs     state machine, actions, scoring
│       └── ai.rs       heuristic seat player (decide/apply/take_turn)
└── app/                canasta_app (ggez front-end)
    └── src/
        ├── main.rs     input, AI pacing, screenshot capture
        ├── layout.rs   table geometry + hit testing
        └── render.rs   drawing (shared SVG cards, meld chips, overlay)
```

## Test

```bash
cargo test --manifest-path rust/Cargo.toml -p canasta_core
```

21 core tests cover deck composition, dealing/red-threes, every meld and
pile rule, going out, hand scoring, stock exhaustion, and a full
AI-vs-AI match played headlessly to completion. The app adds layout
tests (button row fits without overlap, Pause/All-AI hit-testing,
meld chips never overlap, hand cards stay clear of the buttons).

## Credits

Card art is the shared SVG set under `rust/klondike/assets/cards/`
(same as Klondike, Golf and Pyramid), rasterized at runtime with
`resvg` and falling back to drawn text faces when unavailable.
Rules follow classic (Hoyle-style) canasta with the simplifications
listed above.
