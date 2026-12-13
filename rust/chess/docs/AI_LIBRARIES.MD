# Chess AI libraries for Rust — survey and decision

This note records the survey behind the configurable AI difficulty
in `chess_core` (`src/ai.rs`). The question: *which Rust libraries
could provide the chess AI, and how should difficulty be exposed?*

**Decision:** keep the in-tree, dependency-free negamax search and
make its strength configurable via `chess_core::Difficulty`
(Novice/Casual/Skilled/Expert/Master = search depths 1–5, with
Novice additionally blundering 40% of the time). None of the
external crates below is a drop-in "best move at depth *n*" for
this codebase's own `ChessGame` type without either (a) replacing
the rules core as well, or (b) adding a runtime dependency on an
external engine binary. The two realistic upgrade paths — adopting
a rules crate for faster move generation, or bridging to Stockfish
over UCI — are sketched at the end, and `ChessGame::to_fen` was
added so either can be tried without a representation rewrite.

## Criteria

- **Drop-in fit:** can it answer "best move for this `ChessGame`"
  without replacing `chess_core`'s rules/move types?
- **Depth control:** can strength be dialed per move (search depth,
  skill level, or time)?
- **Dependencies:** pure Rust library vs. external binary at
  runtime; build complexity.
- **License:** permissive (MIT/Apache-2.0) preferred for this repo.
- **Maintenance:** release recency and download volume on crates.io
  (figures below are as fetched from the crates.io API during this
  survey).

## Candidates

### `chess` — fast move generator (no AI)

- Crate: <https://crates.io/crates/chess> · docs:
  <https://docs.rs/chess> · repo:
  <https://github.com/jordanbray/chess>
- Version surveyed: **3.2.0** (2021-03-12), ~199k downloads,
  licence **MIT**.
- What it is: a bitboard chess move generator with Zobrist hashing
  and both fast and feature-rich move enumeration. It is the
  foundation many Rust engines build on (including
  `chess-vector-engine` below), but it contains **no search and no
  evaluation** — an AI built on it still needs the negamax/alpha-beta
  and scoring code that already exists in `src/ai.rs`.
- Fit: good if move generation ever becomes the bottleneck
  (Master/depth-5 from the opening currently answers in well under
  a second, so it is not yet). Adopting it means replacing the
  rules core, not just the AI. Unmaintained since 2021.

### `shakmaty` — maintained rules library (no AI)

- Crate: <https://crates.io/crates/shakmaty> · repo:
  <https://github.com/niklasf/shakmaty> (the library behind Lichess)
- Version surveyed: **0.30.3**, ~554k downloads, licence
  **GPL-3.0-or-later**.
- What it is: chess and variant rules and operations — positions,
  legal move generation, FEN/PGN parsing, SAN, game-end detection.
  Like the `chess` crate it provides **no search/evaluation**; an
  engine still has to be written on top.
- Fit: the actively maintained choice if the rules core were ever
  replaced (variants, Chess960, robust FEN/PGN). The GPL licence
  is the main cost for a permissively-licensed repo; that, plus
  the core-replacement cost, is why it was not adopted here.

### `stockfish` — UCI wrapper around the Stockfish binary

- Crate: <https://crates.io/crates/stockfish> · docs:
  <https://docs.rs/stockfish> · repo:
  <https://github.com/AlanYChen/stockfish>
- Version surveyed: **0.2.11** (2025-05-31), ~10.6k downloads,
  licence **MIT OR Apache-2.0** (the wrapper; Stockfish itself is
  GPLv3).
- What it is: a light wrapper that spawns a Stockfish process and
  speaks UCI to it. Strength is grandmaster-level and trivially
  configurable (`go depth N`, Stockfish's Skill Level/Elo options)
  — this is the easiest way to get a *strong* AI.
- Fit: needs a `stockfish` binary on the target machine at
  runtime, and the position must be handed over as FEN
  (`ChessGame::to_fen` now produces exactly that). Sensible as an
  **optional** Expert/Master backend with the in-tree search as
  fallback when the binary is absent; not suitable as the only AI
  for a zero-dependency front-end or for CI machines without the
  binary installed.

### `chess-vector-engine` — pure-Rust engine with NNUE

- Crate: <https://crates.io/crates/chess-vector-engine> · docs:
  <https://docs.rs/chess-vector-engine> · repo:
  <https://github.com/chessvector/chess-vector-engine>
- Version surveyed: **0.5.1** (2025-07-22), ~5.5k downloads,
  licence **MIT OR Apache-2.0**.
- What it is: a complete Rust chess engine — hybrid vector/NNUE
  evaluation, PVS tactical search (14+ ply advertised), opening
  book, and a UCI front-end — built on the `chess` crate's
  `Board` type.
- Fit: the strongest *pure-Rust* option surveyed, but a large
  dependency (~34k lines, GPU/NNUE features) coupled to the
  `chess` crate's board representation rather than this repo's
  `ChessGame`. Adopting it means converting positions
  (`ChessGame::to_fen` → `chess::Board::from_str`) on every AI
  turn and accepting the extra build weight. Worth revisiting only
  if "much stronger than depth 5" becomes a requirement while an
  external binary stays unacceptable.

### `lazychess` — rules + UCI analysis toolkit

- Crate: <https://crates.io/crates/lazychess> · docs:
  <https://docs.rs/lazychess> · repo:
  <https://github.com/OhMyDitzzy/LazyChess>
- Version surveyed: **0.1.2** (2026-03-31), ~860 downloads,
  licence **MIT**.
- What it is: a complete FIDE rules implementation (castling,
  en passant, promotion, all draw conditions) with FEN/PGN
  serialisation and UCI communication. Its headline feature is a
  move-classification *analyzer* (`AnalyzerConfig::depth(n)`,
  `movetime(ms)`) that drives an external UCI engine process to
  annotate games.
- Fit: like `shakmaty`/`chess` it is primarily a rules library,
  and its analysis strength comes from an external UCI engine —
  so it does not supply a self-contained best-move search either.
  New and lightly downloaded; no advantage over the existing core
  for this project's needs today.

## Comparison

| Library | Provides | AI search included? | Runtime binary? | Licence | Maintained? |
|---------|----------|--------------------|-----------------|---------|-------------|
| `chess` 3.2.0 | Move generation, hashing | No — bring your own search | No | MIT | No (2021) |
| `shakmaty` 0.30.3 | Rules, FEN/PGN, variants | No — bring your own search | No | GPL-3.0-or-later | Yes (Lichess) |
| `stockfish` 0.2.11 | UCI process wrapper | Yes — via Stockfish | **Yes** | MIT OR Apache-2.0 | Yes (2025) |
| `chess-vector-engine` 0.5.1 | Full engine + UCI | Yes — NNUE search | No | MIT OR Apache-2.0 | Yes (2025) |
| `lazychess` 0.1.2 | Rules, FEN/PGN, UCI analyzer | Only via external UCI engine | For analysis | MIT | New (2026) |
| in-tree `ai.rs` | Negamax + alpha-beta on `ChessGame` | Yes — material eval | No | this repo | this repo |

## What shipped: `Difficulty`

`chess_core::Difficulty` maps a strength name to a search depth
(in plies, root move included) and a blunder rate:

| Difficulty | Depth | Blunder rate | Notes |
|------------|-------|--------------|-------|
| Novice | 1 | 40% random legal move | beatable by beginners |
| Casual | 2 | 0% | default; identical to the historical `best_move` |
| Skilled | 3 | 0% | |
| Expert | 4 | 0% | |
| Master | 5 | 0% | ~0.4 s from the opening in a debug build |

Entry points:

- `best_move(game, player)` — unchanged historical behaviour
  (Casual depth, deterministic), kept for existing callers/tests.
- `best_move_with_depth(game, player, depth)` — explicit depth.
- `best_move_with_difficulty(game, player, difficulty)` —
  difficulty with a time-based seed.
- `best_move_with_difficulty_seeded(game, player, difficulty, seed)`
  — reproducible randomness (tests/demos); only Novice reads the
  seed.

The ggez front-end exposes the same levels three ways: the `D`
key cycles them in the menu (and during play, `D` with Shift goes
back down), the status line shows the active level whenever a
side is AI-controlled, and the environment variables
`CHESS_DIFFICULTY` / `CHESS_AI_DIFFICULTY` select the starting
level (`novice|casual|skilled|expert|master` or `1`–`5`).

## Future upgrade paths

1. **Stronger play, optional binary:** add an optional
   Stockfish-backed `best_move` that spawns the engine named by
   an env var, sends `position fen <ChessGame::to_fen>`, maps
   `Difficulty` to `go depth` / Skill Level, and falls back to
   the in-tree search when spawning fails.
2. **Faster/deeper search, pure Rust:** port the search onto the
   `chess` crate (MIT, but unmaintained) or `shakmaty`
   (maintained, GPL) behind a feature flag, converting via FEN.
3. **Strong pure-Rust engine:** evaluate `chess-vector-engine`
   conversion overhead and build weight against path 1.
