# Game Design Document — Board Games

**Genre:** Traditional board games & solitaire · **Audience:** Casual
gamers, card-game fans · **Platforms:** Desktop and mobile

## Elevator Pitch
Windows used to ship with minesweeper, solitaire, and pinball without any internet connectivity. The fact that all things are now connected to the internet also means that all things can have adds served to them. Even very simple apps are now free with adds. This app offers a way for users to enjoy very basic card and board games without being subjected to these adds.

These games are quick 5 - 10 minute sessions in most cases.

One app, a shelf of classic board games: Checkers (local or online),
Klondike, Spider Solitaire, Chess, TriPeaks, and Golf. Pick a game
from the front page and
you're playing in seconds — familiar rules, clean presentation, no
friction.

## Vision

A collection where each game stands on its own but they feel like family.
The game-select page is the product's storefront: browse, pick, play.
Games should be easy to pick up cold and satisfying to replay.

## Who It's For

- Casual players who want a quick game without installing five apps.
- Card-game and board-game regulars who expect correct rules and undo.
- Anyone looking for a Checkers game they can play against a friend
  online.

## Core Pillars

- **One home for many games** — a front-page selector launches each game
  directly; adding a new game means adding a tile, not a new app.
- **Correct rules, always** — every game follows its standard ruleset;
  solitaire titles include undo and auto-complete so bad luck is never
  the only reason you lose.
- **Casual-friendly** — local play everywhere, simple controls, short
  sessions. Online play exists only where it adds value (Checkers).
- **Consistent look** — shared card art and theming across the solitaire
  titles so the collection feels cohesive.

## The Games

### Checkers

English draughts — the classic checkers ruleset. Play locally against a
computer opponent, or online against a friend in real time. Includes
sign-in so online play is quick to start.

- **Mockup:** [`../mockups/checkers.drawio`](../mockups/checkers.drawio)

- **Modes:** Local Human vs. AI, online Human vs. Human.
- **Online:** host a game and share it, or join a friend's game from a
  list of open games.
- **Accounts:** email/password or play anonymously; anonymous players can
  upgrade to a permanent account later.

### Klondike Solitaire

The classic Klondike ruleset: stock and waste, seven tableau columns,
foundations from Ace up. Draw-1 or Draw-3, undo, auto-to-foundations,
and instant win/lose detection.

- **Mockup:** [`klondike/board_setup.drawio`](klondike/board_setup.drawio) — see also [`klondike/BOARD_SETUP.MD`](klondike/BOARD_SETUP.MD)

### Spider Solitaire

Two-deck Spider Solitaire: ten tableau columns built down King→Ace in
same-suit runs, automatic run removal, stock deals, and undo.

- **Mockup:** [`../mockups/spider.drawio`](../mockups/spider.drawio)

### TriPeaks Solitaire

Three overlapping peaks of face-down cards uncovered as their coverers
are cleared, over a ten-card face-up base row. Play exposed tableau
cards onto the waste when ranks are one apart (Ace wraps on King),
turn the stock one card at a time, and undo freely.

- **Mockup:** [`../mockups/tripeaks.drawio`](../mockups/tripeaks.drawio)

### Golf Solitaire

Four face-up tableau piles of seven cards; only a pile's top card can
move. Play a pile top onto the waste when ranks are one apart (Ace
wraps on King), turn the stock one card at a time, and undo freely.
Score is the cards left in the tableau — 0 holes out.

- **Mockup:** [`../mockups/golf.drawio`](../mockups/golf.drawio)

## Gameplay Loop

Launch the app → pick a game from the selector → play a session →
return to the selector for the next game. Solitaire sessions are
self-contained: deal, play, undo when needed, win or restart. Checkers
supports longer sessions, online lobbies, and rematches.

## Art Direction

Card art is shared across the solitaire games for visual consistency.
The selector and chrome stay clean and minimal — the games are the
content, the UI should get out of the way.

## Success Criteria

- A new player can start any game within 10 seconds of launching.
- Solitaire rules are correct and forgiving (undo, auto-complete).
- Checkers online play is reliable enough to finish a full game.

## Out of Scope (for now)

Scoring or leaderboards beyond basic win/lose, cloud saves across
devices, achievements, and additional solitaire variants (FreeCell,
Pyramid) — natural candidates for future additions to the shelf.
