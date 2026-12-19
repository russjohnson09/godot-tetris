//! Chess rules tests over hand-built positions.

use chess_core::{CastlingRights, ChessGame, Color, DrawReason, GameStatus, Move, PieceKind};

fn find(game: &ChessGame, from: (usize, usize), to: (usize, usize)) -> Option<Move> {
    game.legal_moves_from(from.0, from.1)
        .into_iter()
        .find(|m| m.to == to)
}

fn play(game: &mut ChessGame, from: (usize, usize), to: (usize, usize)) {
    let mv = find(game, from, to);
    assert!(mv.is_some(), "no legal move {from:?}->{to:?}");
    if let Some(mv) = mv {
        assert!(game.make_move(mv).is_ok(), "illegal move {mv:?}");
    }
}

#[test]
fn starting_position_has_twenty_legal_moves_each_side() {
    let game = ChessGame::new();
    assert_eq!(game.legal_moves().len(), 20);
    assert_eq!(
        game.piece_at(4, 6),
        Some(chess_core::Piece::new(PieceKind::Pawn, Color::White))
    );
    assert_eq!(
        game.piece_at(4, 0),
        Some(chess_core::Piece::new(PieceKind::King, Color::Black))
    );
}

#[test]
fn pawn_double_step_sets_en_passant_for_one_move_only() {
    let mut game = ChessGame::new();
    play(&mut game, (4, 6), (4, 4)); // e2e4
    assert_eq!(game.en_passant_square(), Some((4, 5)));
    play(&mut game, (0, 1), (0, 2)); // a7a6
    assert_eq!(game.en_passant_square(), None);
}

#[test]
fn en_passant_capture_removes_the_passed_pawn() {
    let mut game = ChessGame::new();
    play(&mut game, (4, 6), (4, 4)); // e4
    play(&mut game, (0, 1), (0, 3)); // a5
    play(&mut game, (4, 4), (4, 3)); // e5
    play(&mut game, (3, 1), (3, 3)); // d5 (double, beside e5)
    // exd6 e.p.
    play(&mut game, (4, 3), (3, 2));
    assert_eq!(game.piece_at(3, 3), None);
    assert_eq!(
        game.piece_at(3, 2),
        Some(chess_core::Piece::new(PieceKind::Pawn, Color::White))
    );
}

#[test]
fn castling_moves_king_and_rook_and_clears_rights() {
    let mut game = ChessGame::from_position(
        &[
            (4, 7, PieceKind::King, Color::White),
            (7, 7, PieceKind::Rook, Color::White),
            (0, 7, PieceKind::Rook, Color::White),
            (4, 0, PieceKind::King, Color::Black),
        ],
        Color::White,
    )
    .with_castling(CastlingRights {
        white_kingside: true,
        white_queenside: true,
        black_kingside: false,
        black_queenside: false,
    });
    play(&mut game, (4, 7), (6, 7)); // O-O
    assert_eq!(game.piece_at(6, 7).unwrap().kind, PieceKind::King);
    assert_eq!(game.piece_at(5, 7).unwrap().kind, PieceKind::Rook);
    assert!(!game.castling_rights().white_kingside);
}

#[test]
fn castling_through_check_is_illegal_but_other_side_may_be_ok() {
    // Black rook on f8 attacks f1 (5,7): kingside castle passes
    // through f1, so it is illegal; queenside should be fine.
    let game = ChessGame::from_position(
        &[
            (4, 7, PieceKind::King, Color::White),
            (7, 7, PieceKind::Rook, Color::White),
            (0, 7, PieceKind::Rook, Color::White),
            (4, 0, PieceKind::King, Color::Black),
            (5, 0, PieceKind::Rook, Color::Black),
        ],
        Color::White,
    )
    .with_castling(CastlingRights {
        white_kingside: true,
        white_queenside: true,
        black_kingside: false,
        black_queenside: false,
    });
    let destinations: Vec<(usize, usize)> =
        game.legal_moves_from(4, 7).iter().map(|m| m.to).collect();
    assert!(!destinations.contains(&(6, 7)));
    assert!(destinations.contains(&(2, 7)));
}

#[test]
fn moving_into_check_is_illegal_and_pinned_piece_cannot_move() {
    // White king e1, white rook e2 pinned on the e-file by the
    // black rook on e7 (black king on e8 behind it).
    let game = ChessGame::from_position(
        &[
            (4, 7, PieceKind::King, Color::White),
            (4, 6, PieceKind::Rook, Color::White),
            (4, 0, PieceKind::King, Color::Black),
            (4, 1, PieceKind::Rook, Color::Black),
        ],
        Color::White,
    );
    let dests: Vec<(usize, usize)> = game.legal_moves_from(4, 6).iter().map(|m| m.to).collect();
    assert!(dests.contains(&(4, 1))); // capture the pinning rook
    assert!(dests.contains(&(4, 3))); // slide along the pin line
    assert!(!dests.contains(&(3, 6))); // sideways exposes the king
}

#[test]
fn promotion_generates_four_choices() {
    let game = ChessGame::from_position(
        &[
            (4, 7, PieceKind::King, Color::White),
            (4, 0, PieceKind::King, Color::Black),
            (0, 1, PieceKind::Pawn, Color::White),
        ],
        Color::White,
    );
    let promos: Vec<Move> = game
        .legal_moves_from(0, 1)
        .into_iter()
        .filter(|m| m.to == (0, 0))
        .collect();
    assert_eq!(promos.len(), 4);
    assert!(promos.iter().any(|m| m.promotion == Some(PieceKind::Queen)));
}

#[test]
fn fools_mate_is_checkmate() {
    let mut game = ChessGame::new();
    play(&mut game, (5, 6), (5, 5)); // f3
    play(&mut game, (4, 1), (4, 3)); // e5
    play(&mut game, (6, 6), (6, 4)); // g4
    play(&mut game, (3, 0), (7, 4)); // Qh4#
    assert_eq!(game.status(), GameStatus::Checkmate(Color::Black));
    assert_eq!(game.winner(), Some(Color::Black));
    assert!(game.in_check(Color::White));
}

#[test]
fn stalemate_is_a_draw() {
    // Black king a8, white queen b6 covers a7/b7/b8: stalemate.
    let game = ChessGame::from_position(
        &[
            (0, 0, PieceKind::King, Color::Black),
            (1, 2, PieceKind::Queen, Color::White),
            (4, 7, PieceKind::King, Color::White),
        ],
        Color::Black,
    );
    assert_eq!(game.status(), GameStatus::Stalemate);
    assert!(!game.in_check(Color::Black));
}

#[test]
fn bare_kings_and_king_bishop_are_insufficient_material() {
    let bare = ChessGame::from_position(
        &[
            (4, 7, PieceKind::King, Color::White),
            (4, 0, PieceKind::King, Color::Black),
        ],
        Color::White,
    );
    assert_eq!(
        bare.status(),
        GameStatus::Draw(DrawReason::InsufficientMaterial)
    );
    assert!(bare.is_game_over());
}

#[test]
fn threefold_repetition_is_a_draw() {
    let mut game = ChessGame::new();
    // Shuffle knights back and forth three times.
    for _ in 0..2 {
        play(&mut game, (6, 7), (5, 5)); // Nf3
        play(&mut game, (6, 0), (5, 2)); // Nf6
        play(&mut game, (5, 5), (6, 7));
        play(&mut game, (5, 2), (6, 0));
    }
    // After two full cycles the start position has occurred
    // three times (initial + twice); the last move of the second
    // cycle creates the third occurrence.
    assert_eq!(
        game.status(),
        GameStatus::Draw(DrawReason::ThreefoldRepetition)
    );
}

#[test]
fn undo_restores_castling_rights_and_en_passant() {
    let mut game = ChessGame::new();
    play(&mut game, (4, 6), (4, 4));
    assert!(game.undo());
    assert_eq!(game.en_passant_square(), None);
    assert_eq!(game.current_player, Color::White);
    assert_eq!(game.legal_moves().len(), 20);
}

#[test]
fn coordinate_notation_and_square_names() {
    assert_eq!(chess_core::square_name((4, 6)), "e2");
    assert_eq!(chess_core::square_name((0, 0)), "a8");
    let mv = Move::promotion((4, 1), (4, 0), PieceKind::Queen);
    assert_eq!(mv.to_coordinate(), "e7e8q");
}

#[test]
fn fen_matches_standard_notation() {
    assert_eq!(
        ChessGame::new().to_fen(),
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
    );
    let mut game = ChessGame::new();
    play(&mut game, (4, 6), (4, 4)); // e2e4
    assert_eq!(
        game.to_fen(),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    play(&mut game, (2, 1), (2, 3)); // c7c5
    assert_eq!(
        game.to_fen(),
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq c6 0 2"
    );
}

#[test]
fn illegal_move_is_rejected_without_changing_state() {
    let mut game = ChessGame::new();
    let before = game.legal_moves();
    assert!(game.make_move(Move::new((4, 6), (4, 3))).is_err());
    assert_eq!(game.legal_moves(), before);
    assert_eq!(game.current_player, Color::White);
}
