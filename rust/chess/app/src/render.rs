//! Drawing: board squares, letter pieces, selection/legal-move
//! highlights, check indication, menu and game-over screens.

use chess_core::{BOARD_SIZE, ChessGame, Color, Difficulty, DrawReason, GameStatus, Piece};
use ggez::glam::Vec2;
use ggez::graphics::{Canvas, Color as GColor, DrawMode, DrawParam, Drawable, Mesh, Rect, Text};
use ggez::{Context, GameResult};

use crate::layout;

pub fn window_bg() -> GColor {
    GColor::from_rgb(21, 60, 40)
}
fn light_square() -> GColor {
    GColor::from_rgb(238, 214, 175)
}
fn dark_square() -> GColor {
    GColor::from_rgb(122, 79, 48)
}
fn white_piece() -> GColor {
    GColor::from_rgb(245, 240, 225)
}
fn black_piece() -> GColor {
    GColor::from_rgb(32, 32, 38)
}
fn piece_edge() -> GColor {
    GColor::from_rgb(20, 16, 12)
}
fn highlight_selected() -> GColor {
    GColor::from_rgb(255, 200, 40)
}
fn highlight_dest() -> GColor {
    GColor::from_rgb(255, 220, 90)
}
fn highlight_capture() -> GColor {
    GColor::from_rgb(255, 90, 50)
}
fn highlight_check() -> GColor {
    GColor::from_rgb(255, 40, 40)
}
fn text_color() -> GColor {
    GColor::WHITE
}
fn label_color() -> GColor {
    GColor::from_rgb(240, 220, 180)
}

const PIECE_RADIUS: f32 = 24.0;

pub struct GameView<'a> {
    pub selected: Option<(usize, usize)>,
    /// `(square, is_capture)` legal destinations.
    pub destinations: &'a [((usize, usize), bool)],
    pub hover: Option<(usize, usize)>,
    pub white_ai: bool,
    pub black_ai: bool,
    /// Strength applied to any AI side; shown in the status line.
    pub difficulty: Difficulty,
    pub message: Option<&'a str>,
    pub last_move: Option<String>,
}

pub fn draw_game(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChessGame,
    view: &GameView,
) -> GameResult {
    draw_board(ctx, canvas, game, view)?;
    draw_status(canvas, game, view);
    if let Some(text) = view.message {
        draw_centered_text(
            ctx,
            canvas,
            (layout::WINDOW_WIDTH / 2.0, 636.0),
            text,
            26.0,
            highlight_selected(),
        );
    }
    draw_help(ctx, canvas);
    Ok(())
}

pub fn draw_menu(
    ctx: &mut Context,
    canvas: &mut Canvas,
    white_ai: bool,
    black_ai: bool,
    difficulty: Difficulty,
) -> GameResult {
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 120.0), "CHESS", 64.0, text_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 192.0),
        "The classic board game of kings and queens",
        24.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 270.0),
        &player_label("White (bottom)", white_ai, "[1]"),
        28.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 324.0),
        &player_label("Black (top)", black_ai, "[2]"),
        28.0,
        text_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 358.0),
        &format!(
            "AI difficulty: {} (depth {})  [D]",
            difficulty.name(),
            difficulty.depth()
        ),
        24.0,
        label_color(),
    );
    draw_centered_text(
        ctx,
        canvas,
        (cx, 396.0),
        "Press ENTER to start",
        30.0,
        highlight_selected(),
    );
    let rules = [
        "Click a piece, then a highlighted square. Pawns promote to a queen.",
        "Castling and en passant follow the standard rules.",
        "Checkmate wins; stalemate and the draw rules draw the game.",
        "Pieces shown as letters: P pawn, N knight, B bishop, R rook, Q queen, K king.",
    ];
    for (i, line) in rules.iter().enumerate() {
        draw_centered_text(
            ctx,
            canvas,
            (cx, 462.0 + i as f32 * 30.0),
            line,
            20.0,
            text_color(),
        );
    }
    Ok(())
}

pub fn draw_game_over(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChessGame,
    base: &GameView,
) -> GameResult {
    let view = GameView {
        selected: None,
        destinations: &[],
        hover: None,
        white_ai: false,
        black_ai: false,
        difficulty: base.difficulty,
        message: None,
        last_move: base.last_move.clone(),
    };
    draw_board(ctx, canvas, game, &view)?;
    let board_rect = Rect::new(layout::BOARD_X - 10.0, layout::BOARD_Y - 10.0, 532.0, 532.0);
    fill_rect(ctx, canvas, board_rect, GColor::from_rgba(0, 0, 0, 120))?;
    let panel = Rect::new(200.0, 260.0, 480.0, 200.0);
    fill_rect(ctx, canvas, panel, GColor::from_rgba(40, 40, 40, 225))?;
    stroke_rect(ctx, canvas, panel, 3.0, label_color())?;
    let headline = match game.status() {
        GameStatus::Checkmate(color) => format!("{} Wins!", color.name()),
        GameStatus::Stalemate => "Stalemate — Draw!".to_string(),
        GameStatus::Draw(reason) => format!("Draw ({})", draw_reason_name(reason)),
        GameStatus::Playing => "Game Over".to_string(),
    };
    let cx = layout::WINDOW_WIDTH / 2.0;
    draw_centered_text(ctx, canvas, (cx, 310.0), &headline, 40.0, text_color());
    let detail = match game.status() {
        GameStatus::Checkmate(_) => format!("Checkmate after {} moves", game.fullmove_number),
        GameStatus::Draw(reason) => draw_reason_name(reason).to_string(),
        _ => format!("After {} moves", game.fullmove_number),
    };
    draw_centered_text(ctx, canvas, (cx, 366.0), &detail, 26.0, label_color());
    draw_centered_text(
        ctx,
        canvas,
        (cx, 418.0),
        "[R] Play again    [M] Menu",
        24.0,
        text_color(),
    );
    Ok(())
}

fn draw_reason_name(reason: DrawReason) -> &'static str {
    match reason {
        DrawReason::FiftyMoveRule => "fifty-move rule",
        DrawReason::InsufficientMaterial => "insufficient material",
        DrawReason::ThreefoldRepetition => "threefold repetition",
    }
}

fn player_label(side: &str, is_ai: bool, key: &str) -> String {
    format!("{side}: {}  {key}", if is_ai { "AI" } else { "Human" })
}

fn draw_board(
    ctx: &mut Context,
    canvas: &mut Canvas,
    game: &ChessGame,
    view: &GameView,
) -> GameResult {
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            let color = if (file + rank) % 2 == 0 {
                light_square()
            } else {
                dark_square()
            };
            let rect = Rect::new(
                layout::BOARD_X + file as f32 * layout::CELL_SIZE,
                layout::BOARD_Y + rank as f32 * layout::CELL_SIZE,
                layout::CELL_SIZE,
                layout::CELL_SIZE,
            );
            fill_rect(ctx, canvas, rect, color)?;
            // Coordinates on the edge squares.
            if file == 0 {
                draw_text(
                    canvas,
                    &(8 - rank).to_string(),
                    (
                        layout::BOARD_X + 3.0,
                        layout::BOARD_Y + rank as f32 * layout::CELL_SIZE + 3.0,
                    ),
                    13.0,
                    GColor::from_rgba(60, 50, 30, 160),
                );
            }
            if rank == BOARD_SIZE - 1 {
                let letter = ((b'a' + file as u8) as char).to_string();
                draw_text(
                    canvas,
                    &letter,
                    (
                        layout::BOARD_X + file as f32 * layout::CELL_SIZE + 3.0,
                        layout::BOARD_Y + rank as f32 * layout::CELL_SIZE + 44.0,
                    ),
                    13.0,
                    GColor::from_rgba(60, 50, 30, 160),
                );
            }
        }
    }
    let turn = game.current_player;
    if game.in_check(turn) && !game.is_game_over() {
        if let Some(king) = find_king(game, turn) {
            let center = layout::square_center(king);
            stroke_circle(
                ctx,
                canvas,
                center,
                PIECE_RADIUS + 5.0,
                5.0,
                highlight_check(),
            )?;
        }
    }
    for &(square, is_capture) in view.destinations {
        let center = layout::square_center(square);
        if is_capture {
            stroke_circle(
                ctx,
                canvas,
                center,
                PIECE_RADIUS + 4.0,
                4.0,
                highlight_capture(),
            )?;
        } else {
            fill_circle(ctx, canvas, center, 8.0, highlight_dest())?;
        }
    }
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            if let Some(piece) = game.piece_at(file, rank) {
                draw_piece(ctx, canvas, (file, rank), piece)?;
            }
        }
    }
    if let Some(selected) = view.selected {
        let center = layout::square_center(selected);
        stroke_circle(
            ctx,
            canvas,
            center,
            layout::CELL_SIZE / 2.0 - 3.0,
            4.0,
            highlight_selected(),
        )?;
    }
    if let Some(hover) = view.hover
        && game
            .piece_at(hover.0, hover.1)
            .is_some_and(|p| p.color == turn)
    {
        let center = layout::square_center(hover);
        stroke_circle(ctx, canvas, center, PIECE_RADIUS + 6.0, 3.0, text_color())?;
    }
    Ok(())
}

fn find_king(game: &ChessGame, color: Color) -> Option<(usize, usize)> {
    for file in 0..BOARD_SIZE {
        for rank in 0..BOARD_SIZE {
            if game
                .piece_at(file, rank)
                .is_some_and(|p| p.color == color && p.kind == chess_core::PieceKind::King)
            {
                return Some((file, rank));
            }
        }
    }
    None
}

fn draw_piece(
    ctx: &mut Context,
    canvas: &mut Canvas,
    square: (usize, usize),
    piece: Piece,
) -> GameResult {
    let center = layout::square_center(square);
    let base = match piece.color {
        Color::White => white_piece(),
        Color::Black => black_piece(),
    };
    let letter_color = match piece.color {
        Color::White => GColor::from_rgb(25, 25, 30),
        Color::Black => GColor::from_rgb(245, 240, 225),
    };
    fill_circle(ctx, canvas, center, PIECE_RADIUS + 2.0, piece_edge())?;
    fill_circle(ctx, canvas, center, PIECE_RADIUS, base)?;
    let mut label = Text::new(piece.kind.letter().to_string());
    label.set_scale(30.0);
    let dims = label.dimensions(ctx);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(center.0 - dims.w / 2.0, center.1 - dims.h / 2.0))
            .color(letter_color),
    );
    Ok(())
}

fn draw_status(canvas: &mut Canvas, game: &ChessGame, view: &GameView) {
    let current = game.current_player;
    let suffix = match current {
        Color::White if view.white_ai => " (AI)",
        Color::Black if view.black_ai => " (AI)",
        _ => "",
    };
    let check = if game.in_check(current) {
        " — CHECK!"
    } else {
        ""
    };
    let last = view.last_move.as_deref().unwrap_or("-");
    let difficulty = if view.white_ai || view.black_ai {
        format!(
            "    AI: {}/{}",
            view.difficulty.name(),
            view.difficulty.depth()
        )
    } else {
        String::new()
    };
    let status = format!(
        "Turn: {}{suffix}{check}    Last: {last}    Fullmove: {}{difficulty}",
        current.name(),
        game.fullmove_number
    );
    draw_text(canvas, &status, (layout::BOARD_X, 24.0), 24.0, text_color());
}

fn draw_help(ctx: &mut Context, canvas: &mut Canvas) {
    draw_centered_text(
        ctx,
        canvas,
        (layout::WINDOW_WIDTH / 2.0, 668.0),
        "Click a piece, then a highlighted square.  [Space] new  [U] undo  [D] difficulty  [Esc] menu",
        20.0,
        text_color(),
    );
}

fn fill_rect(ctx: &mut Context, canvas: &mut Canvas, rect: Rect, color: GColor) -> GameResult {
    let mesh = Mesh::new_rectangle(ctx, DrawMode::fill(), rect, color)?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn stroke_rect(
    ctx: &mut Context,
    canvas: &mut Canvas,
    rect: Rect,
    width: f32,
    color: GColor,
) -> GameResult {
    let mesh = Mesh::new_rectangle(ctx, DrawMode::stroke(width), rect, color)?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn fill_circle(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius: f32,
    color: GColor,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::fill(),
        Vec2::new(center.0, center.1),
        radius,
        0.1,
        color,
    )?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn stroke_circle(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    radius: f32,
    width: f32,
    color: GColor,
) -> GameResult {
    let mesh = Mesh::new_circle(
        ctx,
        DrawMode::stroke(width),
        Vec2::new(center.0, center.1),
        radius,
        0.1,
        color,
    )?;
    canvas.draw(&mesh, DrawParam::default());
    Ok(())
}
fn draw_text(canvas: &mut Canvas, text: &str, pos: (f32, f32), scale: f32, color: GColor) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(pos.0, pos.1))
            .color(color),
    );
}
fn draw_centered_text(
    ctx: &mut Context,
    canvas: &mut Canvas,
    center: (f32, f32),
    text: &str,
    scale: f32,
    color: GColor,
) {
    let mut label = Text::new(text.to_string());
    label.set_scale(scale);
    let dims = label.dimensions(ctx);
    canvas.draw(
        &label,
        DrawParam::default()
            .dest(Vec2::new(center.0 - dims.w / 2.0, center.1 - dims.h / 2.0))
            .color(color),
    );
}
