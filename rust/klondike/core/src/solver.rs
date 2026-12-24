//! Exact Klondike solver backed by the [`lonelybot`] engine.
//!
//! Unlike the greedy [`Autoplay`](crate::ai::Autoplay) player, this
//! module runs a real depth-first search over the deal's state space
//! (with transposition tables and dominance pruning) and returns a
//! complete winning line — or reports that the deal is unsolvable,
//! the search budget ran out, or the position cannot be handed to the
//! engine at all.
//!
//! The engine solves *thoughtful* Klondike: it knows the identity of
//! every face-down card (our tableau stores them, so the information
//! is available). Its rules assumptions differ from [`GameConfig`] in
//! two ways:
//!
//! - **Unlimited stock passes.** The engine redeals forever; a game
//!   with `pass_limit` set may diverge mid-line (reported as
//!   [`SolveStatus::Diverged`]).
//! - **Foundation retreat allowed.** The engine may move foundation
//!   tops back to the tableau even when `allow_foundation_retreat`
//!   is false; such moves fail to apply and also surface as
//!   `Diverged` (with the still-valid prefix of moves).
//!
//! Only positions dealt from a full 52-card deck carry the stock
//! template the engine needs (see
//! [`KlondikeGame::stock_template`](crate::game::KlondikeGame));
//! anything else returns [`SolveStatus::Unsupported`].
//!
//! Solving is CPU-bound and can take a while on hard deals — use
//! [`solve_line_with_budget`] on memory- or latency-constrained
//! targets (e.g. mobile) and apply the returned moves incrementally
//! with [`apply_move`](crate::ai::apply_move).

use std::cell::Cell;
use std::num::NonZeroU8;

use arrayvec::ArrayVec;
use lonelybot::card::Card as LonelyCard;
use lonelybot::convert::convert_moves;
use lonelybot::deck::Deck;
use lonelybot::solver::{SearchResult, solve_with_tracking};
use lonelybot::standard::{N_HIDDEN_MAX, N_OPEN_MAX, Pos, StandardMove, StandardSolitaire};
use lonelybot::state::Solitaire;
use lonelybot::tracking::{EmptySearchStats, TerminateSignal};

use crate::ai::{AutoplayMove, apply_move};
use crate::card::{Card, Suit};
use crate::game::{KlondikeGame, NUM_TABLEAU_PILES, STOCK_DECK_CARDS};

/// Default cap on solver state visits for [`solve_line`]. The engine
/// checks the budget once per visited state; ~1M visits is well under
/// a second on desktop hardware but may still be too slow for a phone
/// — pass a smaller budget there.
pub const DEFAULT_SOLVE_BUDGET: usize = 1_000_000;

/// Outcome of a [`solve_line`] run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveStatus {
    /// A complete winning line was found; `moves` wins the deal when
    /// applied in order.
    Solved,
    /// The engine proved no winning line exists for this deal.
    Unsolvable,
    /// The position cannot be represented for the engine (short or
    /// custom deck, inconsistent piles, unsupported draw count).
    Unsupported,
    /// The visit budget ran out before the search finished.
    Terminated,
    /// The engine produced a line our rules rejected partway —
    /// typically a `pass_limit` or `allow_foundation_retreat`
    /// mismatch. `moves` holds the valid prefix that was applied.
    Diverged,
}

/// Result of a solver run: the status plus the translated move line
/// (complete on `Solved`, a valid prefix otherwise).
#[derive(Clone, Debug)]
pub struct SolveLine {
    pub status: SolveStatus,
    pub moves: Vec<AutoplayMove>,
}

/// Soft visit cap checked by the engine once per visited state.
/// `Cell` keeps [`TerminateSignal`] object-safe without atomics —
/// the solver is single-threaded.
struct VisitBudget {
    remaining: Cell<usize>,
}

impl VisitBudget {
    fn new(budget: usize) -> VisitBudget {
        VisitBudget {
            remaining: Cell::new(budget),
        }
    }
}

impl TerminateSignal for VisitBudget {
    fn is_terminated(&self) -> bool {
        let remaining = self.remaining.get();
        if remaining == 0 {
            return true;
        }
        self.remaining.set(remaining - 1);
        false
    }
}

/// Solves `game` with [`DEFAULT_SOLVE_BUDGET`]. See the module docs
/// for rule assumptions and [`solve_line_with_budget`] to tune the
/// search effort.
pub fn solve_line(game: &KlondikeGame) -> SolveLine {
    solve_line_with_budget(game, DEFAULT_SOLVE_BUDGET)
}

/// Solves `game`, giving up after roughly `max_visits` explored
/// states. Returns a [`SolveLine`] describing the outcome; on
/// `Solved` the moves win the deal when applied in order through
/// [`apply_move`].
pub fn solve_line_with_budget(game: &KlondikeGame, max_visits: usize) -> SolveLine {
    let Some(standard) = build_standard(game) else {
        return SolveLine {
            status: SolveStatus::Unsupported,
            moves: Vec::new(),
        };
    };

    let mut state = Solitaire::from(&standard);
    let (result, history) = solve_with_tracking(
        &mut state,
        &EmptySearchStats {},
        &VisitBudget::new(max_visits),
    );

    let status = match result {
        SearchResult::Solved => SolveStatus::Solved,
        SearchResult::Unsolvable => SolveStatus::Unsolvable,
        SearchResult::Terminated | SearchResult::Crashed => SolveStatus::Terminated,
    };
    let Some(history) = history else {
        return SolveLine {
            status,
            moves: Vec::new(),
        };
    };

    // Replay the engine's abstract moves as concrete StandardMoves on
    // a scratch copy, then translate each into our move type while
    // applying it to a second scratch game — so every returned move
    // is verified legal under our rules.
    let mut standard = standard;
    let Ok(engine_moves) = convert_moves(&mut standard, &history) else {
        return SolveLine {
            status: SolveStatus::Diverged,
            moves: Vec::new(),
        };
    };

    let mut scratch = game.clone_without_history();
    let mut moves = Vec::with_capacity(engine_moves.len());
    for engine_move in &engine_moves {
        let Some(mv) = translate_move(&scratch, engine_move) else {
            return SolveLine {
                status: SolveStatus::Diverged,
                moves,
            };
        };
        if !apply_move(&mut scratch, mv) {
            return SolveLine {
                status: SolveStatus::Diverged,
                moves,
            };
        }
        moves.push(mv);
    }

    SolveLine { status, moves }
}

/// Rebuilds the engine's midgame position from `game`, or `None`
/// when the position cannot be represented (no stock template, bad
/// draw count, inconsistent card set, or stock order that doesn't
/// match the deal template).
fn build_standard(game: &KlondikeGame) -> Option<StandardSolitaire> {
    let template = game.stock_template.as_deref()?;
    if template.len() != STOCK_DECK_CARDS {
        return None;
    }
    let draw_step = u8::try_from(game.config.draw_count).ok()?;
    let draw_step = NonZeroU8::new(draw_step)?;

    if !position_is_full_deck(game) || !stock_is_subsequence(game, template) {
        return None;
    }

    let mut hidden_piles: [ArrayVec<LonelyCard, N_HIDDEN_MAX>; NUM_TABLEAU_PILES] =
        Default::default();
    let mut open_piles: [ArrayVec<LonelyCard, N_OPEN_MAX>; NUM_TABLEAU_PILES] = Default::default();
    for (pile_idx, pile) in game.tableau.iter().enumerate() {
        // Face-down cards form a prefix; everything after the first
        // face-up card must be face-up (the deal invariant).
        let first_up = pile
            .iter()
            .position(|card| card.face_up)
            .unwrap_or(pile.len());
        if pile[first_up..].iter().any(|card| !card.face_up) {
            return None;
        }
        for card in &pile[..first_up] {
            hidden_piles[pile_idx].try_push(to_lonelybot(*card)).ok()?;
        }
        for card in &pile[first_up..] {
            open_piles[pile_idx].try_push(to_lonelybot(*card)).ok()?;
        }
    }

    // The engine stores foundations as per-suit heights in suit order
    // Hearts, Diamonds, Clubs, Spades; ours are pile-indexed and a
    // pile's suit is whatever its bottom card is (see
    // `GameConfig::open_foundations`).
    let mut stack = [0u8; 4];
    for suit in Suit::ALL {
        stack[lonelybot_suit(suit) as usize] = game.foundation_height_for_suit(suit) as u8;
    }

    // Deck contents are waste (draw order) followed by stock (draw
    // order); `draw_cur` is the waste card count.
    let mut current_cards = Vec::with_capacity(game.waste.len() + game.stock.len());
    current_cards.extend(game.waste.iter().map(|card| to_lonelybot(*card)));
    current_cards.extend(game.stock.iter().rev().map(|card| to_lonelybot(*card)));
    let draw_cur = u8::try_from(game.waste.len()).ok()?;

    let template_cards: [LonelyCard; STOCK_DECK_CARDS] = template
        .iter()
        .map(|card| to_lonelybot(*card))
        .collect::<Vec<LonelyCard>>()
        .try_into()
        .ok()?;
    let deck = Deck::from_midgame(&current_cards, draw_cur, draw_step, &template_cards);

    Some(StandardSolitaire::from_midgame(
        hidden_piles,
        open_piles,
        stack,
        deck,
        true,
    ))
}

/// Every card of a standard deal appears exactly once across tableau,
/// stock, waste, and foundations (52 distinct cards).
fn position_is_full_deck(game: &KlondikeGame) -> bool {
    let mut seen = 0u64;
    let mut mark = |card: &Card| {
        let bit = 1u64 << (card.suit.index() * 13 + usize::from(card.rank) - 1);
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
        true
    };
    game.tableau
        .iter()
        .flatten()
        .chain(&game.stock)
        .chain(&game.waste)
        .all(&mut mark)
        && game.foundations.iter().flatten().all(mark)
        && seen.count_ones() == 52
}

/// The remaining waste+stock cards must appear in the same order as
/// the deal template (the engine panics otherwise).
fn stock_is_subsequence(game: &KlondikeGame, template: &[Card]) -> bool {
    let mut remaining = template.iter();
    let mut in_order = |card: &Card| {
        remaining
            .by_ref()
            .any(|template_card| same_card(template_card, card))
    };
    game.waste.iter().all(&mut in_order) && game.stock.iter().rev().all(&mut in_order)
}

fn same_card(a: &Card, b: &Card) -> bool {
    a.suit == b.suit && a.rank == b.rank
}

/// Our [`Card`] has no face state in the engine; suit and rank carry
/// over. Engine suits are Hearts=0, Diamonds=1, Clubs=2, Spades=3;
/// engine ranks are 0 (Ace) through 12 (King).
fn to_lonelybot(card: Card) -> LonelyCard {
    LonelyCard::new(card.rank - 1, lonelybot_suit(card.suit))
}

fn lonelybot_suit(suit: Suit) -> u8 {
    match suit {
        Suit::Hearts => 0,
        Suit::Diamonds => 1,
        Suit::Clubs => 2,
        Suit::Spades => 3,
    }
}

fn our_suit(suit: u8) -> Option<Suit> {
    match suit {
        0 => Some(Suit::Hearts),
        1 => Some(Suit::Diamonds),
        2 => Some(Suit::Clubs),
        3 => Some(Suit::Spades),
        _ => None,
    }
}

/// Translates one engine [`StandardMove`] into our [`AutoplayMove`]
/// against the *current* scratch position `game` (needed to resolve
/// which tableau run a `Pile → Pile` move refers to).
fn translate_move(game: &KlondikeGame, mv: &StandardMove) -> Option<AutoplayMove> {
    let (from, to) = (mv.from, mv.to);
    match (from, to) {
        (Pos::Deck, Pos::Deck) => Some(AutoplayMove::DrawStock),
        (Pos::Deck, Pos::Pile(dest)) => Some(AutoplayMove::ToTableau {
            source: crate::game::Source::Waste,
            dest: dest as usize,
        }),
        (Pos::Deck, Pos::Stack(_)) => Some(AutoplayMove::ToFoundation(crate::game::Source::Waste)),
        (Pos::Pile(pile), Pos::Pile(dest)) => {
            let start = card_index_in_pile(game, pile as usize, mv.card)?;
            Some(AutoplayMove::ToTableau {
                source: crate::game::Source::Tableau {
                    pile: pile as usize,
                    start,
                },
                dest: dest as usize,
            })
        }
        (Pos::Pile(pile), Pos::Stack(_)) => {
            let start = game.tableau.get(pile as usize)?.len().checked_sub(1)?;
            Some(AutoplayMove::ToFoundation(crate::game::Source::Tableau {
                pile: pile as usize,
                start,
            }))
        }
        (Pos::Stack(suit), Pos::Pile(dest)) => {
            let suit = our_suit(suit)?;
            // Engine stacks are per-suit; our piles are suit-locked by
            // their bottom card, so resolve the pile holding `suit`.
            let pile = game.foundation_pile_of_suit(suit)?;
            Some(AutoplayMove::ToTableau {
                source: crate::game::Source::Foundation(pile),
                dest: dest as usize,
            })
        }
        _ => None,
    }
}

/// Index of the engine card `card` inside our tableau pile `pile`
/// (piles share bottom-first order in both representations).
fn card_index_in_pile(game: &KlondikeGame, pile: usize, card: LonelyCard) -> Option<usize> {
    let suit = our_suit(card.suit())?;
    let rank = card.rank() + 1;
    game.tableau
        .get(pile)?
        .iter()
        .position(|c| c.suit == suit && c.rank == rank)
}
