//! A simple greedy autoplay AI for Klondike.
//!
//! The AI repeatedly picks the single best legal move by a fixed
//! priority order and applies it through the normal core rules API, so
//! autoplay can never produce an illegal position:
//!
//! 1. Tableau-to-tableau moves that reveal a face-down card.
//! 2. "Safe" foundation moves: a card may go up when every lower card
//!    of the opposite colour is already on a foundation (both opposite
//!    foundations are at least `rank - 1` high), so the card is never
//!    needed again as a tableau landing spot. Once no card is hidden
//!    and the stock is empty, every foundation move counts as safe.
//! 3. Waste-to-tableau moves, which progress through the stock.
//! 4. Other tableau-to-tableau moves (consolidating runs, freeing a
//!    pile for a King, ...).
//! 5. Foundation retreat moves, when the config allows retreat.
//! 6. Drawing from the stock, or redealing the waste.
//! 7. Unsafe foundation moves, as a last resort before giving up.
//!
//! Greedy play can cycle (shuffle a run back and forth, redeal the
//! stock forever), so [`Autoplay`] remembers every position it has
//! produced and never picks a move that revisits one. Every step
//! therefore reaches a brand-new state, and [`Autoplay::play`] always
//! terminates: it stops when the game is won, when no unvisited move
//! remains, or when the caller's step budget runs out.
//!
//! This is deliberately a simple heuristic player, not a solver: it
//! wins some deals (notably any fully revealed endgame) and gets stuck
//! on others. It is meant for watching a game play itself, and as a
//! baseline for tests and demos.

use crate::card::{Card, Suit};
use crate::game::{
    KlondikeGame, Source, TableauIndex, can_place_on_foundation, can_place_on_tableau,
    is_valid_sequence,
};
use std::collections::HashSet;

/// One action the autoplay AI can take, expressed in the same terms as
/// the manual core API so it can be applied (or displayed) directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutoplayMove {
    /// Draw `draw_count` cards from the stock, or redeal the waste when
    /// the stock is empty.
    DrawStock,
    /// Move the top card of `source` to its suit's foundation.
    ToFoundation(Source),
    /// Move the cards of `source` onto tableau pile `dest`.
    ToTableau { source: Source, dest: TableauIndex },
}

/// Summary of a finished [`Autoplay::play`] run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AutoplayReport {
    /// Actions applied before stopping.
    pub moves: usize,
    /// Whether the game ended in a win.
    pub won: bool,
    /// Whether play stopped because the step budget ran out (as opposed
    /// to winning or running out of unvisited moves).
    pub hit_step_limit: bool,
}

/// Greedy autoplay player. Holds the hashes of the positions already
/// visited so it cannot loop; create a fresh one per game (or per
/// autoplay session) via [`Autoplay::new`]. Hashes (not full position
/// keys) keep the per-position memory at 8 bytes, so a long autoplay
/// run cannot grow an unbounded set of full keys.
#[derive(Clone, Debug, Default)]
pub struct Autoplay {
    visited: HashSet<u64>,
}

impl Autoplay {
    pub fn new() -> Autoplay {
        Autoplay {
            visited: HashSet::new(),
        }
    }

    /// The best next move for `game` that leads to a position this
    /// player has not produced before, or `None` when the game is won
    /// or every legal move would revisit a known position. The returned
    /// move is expected to be applied with [`apply_move`] before the
    /// next call; the visited set is updated as moves are chosen.
    pub fn next_move(&mut self, game: &KlondikeGame) -> Option<AutoplayMove> {
        if game.is_won() {
            return None;
        }
        self.visited.insert(state_hash(game));
        for mv in candidate_moves(game) {
            // Simulate on a history-free clone: the undo history grows
            // by a full snapshot per applied move, so cloning it for
            // every candidate would make each step slower (and the
            // window less responsive) the longer autoplay runs.
            let mut next = game.clone_without_history();
            if apply_move(&mut next, mv) && self.visited.insert(state_hash(&next)) {
                return Some(mv);
            }
        }
        None
    }

    /// Plays `game` to a win, a dead end, or `max_steps` applied moves,
    /// whichever comes first. Returns a summary of the run.
    pub fn play(&mut self, game: &mut KlondikeGame, max_steps: usize) -> AutoplayReport {
        let mut moves = 0;
        let mut hit_step_limit = false;
        while !game.is_won() {
            if moves >= max_steps {
                hit_step_limit = true;
                break;
            }
            match self.next_move(game) {
                Some(mv) if apply_move(game, mv) => moves += 1,
                _ => break,
            }
        }
        AutoplayReport {
            moves,
            won: game.is_won(),
            hit_step_limit,
        }
    }
}

/// One-shot convenience wrapper: plays `game` with a fresh [`Autoplay`]
/// player. See [`Autoplay::play`].
pub fn autoplay(game: &mut KlondikeGame, max_steps: usize) -> AutoplayReport {
    Autoplay::new().play(game, max_steps)
}

/// Applies an [`AutoplayMove`] through the normal core rules API.
/// Returns whether the move was legal and actually happened.
pub fn apply_move(game: &mut KlondikeGame, mv: AutoplayMove) -> bool {
    match mv {
        AutoplayMove::DrawStock => game.draw_from_stock(),
        AutoplayMove::ToFoundation(source) => game.move_to_foundation(source),
        AutoplayMove::ToTableau { source, dest } => game.move_to_tableau(source, dest),
    }
}

/// All legal moves for `game`, best first (see the module docs for the
/// priority order). Moves are judged by result novelty in
/// [`Autoplay::next_move`]; this list only encodes preference.
fn candidate_moves(game: &KlondikeGame) -> Vec<AutoplayMove> {
    let mut reveal_moves = Vec::new();
    let mut safe_foundation_moves = Vec::new();
    let mut waste_to_tableau_moves = Vec::new();
    let mut tableau_moves = Vec::new();
    let mut retreat_moves = Vec::new();
    let mut unsafe_foundation_moves = Vec::new();

    // Foundation moves from the waste top and each tableau top.
    for source in foundation_sources(game) {
        let card = top_card(game, source);
        if let Some(card) = card
            && can_place_on_foundation(card, game.foundation_for(card.suit))
        {
            let mv = AutoplayMove::ToFoundation(source);
            if foundation_move_is_safe(game, card) {
                safe_foundation_moves.push(mv);
            } else {
                unsafe_foundation_moves.push(mv);
            }
        }
    }

    // Waste top onto any tableau pile that accepts it.
    if let Some(&card) = game.waste.last() {
        for (dest, dest_pile) in game.tableau.iter().enumerate() {
            if can_place_on_tableau(card, dest_pile) {
                waste_to_tableau_moves.push(AutoplayMove::ToTableau {
                    source: Source::Waste,
                    dest,
                });
            }
        }
    }

    // Tableau runs onto other tableau piles. A move "reveals" when the
    // card directly below the run is face-down and flips up.
    for (pile_idx, pile) in game.tableau.iter().enumerate() {
        for start in 0..pile.len() {
            if !is_valid_sequence(&pile[start..]) {
                continue;
            }
            let reveals = start > 0 && !pile[start - 1].face_up;
            for (dest, dest_pile) in game.tableau.iter().enumerate() {
                let is_noop = start == 0 && dest_pile.is_empty();
                if dest == pile_idx || is_noop || !can_place_on_tableau(pile[start], dest_pile) {
                    continue;
                }
                let mv = AutoplayMove::ToTableau {
                    source: Source::Tableau {
                        pile: pile_idx,
                        start,
                    },
                    dest,
                };
                if reveals {
                    reveal_moves.push(mv);
                } else {
                    tableau_moves.push(mv);
                }
            }
        }
    }

    // Foundation tops back onto the tableau, when retreat is enabled.
    if game.config.allow_foundation_retreat {
        for (index, pile) in game.foundations.iter().enumerate() {
            let Some(&top) = pile.last() else {
                continue;
            };
            for (dest, dest_pile) in game.tableau.iter().enumerate() {
                if can_place_on_tableau(top, dest_pile) {
                    retreat_moves.push(AutoplayMove::ToTableau {
                        source: Source::Foundation(index),
                        dest,
                    });
                }
            }
        }
    }

    let mut moves = Vec::new();
    moves.extend(reveal_moves);
    moves.extend(safe_foundation_moves);
    moves.extend(waste_to_tableau_moves);
    moves.extend(tableau_moves);
    moves.extend(retreat_moves);
    if !game.stock.is_empty() || game.can_redeal() {
        moves.push(AutoplayMove::DrawStock);
    }
    moves.extend(unsafe_foundation_moves);
    moves
}

/// Sources that can feed a foundation: the waste top first, then each
/// tableau pile top (mirroring `auto_to_foundations` order).
fn foundation_sources(game: &KlondikeGame) -> Vec<Source> {
    let mut sources = Vec::new();
    if game.waste.last().is_some() {
        sources.push(Source::Waste);
    }
    for (pile_idx, pile) in game.tableau.iter().enumerate() {
        if pile.last().is_some_and(|card| card.face_up) {
            sources.push(Source::Tableau {
                pile: pile_idx,
                start: pile.len() - 1,
            });
        }
    }
    sources
}

/// The single card `source` would move to a foundation, if any.
fn top_card(game: &KlondikeGame, source: Source) -> Option<Card> {
    match source {
        Source::Waste => game.waste.last().copied(),
        Source::Tableau { pile, start } => {
            game.tableau.get(pile).and_then(|p| p.get(start)).copied()
        }
        Source::Foundation(index) => game.foundations.get(index).and_then(|p| p.last()).copied(),
    }
}

/// Whether sending `card` to its foundation cannot strand a card that
/// still needs it as a tableau landing spot: both opposite-colour
/// foundations must already be at least `card.rank - 1` high (so every
/// lower opposite-colour card is already up). In a fully revealed
/// endgame (nothing face-down, stock empty) every move is safe.
fn foundation_move_is_safe(game: &KlondikeGame, card: Card) -> bool {
    if game.stock.is_empty() && game.face_down_count() == 0 {
        return true;
    }
    let needed = card.rank.saturating_sub(1);
    let opposite_min = Suit::ALL
        .iter()
        .filter(|suit| suit.is_red() != card.is_red())
        .map(|suit| game.foundations[suit.index()].len() as u8)
        .min()
        .unwrap_or(0);
    opposite_min >= needed
}

/// Compact, history-free fingerprint of everything that affects future
/// play: stock, waste, foundations, tableau (suit, rank, face state,
/// order, pile lengths) and — only when the config bounds redeals —
/// passes used. `moves_made` is deliberately excluded (it changes on
/// every action and would defeat loop detection), and so is
/// `passes_used` for unlimited-pass games: there it never affects
/// future options, and including it would make endless redeal cycles
/// look like an endless stream of new positions.
fn state_key(game: &KlondikeGame) -> Vec<u8> {
    let capacity = (game.stock.len() + game.waste.len() + game.foundation_count() + 52) * 2 + 16;
    let mut key = Vec::with_capacity(capacity);
    push_pile(&mut key, &game.stock);
    push_pile(&mut key, &game.waste);
    for pile in &game.foundations {
        push_pile(&mut key, pile);
    }
    for pile in &game.tableau {
        push_pile(&mut key, pile);
    }
    if game.config.pass_limit.is_some() {
        key.extend_from_slice(&(game.passes_used as u32).to_le_bytes());
    }
    key
}

/// FNV-1a hash of [`state_key`], used for the autoplay visited set.
/// A hash collision can only make the heuristic player stop early —
/// never produce an illegal move — unlike the exact keys the
/// winnability solver relies on.
fn state_hash(game: &KlondikeGame) -> u64 {
    const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = FNV_OFFSET_BASIS;
    for byte in state_key(game) {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn push_pile(key: &mut Vec<u8>, pile: &[Card]) {
    key.push(pile.len() as u8);
    for card in pile {
        key.push(((card.suit.index() as u8) << 4) | card.rank);
        key.push(u8::from(card.face_up));
    }
}

/// Determines if `game` is winnable with perfect information using a DFS
/// solver over reachable states up to `max_nodes`.
pub fn is_winnable(game: &KlondikeGame) -> bool {
    is_winnable_with_budget(game, 50_000)
}

pub fn is_winnable_with_budget(game: &KlondikeGame, max_nodes: usize) -> bool {
    if game.is_won() {
        return true;
    }
    let mut visited = HashSet::new();
    // Search nodes never need undo history (see `clone_without_history`).
    let mut stack = vec![game.clone_without_history()];
    let mut nodes_visited = 0;

    while let Some(current) = stack.pop() {
        if current.is_won() {
            return true;
        }
        nodes_visited += 1;
        if nodes_visited > max_nodes {
            break;
        }

        let key = state_key(&current);
        if !visited.insert(key) {
            continue;
        }

        let moves = candidate_moves(&current);
        for mv in moves.into_iter().rev() {
            let mut next = current.clone_without_history();
            if apply_move(&mut next, mv) {
                let next_key = state_key(&next);
                if !visited.contains(&next_key) {
                    stack.push(next);
                }
            }
        }
    }
    false
}
