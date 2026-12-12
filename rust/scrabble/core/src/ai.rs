//! Greedy one-ply AI: simulates every dictionary word in every
//! placement that the current rack can supply, and takes the
//! highest-scoring legal play. Deliberately simple (like the AIs in
//! `rust/checkers`/`rust/mancala`): it does not plan exchanges,
//! consider board position beyond the immediate score, or track
//! unseen tiles. Returns `None` when no word can be played, in
//! which case the caller should pass (or exchange).

use crate::board::BOARD_SIZE;
use crate::dictionary::all_words;
use crate::game::{Play, ScrabbleGame};

/// Highest-scoring [`Play`] available to `player` (assumed to be
/// the side to move; if it is not, `None` is returned).
pub fn best_play(game: &ScrabbleGame, player: usize) -> Option<(Play, u32)> {
    if game.is_game_over() || game.current_player != player {
        return None;
    }
    let rack: Vec<char> = game.rack(player).iter().map(|t| t.letter).collect();
    let board_empty = game.is_board_empty();
    let mut best: Option<(Play, u32)> = None;
    for word in all_words() {
        let len = word.len();
        for horizontal in [true, false] {
            let xs: Vec<usize> = if horizontal {
                (0..=BOARD_SIZE - len).collect()
            } else {
                (0..BOARD_SIZE).collect()
            };
            let ys: Vec<usize> = if horizontal {
                (0..BOARD_SIZE).collect()
            } else {
                (0..=BOARD_SIZE - len).collect()
            };
            for &y in &ys {
                for &x in &xs {
                    // Letters the rack must supply for this placement.
                    let mut need: Vec<char> = Vec::new();
                    let mut fits = true;
                    let mut has_new = false;
                    for (i, ch) in word.chars().enumerate() {
                        let (cx, cy) = if horizontal { (x + i, y) } else { (x, y + i) };
                        match game.tile_at(cx, cy) {
                            Some(tile) => {
                                if tile.letter != ch {
                                    fits = false;
                                    break;
                                }
                            }
                            None => {
                                need.push(ch);
                                has_new = true;
                            }
                        }
                    }
                    if !fits || !has_new || need.len() > rack.len() {
                        continue;
                    }
                    // Rack multiset check, blanks covering shortages.
                    let mut have = rack.clone();
                    let mut play_word = word.to_string();
                    let mut ok = true;
                    for (i, ch) in word.chars().enumerate() {
                        let (cx, cy) = if horizontal { (x + i, y) } else { (x, y + i) };
                        if game.tile_at(cx, cy).is_some() {
                            continue;
                        }
                        if let Some(pos) = have.iter().position(|&r| r == ch) {
                            have.remove(pos);
                        } else if let Some(pos) = have.iter().position(|&r| r == ' ') {
                            have.remove(pos);
                            // Mark blank use with a lower-case letter.
                            let idx = if horizontal { cx - x } else { cy - y };
                            play_word
                                .replace_range(idx..idx + 1, &ch.to_ascii_lowercase().to_string());
                        } else {
                            ok = false;
                            break;
                        }
                    }
                    if !ok {
                        continue;
                    }
                    if board_empty
                        && !((x..x + len).contains(&7) && y == 7 && horizontal
                            || (y..y + len).contains(&7) && x == 7 && !horizontal)
                    {
                        continue;
                    }
                    let play = Play {
                        x,
                        y,
                        horizontal,
                        word: play_word,
                    };
                    if let Ok(score) = game.score_play(&play)
                        && best.as_ref().is_none_or(|(_, s)| score > *s)
                    {
                        best = Some((play, score));
                    }
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::ScrabbleGame;

    #[test]
    fn ai_finds_an_opening_play() {
        let game = ScrabbleGame::new_with_seed(7);
        let (play, score) = best_play(&game, 0).expect("a 7-tile rack can always open");
        assert!(score >= 8);
        let mut game = game;
        assert_eq!(game.play(&play).unwrap(), score);
    }

    #[test]
    fn ai_returns_none_for_wrong_player() {
        let game = ScrabbleGame::from_position(
            &[(7, 7, 'C', false), (8, 7, 'A', false), (9, 7, 'T', false)],
            [&['Q'][..], &['Z'][..]],
            &[],
            [0, 0],
            0,
        );
        assert!(best_play(&game, 1).is_none());
        // Whatever the AI returns for player 0 must be a legal play.
        if let Some((play, score)) = best_play(&game, 0) {
            assert_eq!(game.score_play(&play).unwrap(), score);
        }
    }
}
