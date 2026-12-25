//! End-to-end Scrabble rules tests over hand-built positions.

use scrabble_core::{MoveError, Play, ScrabbleGame, is_word, letter_value};

fn game_with(board: &[(usize, usize, char, bool)], rack0: &[char], rack1: &[char]) -> ScrabbleGame {
    ScrabbleGame::from_position(board, [rack0, rack1], &[], [0, 0], 0)
}

#[test]
fn first_play_must_cover_center_and_scores_double_word() {
    let mut game = ScrabbleGame::from_position(
        &[],
        [&['H', 'E', 'L', 'L', 'O'][..], &['A', 'B'][..]],
        &['C', 'D', 'E', 'F', 'G'],
        [0, 0],
        0,
    );
    // HELLO starting at (7,7) through (11,7): letters 4+1+1+1+1 = 8,
    // centre is a double word => 16. (7,7) is DW, (9,7)? no premium;
    // (11,7) is a double letter: O=1 doubled => +1 => 9 * 2 = 18.
    let score = game.play(&Play::horizontal(7, 7, "HELLO")).unwrap();
    assert_eq!(score, 18);
    assert_eq!(game.scores(), [18, 0]);
    assert_eq!(game.current_player, 1);
}

#[test]
fn first_play_off_center_is_rejected() {
    let mut game = game_with(&[], &['C', 'A', 'T'], &['A']);
    assert_eq!(
        game.play(&Play::horizontal(0, 0, "CAT")),
        Err(MoveError::DoesNotCoverCenter)
    );
}

#[test]
fn disconnected_play_is_rejected() {
    let mut game = game_with(&[(7, 7, 'C', false)], &['A', 'T'], &['A']);
    assert_eq!(
        game.play(&Play::horizontal(0, 0, "AT")),
        Err(MoveError::NotConnected)
    );
}

#[test]
fn invalid_cross_word_is_rejected() {
    // CAT on the board; playing DOG vertically under the C makes
    // CD... vertical word "D" is fine alone, but the horizontal
    // end must also be a word: place AT horizontally at row 8 under
    // C? Use a clearer case: play "ZZ" touching CAT at the T.
    let mut game = game_with(
        &[(7, 7, 'C', false), (8, 7, 'A', false), (9, 7, 'T', false)],
        &['Z', 'Z'],
        &['A'],
    );
    // ZZ right of CAT forms CATZZ.
    assert_eq!(
        game.play(&Play::horizontal(10, 7, "ZZ")),
        Err(MoveError::InvalidWord("CATZZ".to_string()))
    );
}

#[test]
fn extending_a_word_scores_existing_tiles_at_face_value() {
    // CATS: existing C3 A1 T1 plus the new S1 at (10,7), which has
    // no premium: 6. (Premium behaviour is covered by the first-play
    // test above, where the O lands on a double-letter square.)
    assert!(is_word("CATS"));
    let mut game = game_with(
        &[(7, 7, 'C', false), (8, 7, 'A', false), (9, 7, 'T', false)],
        &['S'],
        &['A'],
    );
    let score = game.play(&Play::horizontal(10, 7, "S")).unwrap();
    assert_eq!(score, 6);
}

#[test]
fn blanks_score_zero_and_use_blank_tiles() {
    let mut game = game_with(&[], &[' ', 'A', 'T'], &['B']);
    // Play "cat" where c is the blank (lower-case): value
    // 0 + 1 + 1 = 2, centre double word => 4.
    let score = game.play(&Play::horizontal(7, 7, "cAT")).unwrap();
    assert_eq!(score, 4);
    let placed = game.tile_at(7, 7).unwrap();
    assert_eq!(placed.letter, 'C');
    assert!(placed.blank);
    assert_eq!(placed.value(), 0);
}

#[test]
fn missing_rack_tile_is_rejected() {
    let mut game = game_with(&[], &['C', 'A'], &['B']);
    assert_eq!(
        game.play(&Play::horizontal(7, 7, "CAT")),
        Err(MoveError::TileNotOnRack('T'))
    );
}

#[test]
fn mismatch_with_existing_letter_is_rejected() {
    let mut game = game_with(&[(7, 7, 'C', false)], &['A', 'T'], &['B']);
    assert_eq!(
        game.play(&Play::horizontal(7, 7, "DOG")),
        Err(MoveError::LetterMismatch { x: 7, y: 7 })
    );
}

#[test]
fn bingo_bonus_for_using_all_seven_tiles() {
    let mut game = game_with(&[], &['T', 'R', 'A', 'I', 'N', 'E', 'D'], &['B']);
    let score = game.play(&Play::horizontal(4, 7, "TRAINED")).unwrap();
    // Letters: T1 R1 A1 I1 N1 E1 D2 = 8; (7,7) DW doubles to 16; +50.
    assert_eq!(score, 66);
}

#[test]
fn pass_and_scoreless_endgame_adjustment() {
    let mut game = ScrabbleGame::from_position(
        &[(7, 7, 'C', false)],
        [&['Q'][..], &['Z'][..]],
        &[],
        [10, 20],
        0,
    );
    for _ in 0..6 {
        game.pass_turn().unwrap();
    }
    assert!(game.is_game_over());
    // Q worth 10, Z worth 10 subtracted from each.
    assert_eq!(game.scores(), [0, 10]);
    assert_eq!(game.winner(), Some(1));
    assert_eq!(letter_value('Q'), 10);
}

#[test]
fn going_out_adjustment_transfers_rack_value() {
    // Player 0 plays the last tile (S) completing CATS, bag empty,
    // rack0 becomes empty, rack1 holds Z (10). Score for CATS with
    // S at (10,7) DL: 3+1+1+2=7. Then adjustment: +10 to P0, -10 P1.
    let mut game = game_with(
        &[(7, 7, 'C', false), (8, 7, 'A', false), (9, 7, 'T', false)],
        &['S'],
        &['Z'],
    );
    game.play(&Play::horizontal(10, 7, "S")).unwrap();
    assert!(game.is_game_over());
    assert_eq!(game.scores(), [6 + 10, -10]);
    assert_eq!(game.winner(), Some(0));
}

#[test]
fn exchange_requires_seven_in_bag_and_swaps_tiles() {
    let mut game = ScrabbleGame::from_position(
        &[],
        [&['Q', 'A', 'B', 'C', 'D', 'E', 'F'][..], &['B'][..]],
        &['C', 'D', 'E', 'F', 'G', 'H', 'I'],
        [0, 0],
        0,
    );
    game.exchange(&['Q']).unwrap();
    assert_eq!(game.current_player, 1);
    // The exchanged tile goes back into the shuffled bag and the
    // rack refills to 7, so the Q may or may not be redrawn; the
    // tile counts are what must hold.
    assert_eq!(game.rack(0).len(), 7);
    assert_eq!(game.tiles_in_bag(), 7);

    let mut short_bag =
        ScrabbleGame::from_position(&[], [&['Q'][..], &['B'][..]], &['C'], [0, 0], 0);
    assert_eq!(
        short_bag.exchange(&['Q']),
        Err(MoveError::ExchangeTooFewInBag)
    );
}

#[test]
fn undo_restores_prior_position() {
    let mut game = game_with(&[], &['C', 'A', 'T'], &['B', 'A', 'T']);
    game.play(&Play::horizontal(7, 7, "CAT")).unwrap();
    assert!(game.undo());
    assert!(game.is_board_empty());
    assert_eq!(game.scores(), [0, 0]);
    assert_eq!(game.current_player, 0);
    assert_eq!(game.rack(0).len(), 3);
}

#[test]
fn seeded_game_has_correct_totals() {
    let game = ScrabbleGame::new_with_seed(123);
    assert_eq!(game.rack(0).len(), 7);
    assert_eq!(game.rack(1).len(), 7);
    assert_eq!(game.tiles_in_bag(), 86);
}
